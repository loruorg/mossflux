//! Molecular formula search: element-count queries over a corpus.
//!
//! # Query syntax
//!
//! A query is a run of terms with no spaces. Each term is an element symbol or a
//! class letter, then a count:
//!
//! | Count | Meaning |
//! | --- | --- |
//! | `O` | exactly 1 |
//! | `O3` | exactly 3 (`O0`: none) |
//! | `O2-6` | 2 to 6, both included |
//! | `O<6` | fewer than 6 |
//! | `O>2` | more than 2 |
//! | `O*` | any number, 0 included |
//!
//! | Class | Atoms |
//! | --- | --- |
//! | `X` | halogens: F, Cl, Br, I, At |
//! | `Q` | heteroatoms: every atom that is not C and not H |
//! | `M` | metals: every element except H, B, C, N, O, Si, P, S, As, Se, Te, Ts, the halogens and the noble gases |
//! | `R` | every atom that no other term of the query covers |
//!
//! A molecule matches when every term holds and it has no atom outside the terms.
//! So `C6H6` is benzene and its isomers, `C6H*` allows any number of hydrogens,
//! and `C6R*` allows any number of all other atoms, hydrogens included.
//!
//! * Terms are independent. A class counts every atom in it, also an element that
//!   has its own term: `CHCl2X3` is one carbon, one hydrogen and three halogens,
//!   two of them chlorine.
//! * A class covers its elements: `C2H5X` has no unnamed halogen, and `R` beside
//!   `Q` leaves only C and H to count.
//! * The order of the terms does not matter. The same symbol twice is an error.
//! * An upper-case letter followed by a lower-case letter is always one two-letter
//!   symbol: `Co` is cobalt, `CO` is carbon and oxygen.
//! * Charge and isotopes are not part of a query. `[2H]` counts as H.
//! * A wildcard atom `*` in a molecule is an unnamed atom. Only `Q` and `R` count it.
//!
//! # Memory layout
//!
//! [`FormulaIndex`] is CSR over the rows. Row `r` owns the entries
//! `offsets[r] .. offsets[r + 1]` of two parallel arrays:
//!
//! * `elements`: atomic number, `u8`, strictly ascending in a row;
//! * `counts`: number of atoms of that element, `u32`, never 0.
//!
//! That is 5 bytes per distinct element and 8 bytes per row. Counts are `u32`
//! because the hydrogens of one molecule can exceed `u16`.
//!
//! # Exactness
//!
//! [`FormulaIndex::search`] evaluates the query on every row with the same code as
//! [`FormulaQuery::matches`]. There is no screen, so nothing can drop a match.

use crate::graph::MolGraph;
use crate::props::symbol;
use rayon::prelude::*;

/// The largest count a query may state.
pub const MAX_FORMULA_COUNT: u32 = 65_535;

const HYDROGEN: u8 = 1;

/// Everything that can go wrong while parsing a formula query.
///
/// Every variant but [`Empty`](Self::Empty) carries a byte offset into the query.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FormulaError {
    /// A character that cannot begin a term or a count.
    UnexpectedChar {
        /// Byte offset of the offending character.
        pos: usize,
        /// The character itself.
        ch: char,
    },
    /// A symbol that is neither an element nor a class.
    UnknownElement {
        /// Byte offset of the symbol.
        pos: usize,
        /// The symbol text as read.
        symbol: String,
    },
    /// `<`, `>` or `-` without a number after it.
    MissingNumber {
        /// Byte offset where the number was expected.
        pos: usize,
    },
    /// A count above [`MAX_FORMULA_COUNT`]. It is refused, not clamped.
    ValueOutOfRange {
        /// Byte offset of the number.
        pos: usize,
        /// The largest allowed count.
        max: u32,
    },
    /// A count that no number satisfies: `O6-2` or `O<0`.
    EmptyRange {
        /// Byte offset of the count.
        pos: usize,
    },
    /// A symbol that an earlier term already used.
    DuplicateTerm {
        /// Byte offset of the second occurrence.
        pos: usize,
        /// The repeated symbol.
        symbol: String,
    },
    /// The query contained no terms.
    Empty,
}

impl core::fmt::Display for FormulaError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            FormulaError::UnexpectedChar { pos, ch } => {
                write!(f, "unexpected character {ch:?} at byte {pos}")
            }
            FormulaError::UnknownElement { pos, symbol } => {
                write!(f, "unknown element symbol {symbol:?} at byte {pos}")
            }
            FormulaError::MissingNumber { pos } => {
                write!(f, "a number is missing at byte {pos}")
            }
            FormulaError::ValueOutOfRange { pos, max } => {
                write!(f, "count at byte {pos} is out of range (at most {max})")
            }
            FormulaError::EmptyRange { pos } => {
                write!(f, "count range at byte {pos} holds no number")
            }
            FormulaError::DuplicateTerm { pos, symbol } => {
                write!(f, "second {symbol:?} term at byte {pos}")
            }
            FormulaError::Empty => write!(f, "empty formula (no terms)"),
        }
    }
}

impl std::error::Error for FormulaError {}

/// A set of atomic numbers, one bit for each `u8` value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ElementSet([u64; 4]);

impl ElementSet {
    fn from_fn(member: impl Fn(u8) -> bool) -> Self {
        let mut set = ElementSet::default();
        for z in 0..=u8::MAX {
            if member(z) {
                set.0[usize::from(z / 64)] |= 1 << (z % 64);
            }
        }
        set
    }

    #[inline]
    fn contains(&self, z: u8) -> bool {
        self.0[usize::from(z / 64)] >> (z % 64) & 1 != 0
    }
}

/// What the symbol of a term stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Symbol {
    Element(u8),
    Halogen,
    Heteroatom,
    Metal,
    Rest,
}

impl Symbol {
    fn from_text(text: &str) -> Option<Self> {
        match text {
            "X" => Some(Symbol::Halogen),
            "Q" => Some(Symbol::Heteroatom),
            "M" => Some(Symbol::Metal),
            "R" => Some(Symbol::Rest),
            _ => (1..=118).find(|&z| symbol(z) == text).map(Symbol::Element),
        }
    }

    /// True if the symbol itself names atomic number `z`. `Rest` names nothing:
    /// it depends on the other terms.
    fn names(self, z: u8) -> bool {
        match self {
            Symbol::Element(e) => e == z,
            Symbol::Halogen => matches!(z, 9 | 17 | 35 | 53 | 85),
            Symbol::Heteroatom => !matches!(z, 1 | 6),
            Symbol::Metal => !matches!(
                z,
                0..=2 | 5..=10 | 14..=18 | 33..=36 | 52..=54 | 85 | 86 | 117..
            ),
            Symbol::Rest => false,
        }
    }
}

/// An inclusive count range. `u64` holds the sum of any set of `u32` counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CountRange {
    min: u64,
    max: u64,
}

impl CountRange {
    const ANY: Self = CountRange {
        min: 0,
        max: u64::MAX,
    };

    const fn exactly(n: u64) -> Self {
        CountRange { min: n, max: n }
    }
}

/// One condition: the number of atoms in `elements` lies in `range`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Condition {
    elements: ElementSet,
    range: CountRange,
}

/// A parsed formula query. See the [module docs](self) for the syntax.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormulaQuery {
    /// One condition per term, plus "none" for the uncovered atoms when the query
    /// has no `R` term. Together they cover every atomic number.
    conditions: Vec<Condition>,
}

impl FormulaQuery {
    /// Parses a formula query.
    ///
    /// Safe on untrusted input: every failure is a returned error.
    ///
    /// # Errors
    /// Returns the first [`FormulaError`] found, left to right.
    pub fn parse(s: &str) -> Result<FormulaQuery, FormulaError> {
        let mut parser = Parser { text: s, pos: 0 };
        let mut terms: Vec<(Symbol, CountRange)> = Vec::new();
        while parser.pos < s.len() {
            let pos = parser.pos;
            let (symbol, text) = parser.symbol()?;
            if terms.iter().any(|&(seen, _)| seen == symbol) {
                return Err(FormulaError::DuplicateTerm {
                    pos,
                    symbol: text.to_string(),
                });
            }
            terms.push((symbol, parser.count()?));
        }
        if terms.is_empty() {
            return Err(FormulaError::Empty);
        }

        let rest = ElementSet::from_fn(|z| !terms.iter().any(|(symbol, _)| symbol.names(z)));
        if !terms.iter().any(|&(symbol, _)| symbol == Symbol::Rest) {
            terms.push((Symbol::Rest, CountRange::exactly(0)));
        }
        let conditions = terms
            .into_iter()
            .map(|(symbol, range)| Condition {
                elements: match symbol {
                    Symbol::Rest => rest,
                    _ => ElementSet::from_fn(|z| symbol.names(z)),
                },
                range,
            })
            .collect();
        Ok(FormulaQuery { conditions })
    }

    /// True if a molecule with these element counts satisfies the query.
    #[must_use]
    pub fn matches(&self, counts: &FormulaCounts) -> bool {
        self.accepts(counts.iter())
    }

    /// The one evaluation path, shared by [`matches`](Self::matches) and
    /// [`FormulaIndex::search`]. `entries` holds each element at most once.
    #[inline]
    fn accepts(&self, entries: impl Iterator<Item = (u8, u32)> + Clone) -> bool {
        self.conditions.iter().all(|c| {
            let total: u64 = entries
                .clone()
                .filter(|&(z, _)| c.elements.contains(z))
                .map(|(_, n)| u64::from(n))
                .sum();
            c.range.min <= total && total <= c.range.max
        })
    }
}

/// A left-to-right cursor over the query text. It consumes only ASCII, so `pos` is
/// always a character boundary.
struct Parser<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.pos).copied()
    }

    /// Consumes `byte` if it is next.
    fn eat(&mut self, byte: u8) -> bool {
        let found = self.peek() == Some(byte);
        self.pos += usize::from(found);
        found
    }

    /// Reads an upper-case letter and the lower-case letter after it, if any.
    fn symbol(&mut self) -> Result<(Symbol, &'a str), FormulaError> {
        let start = self.pos;
        let rest = &self.text[start..];
        if !rest.starts_with(|c: char| c.is_ascii_uppercase()) {
            return Err(match rest.chars().next() {
                Some(ch) => FormulaError::UnexpectedChar { pos: start, ch },
                None => FormulaError::Empty,
            });
        }
        self.pos += 1;
        self.pos += usize::from(self.peek().is_some_and(|b| b.is_ascii_lowercase()));
        let text = &self.text[start..self.pos];
        match Symbol::from_text(text) {
            Some(symbol) => Ok((symbol, text)),
            None => Err(FormulaError::UnknownElement {
                pos: start,
                symbol: text.to_string(),
            }),
        }
    }

    /// Reads the count after a symbol. No count means exactly 1.
    fn count(&mut self) -> Result<CountRange, FormulaError> {
        let pos = self.pos;
        if self.eat(b'*') {
            return Ok(CountRange::ANY);
        }
        if self.eat(b'<') {
            let bound = self.number()?;
            return match bound.checked_sub(1) {
                Some(max) => Ok(CountRange { min: 0, max }),
                None => Err(FormulaError::EmptyRange { pos }),
            };
        }
        if self.eat(b'>') {
            return Ok(CountRange {
                min: self.number()? + 1,
                ..CountRange::ANY
            });
        }
        if !self.peek().is_some_and(|b| b.is_ascii_digit()) {
            return Ok(CountRange::exactly(1));
        }
        let min = self.number()?;
        if !self.eat(b'-') {
            return Ok(CountRange::exactly(min));
        }
        let max = self.number()?;
        if min > max {
            return Err(FormulaError::EmptyRange { pos });
        }
        Ok(CountRange { min, max })
    }

    /// Reads a decimal number of at most [`MAX_FORMULA_COUNT`].
    fn number(&mut self) -> Result<u64, FormulaError> {
        let start = self.pos;
        let mut value = 0u32;
        while let Some(b @ b'0'..=b'9') = self.peek() {
            // At most 655,359, so this cannot overflow.
            value = value * 10 + u32::from(b - b'0');
            if value > MAX_FORMULA_COUNT {
                return Err(FormulaError::ValueOutOfRange {
                    pos: start,
                    max: MAX_FORMULA_COUNT,
                });
            }
            self.pos += 1;
        }
        if self.pos == start {
            return Err(FormulaError::MissingNumber { pos: start });
        }
        Ok(u64::from(value))
    }
}

/// The element histogram of one molecule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormulaCounts {
    /// `(atomic number, atoms)`, ascending by atomic number, no zero counts.
    entries: Vec<(u8, u32)>,
}

impl FormulaCounts {
    /// Counts every atom of `mol`. Hydrogens are the H atoms in the graph plus the
    /// `h_count` of every atom. A wildcard atom counts as atomic number 0.
    #[must_use]
    pub fn of(mol: &MolGraph) -> FormulaCounts {
        let mut histogram = [0u32; 256];
        for (&z, &h) in mol.element.iter().zip(&mol.h_count) {
            histogram[usize::from(z)] += 1;
            histogram[usize::from(HYDROGEN)] += u32::from(h);
        }
        let entries = (0..=u8::MAX)
            .zip(histogram)
            .filter(|&(_, n)| n > 0)
            .collect();
        FormulaCounts { entries }
    }

    /// Number of atoms with atomic number `z`.
    #[must_use]
    pub fn get(&self, z: u8) -> u32 {
        self.entries
            .binary_search_by_key(&z, |&(element, _)| element)
            .map_or(0, |i| self.entries[i].1)
    }

    /// `(atomic number, atoms)` for every element present, ascending.
    pub fn iter(&self) -> impl Iterator<Item = (u8, u32)> + Clone + '_ {
        self.entries.iter().copied()
    }
}

/// The element counts of a corpus, one [`FormulaCounts`] per dense row id. See the
/// [module docs](self) for the layout.
#[derive(Clone, Debug)]
pub struct FormulaIndex {
    /// Length `len() + 1`, starts at 0, ends at `elements.len()`.
    offsets: Vec<usize>,
    elements: Vec<u8>,
    counts: Vec<u32>,
}

impl FormulaIndex {
    /// Builds an index from parsed graphs. Row `r` is the `r`-th graph.
    ///
    /// # Panics
    /// Panics on more than `u32::MAX` graphs.
    pub fn from_graphs<'a>(graphs: impl IntoIterator<Item = &'a MolGraph>) -> Self {
        Self::from_counts(graphs.into_iter().map(FormulaCounts::of))
    }

    /// Builds an index from counts taken earlier, so the graphs need not all be in
    /// memory at once. Row `r` is the `r`-th item.
    ///
    /// # Panics
    /// Panics on more than `u32::MAX` items.
    pub fn from_counts(rows: impl IntoIterator<Item = FormulaCounts>) -> Self {
        let mut index = FormulaIndex {
            offsets: vec![0],
            elements: Vec::new(),
            counts: Vec::new(),
        };
        for row in rows {
            for (z, n) in row.iter() {
                index.elements.push(z);
                index.counts.push(n);
            }
            index.offsets.push(index.elements.len());
        }
        assert!(
            u32::try_from(index.len()).is_ok(),
            "row ids are u32: {} rows do not fit",
            index.len()
        );
        index.offsets.shrink_to_fit();
        index.elements.shrink_to_fit();
        index.counts.shrink_to_fit();
        index
    }

    /// The rows that match `q`, ascending.
    #[must_use]
    pub fn search(&self, q: &FormulaQuery) -> Vec<u32> {
        self.offsets
            .par_windows(2)
            .with_min_len(4096)
            .enumerate()
            .filter(|(_, span)| {
                let span = span[0]..span[1];
                let elements = self.elements[span.clone()].iter().copied();
                q.accepts(elements.zip(self.counts[span].iter().copied()))
            })
            .map(|(row, _)| row as u32)
            .collect()
    }

    /// Number of indexed molecules.
    #[inline]
    pub fn len(&self) -> usize {
        self.offsets.len() - 1
    }

    /// True if the index holds no molecules.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Approximate heap footprint of the index in bytes. Counts each `Vec`'s
    /// `capacity`.
    pub fn mem_bytes(&self) -> usize {
        use core::mem::size_of;
        self.offsets.capacity() * size_of::<usize>()
            + self.elements.capacity() * size_of::<u8>()
            + self.counts.capacity() * size_of::<u32>()
    }
}
