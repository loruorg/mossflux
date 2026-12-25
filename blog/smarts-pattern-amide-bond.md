---
description: "What is the SMARTS pattern for amide bond? Use [NX3][CX3](=[OX1])[#6]. Learn each atom, the lactam fix for 2-pyridone, and how to run it on a SMILES library."
faq:
  - answer: "The amide SMARTS [NX3][CX3](=[OX1])[#6] matches every peptide bond, because a peptide link is an amide whose carbonyl carbon is bonded to a carbon, the alpha carbon of the residue. The pattern has no stereo constraint, so the match does not depend on a residue's configuration."
    question: Does the amide SMARTS match a peptide bond?
  - answer: "The query needs no hydrogen atoms, and the canonical pattern contains none, because it leaves the hydrogen count open. To constrain hydrogens, use the H and X primitives instead of writing hydrogens as atoms: [NX3;H2] for a primary amide nitrogen, [NX3;H1] for a secondary one and [NX3;H0] for a tertiary one."
    question: Do I need explicit hydrogens in the query?
  - answer: "An amide search does not include thioamides, because [OX1] accepts only oxygen. To catch both in one search, write the carbonyl atom as =[#8,#16;X1], or keep the canonical pattern and run the separate thioamide pattern, [NX3][CX3](=[SX1])[#6], so the two hit lists stay apart."
    question: Does an amide search include thioamides?
  - answer: "The same pattern runs in RDKit, because the amide patterns use Daylight syntax only: X, H, #6, = and recursive $(...). No RDKit extension is involved. For lactams that a toolkit perceives as aromatic, use [#6X3] in place of [CX3]. Our comparison of mossflux and RDKit SMARTS covers the remaining differences."
    question: Does the same pattern run in RDKit?
publishDate: "2026-12-25"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/smarts-pattern-amide-bond#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q7544680\",\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q188777\",\"@type\":\"Thing\",\"description\":\"any derivative of an oxoacid in which a (possibly substituted) amino group replaces an acidic hydroxy group\",\"name\":\"Amide\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Amide\",\"https://www.wikidata.org/wiki/Q188777\",\"https://www.google.com/search?kgmid=/m/0psh\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]}],\"dateModified\":\"2026-12-25\",\"datePublished\":\"2026-12-25\",\"description\":\"What is the SMARTS pattern for amide bond? Use [NX3][CX3](=[OX1])[#6]. Learn each atom, the lactam fix for 2-pyridone, and how to run it on a SMILES library.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The amide SMARTS [NX3][CX3](=[OX1])[#6] matches every peptide bond, because a peptide link is an amide whose carbonyl carbon is bonded to a carbon, the alpha carbon of the residue. The pattern has no stereo constraint, so the match does not depend on a residue's configuration.\"},\"name\":\"Does the amide SMARTS match a peptide bond?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The query needs no hydrogen atoms, and the canonical pattern contains none, because it leaves the hydrogen count open. To constrain hydrogens, use the H and X primitives instead of writing hydrogens as atoms: [NX3;H2] for a primary amide nitrogen, [NX3;H1] for a secondary one and [NX3;H0] for a tertiary one.\"},\"name\":\"Do I need explicit hydrogens in the query?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"An amide search does not include thioamides, because [OX1] accepts only oxygen. To catch both in one search, write the carbonyl atom as =[#8,#16;X1], or keep the canonical pattern and run the separate thioamide pattern, [NX3][CX3](=[SX1])[#6], so the two hit lists stay apart.\"},\"name\":\"Does an amide search include thioamides?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The same pattern runs in RDKit, because the amide patterns use Daylight syntax only: X, H, #6, = and recursive $(...). No RDKit extension is involved. For lactams that a toolkit perceives as aromatic, use [#6X3] in place of [CX3]. Our comparison of mossflux and RDKit SMARTS covers the remaining differences.\"},\"name\":\"Does the same pattern run in RDKit?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q170409\",\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q134856\",\"@type\":\"Thing\",\"description\":\"oxoacid having the structure RC(=O)OH, used as a suffix in systematic name formation to denote the –C(=O)OH group including its carbon atom\",\"name\":\"Carboxylic acid\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Carboxylic_acid\",\"https://www.wikidata.org/wiki/Q134856\",\"https://www.google.com/search?kgmid=/m/01ts1\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q167198\",\"@type\":\"Thing\",\"description\":\"organic compound that is a derivative of ammonia\",\"name\":\"Amine\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Amine\",\"https://www.wikidata.org/wiki/Q167198\",\"https://www.google.com/search?kgmid=/m/0pq0\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q422899\",\"@type\":\"Thing\",\"description\":\"salt or ester of carbamic acid or N-substituted carbamic acid\",\"name\":\"Carbamate\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Carbamate\",\"https://www.wikidata.org/wiki/Q422899\",\"https://www.google.com/search?kgmid=/g/1q6hxq40_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q190901\",\"@type\":\"Thing\",\"description\":\"cation\",\"name\":\"Ammonium\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Ammonium\",\"https://www.wikidata.org/wiki/Q190901\",\"https://www.google.com/search?kgmid=/m/0j050\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q210390\",\"@type\":\"Thing\",\"description\":\"phenomenon providing chemical stability in resonating hybrids of cyclic organic compounds\",\"name\":\"Aromaticity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Aromaticity\",\"https://www.wikidata.org/wiki/Q210390\",\"https://www.google.com/search?kgmid=/m/01jsm7\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q419481\",\"@type\":\"Thing\",\"description\":\"class of chemical compounds\",\"name\":\"Thioamide\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Thioamide\",\"https://www.wikidata.org/wiki/Q419481\",\"https://www.google.com/search?kgmid=/m/06lr68\"]}],\"name\":\"How to write a SMARTS pattern for an amide bond\",\"url\":\"https://mossflux.com/blog/smarts-pattern-amide-bond\"},{\"@id\":\"https://mossflux.com/blog/smarts-pattern-amide-bond#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q7544680\"},{\"@id\":\"https://www.wikidata.org/wiki/Q188777\"},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"openbabel/data/SMARTS_InteLigand.txt at master - GitHub\",\"url\":\"https://github.com/openbabel/openbabel/blob/master/data/SMARTS_InteLigand.txt\"},{\"@type\":\"CreativeWork\",\"name\":\"The RDKit Book — Aromaticity\",\"url\":\"https://www.rdkit.org/docs/RDKit_Book.html\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux design\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"4. SMARTS - A Language for Describing Molecular Patterns - Daylight\",\"url\":\"https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html\"},{\"@type\":\"CreativeWork\",\"name\":\"How to exclude amide C-N bond from rotatable bond SMARTS patterns?\",\"url\":\"https://chemistry.stackexchange.com/questions/188097/how-to-exclude-amide-c-n-bond-from-rotatable-bond-smarts-patterns\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux correctness\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux API\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux CLI\",\"url\":\"https://mossflux.com/docs/cli\"}],\"dateModified\":\"2026-12-25\",\"datePublished\":\"2026-12-25\",\"description\":\"What is the SMARTS pattern for amide bond? Use [NX3][CX3](=[OX1])[#6]. Learn each atom, the lactam fix for 2-pyridone, and how to run it on a SMILES library.\",\"headline\":\"How to write a SMARTS pattern for an amide bond\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/smarts-pattern-amide-bond#webpage\"},\"keywords\":[\"smarts pattern for amide bond\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/smarts-pattern-amide-bond#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q170409\"},{\"@id\":\"https://www.wikidata.org/wiki/Q134856\"},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"},{\"@id\":\"https://www.wikidata.org/wiki/Q167198\"},{\"@id\":\"https://www.wikidata.org/wiki/Q422899\"},{\"@id\":\"https://www.wikidata.org/wiki/Q190901\"},{\"@id\":\"https://www.wikidata.org/wiki/Q210390\"},{\"@id\":\"https://www.wikidata.org/wiki/Q419481\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":2618},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]},{\"@type\":\"Thing\",\"description\":\"type of molecular fingerprint\",\"name\":\"extended-connectivity fingerprint\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q126094665\"]},{\"@type\":\"Thing\",\"description\":\"oxoacid having the structure RC(=O)OH, used as a suffix in systematic name formation to denote the –C(=O)OH group including its carbon atom\",\"name\":\"Carboxylic acid\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Carboxylic_acid\",\"https://www.wikidata.org/wiki/Q134856\",\"https://www.google.com/search?kgmid=/m/01ts1\"]},{\"@type\":\"Thing\",\"description\":\"data structure for database query optimization at the expense of write and storage to maintain the index structure\",\"name\":\"Database index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Database_index\",\"https://www.wikidata.org/wiki/Q580427\",\"https://www.google.com/search?kgmid=/m/05q990\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - smarts
  - amide
  - substructure search
  - cheminformatics
  - lactam
  - rdkit
title: How to write a SMARTS pattern for an amide bond
updatedDate: "2026-12-25"
---

**The portable SMARTS pattern for amide bond is `[NX3][CX3](=[OX1])[#6]`, written only in Daylight-syntax primitives. `X3` fixes three connections on nitrogen and carbon, `=[OX1]` demands a terminal carbonyl oxygen, and `[#6]` requires a carbon on the acyl side, so formamide is left out. If the carbonyl carbon may be aromatic, as in 2-pyridone, swap `[CX3]` for `[#6X3]`.**

You'll need a precise SMARTS pattern for amide bond whenever you filter a compound library by functional group. A pattern that leaves one atom unconstrained returns rows that aren't amides. One written only with aliphatic symbols can skip ring amides that a toolkit perceives as aromatic.

After reading, you can write the pattern atom by atom, test it by hand on known SMILES, and run it over a full library so that it returns the same rows as a brute-force scan.

> **Key Takeaways**
> - `X<n>` counts implicit hydrogens, so `[NX3]` passes primary, secondary and tertiary amide nitrogens alike.
> - `[NX3;H2,H1;!$(NC=O)]` finds amines that are not amides.
> - Keep RDKit extensions out of a shared amide query, because only the Daylight-syntax core is portable.
> - Charge-separated and tautomer forms, such as the imidic acid `OC(=N)C`, need their own queries.

## What does the SMARTS pattern for amide bond mean, atom by atom?

The amide SMARTS `[NX3][CX3](=[OX1])[#6]` describes four atoms: a three-connected nitrogen, a three-connected carbonyl carbon, a terminal double-bonded oxygen and a carbon on the acyl side. Read it left to right:

- `[NX3]` is a nitrogen with three connections in total. A primary amide nitrogen (one carbon, two hydrogens) passes. A nitrile nitrogen (one connection) and a quaternary ammonium nitrogen (four) fail.
- `[CX3]` is the carbonyl carbon, with three connections: nitrogen, oxygen and one more neighbour. An sp3 carbon bonded to nitrogen has four connections and fails. The capital `C` means an aliphatic carbon, so `[#6X3]` is the safer choice when a ring carbonyl may be perceived as aromatic.
- `(=[OX1])` is a branch. The `=` demands a double bond, and `X1` makes the oxygen terminal. A doubly bonded oxygen with a second neighbour does not match.
- `[#6]` is any carbon, aliphatic or aromatic, selected by atomic number. It forces the third neighbour of the carbonyl carbon to be a carbon.

That last atom is what separates amides from their relatives. A hydrogen counts toward the carbon's `X3`, but it is never offered to `[#6]` as an atom.

### Worked match

Paracetamol, `CC(=O)Nc1ccc(O)cc1`, is a hit. Here's the check, one atom at a time:

- The nitrogen has the carbonyl carbon, an aromatic carbon and one implicit hydrogen, so `X3` holds.
- The carbonyl carbon has the methyl, the oxygen and the nitrogen, so its `X3` holds too.

The oxygen has one connection, and the methyl satisfies `[#6]`.

Formamide, `NC=O`, is not a hit. The bare `N` carries two implicit hydrogens, so `[NX3]` holds. The carbonyl carbon is `X3` as well (nitrogen, oxygen and one implicit hydrogen), but no carbon neighbour exists for `[#6]`.

## Which SMARTS pattern for amide bond fits each amide variant?

Each variant of the SMARTS pattern for amide bond keeps the canonical core `[NX3][CX3](=[OX1])[#6]` and changes one thing: a hydrogen count, a ring bond, a neighbour atom or the carbonyl heteroatom.

| Variant | SMARTS | Example SMILES | Against canonical |
| --- | --- | --- | --- |
| Primary | `[NX3;H2][CX3](=[OX1])[#6]` | `CC(=O)N` | Stricter |
| Secondary | `[NX3;H1][CX3](=[OX1])[#6]` | `CC(=O)NC` | Stricter |
| Tertiary | `[NX3;H0][CX3](=[OX1])[#6]` | `CC(=O)N(C)C` | Stricter |
| Anilide | `c[NX3][CX3](=[OX1])[#6]` | `CC(=O)Nc1ccccc1` | Stricter |
| Lactam | `[#7X3]@[#6X3](=[OX1])[#6]` | `O=C1CCCN1` | Stricter (ring bond) |
| Imide | `[#6][CX3](=[OX1])[NX3][CX3](=[OX1])[#6]` | `CC(=O)NC(=O)C` | Stricter (two carbonyls) |
| Thioamide | `[NX3][CX3](=[SX1])[#6]` | `CC(=S)N` | Other class (sulfur) |
| Carbamate | `[NX3][CX3](=[OX1])[OX2][#6]` | `CCOC(=O)N` | Other class |
| Urea | `[NX3][CX3](=[OX1])[NX3]` | `NC(=O)N` | Other class |
| Sulfonamide (contrast) | `S(=O)(=O)N` | `CS(=O)(=O)N` | Other element |

The `H2`, `H1` and `H0` primitives require exactly two, one or no hydrogens on nitrogen, so the primary, secondary and tertiary rows differ in that term alone. The anilide row adds an aromatic `c` on nitrogen.

The lactam row swaps `[CX3]` and `[NX3]` for `[#6X3]` and `[#7X3]` and joins them with a ring bond, `@`. A 2-pyridone such as `O=c1cccc[nH]1` can then match when a toolkit perceives its ring atoms as aromatic.

The first six rows are stricter than the canonical pattern because each adds a constraint. [Open Babel's InteLigand file](https://github.com/openbabel/openbabel/blob/master/data/SMARTS_InteLigand.txt) says of its own patterns: "They are often very restrictive."

The thioamide, carbamate and urea rows put a different atom where the core has its oxygen or its `[#6]`, so the canonical pattern won't find them. Each of those classes therefore needs its own query.

Sulfonamide is the contrast case. `S(=O)(=O)N` states no connection counts, so it is the looser form, and `[SX4](=O)(=O)[NX3]` is the stricter one. The [sulfonamide SMARTS guide](https://mossflux.com/blog/substructure-search-sulfonamide-smarts) covers what each form misses.

The carboxylic acid pattern `[CX3](=O)[OX2H1]` ends in a hydroxyl oxygen, so it cannot hit an amide. Its own page, [write a SMARTS pattern for carboxylic acid](https://mossflux.com/blog/smarts-carboxylic-acid), shows the details.

Pick a row by the job you're doing:

- Use the hydrogen-count, anilide or imide rows when a filter needs one amide class and nothing else.
- Use the lactam row for ring amides, including aromatic ones.
- Run the thioamide, carbamate and urea rows as separate queries when you want those classes as well.
- Run the sulfonamide row to check that a sulfur-based hit isn't being counted as an amide.

## Why does C(=O)N miss 2-pyridone and other aromatic amides?

`C(=O)N` misses 2-pyridone because the `C` in SMARTS means aliphatic carbon, and a toolkit that perceives the lactam carbonyl carbon as aromatic never offers one.

[Daylight's SMARTS theory](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) separates aliphatic from aromatic atom symbols. Capital `C` is aliphatic carbon, lowercase `c` is aromatic carbon, and the generic primitives `A` and `a` split every atom the same way.

The pattern `C(=O)N` also writes `N` as aliphatic nitrogen, so an aromatic ring nitrogen fails the same test.

Aromaticity is a model that each toolkit applies. [The RDKit Book](https://www.rdkit.org/docs/RDKit_Book.html) says that "it’s necessary to pick something arbitrary and stick to it" and that its perception code "uses a set of rules". The Open Babel [`SMARTS_InteLigand.txt` file](https://github.com/openbabel/openbabel/blob/master/data/SMARTS_InteLigand.txt) notes that cyclic amides "may also be aromatic".

mossflux perceives aromaticity with [its own Hückel model](https://mossflux.com/docs/design), so one SMILES can be perceived differently across tools.

Take 2-pyridone, written `O=c1cccc[nH]1`. Here's why `C(=O)N` finds no match:

- Its carbonyl carbon is lowercase `c`, and `C` won't accept an aromatic carbon.
- Its nitrogen is `[nH]`, and `N` won't accept an aromatic nitrogen either.

`[#6X3](=[OX1])[#7X3]` matches it, and it also matches the saturated lactam 2-pyrrolidinone, `O=C1CCCN1`. `#6` and `#7` select the element whatever the aromatic flag says, and `X3` still demands three connections, counting implicit hydrogens.

The fix is to replace the letter symbols with atomic numbers: the canonical pattern becomes `[#7X3][#6X3](=[OX1])[#6]`. To keep aliphatic and aromatic amides apart, write the two forms out, for example `[NX3][CX3](=[OX1])[#6]` and `[nX3][cX3](=[OX1])[#6]`.

## How do recursive SMARTS exclude amides from amine and rotatable-bond queries?

A recursive SMARTS term, `$(...)`, tests one atom against an inner pattern, so a query can accept a nitrogen and still reject it when a carbonyl carbon sits next to it. Two jobs use this most.

The first job is selecting amines that are not amides, with `[NX3;H2,H1;!$(NC=O)]`. The comma in `H2,H1` binds tighter than the semicolon, and the low-precedence semicolon then ANDs three tests: three connections, one or two hydrogens, and no match for the inner pattern `NC=O`.

With that pattern, `CCN` and `CNC` match, and `CC(=O)NC` is rejected.

The second job is dropping the amide C-N bond from a rotatable-bond definition. [The Chemistry Stack Exchange question](https://chemistry.stackexchange.com/questions/188097/how-to-exclude-amide-c-n-bond-from-rotatable-bond-smarts-patterns) on this problem gives the amide C-N bond pattern as `$(CX3-NX3)-NX3`. Its carbon has no carbonyl requirement.

Write the amide bond with its carbonyl instead: `[CX3;$(C=O)]-[NX3]`, or `[NX3]-[CX3]=[OX1]` with the oxygen spelled out. Both forms are portable Daylight syntax.

Match this pair first, then remove those atom pairs from the rotatable-bond matches. That way, the amide C-N bond doesn't count as rotatable, and every other single bond is left as it was. The `=O` constraint is what makes the bond an amide bond, so it belongs in the pattern.

Don't run a recursive term like `$(NC=O)` over a library until you've tried the full amine pattern on two or three SMILES you already know:

- `CCN` should match, because its nitrogen has two hydrogens and no carbonyl neighbour.
- `CNC` should match too, with one hydrogen on nitrogen.
- `CC(=O)NC` shouldn't match, because its nitrogen sits next to a carbonyl carbon. The [SMARTS recursion examples with worked SMILES](https://mossflux.com/blog/smarts-recursion-examples) show hits and misses atom by atom.

## What extra molecules do C(=O)N, [OX1]=CN and CX3-NX3 match?

`C(=O)N`, `[OX1]=CN` and `CX3-NX3` each match more than amides, because each leaves open at least one primitive that the canonical pattern fixes.

Here's what each loose pattern leaves open:

- `C(=O)N` writes a bare `N` and a bare `=O`, so neither atom has a connection count. Its nitrogen accepts any connectivity, including a quaternary nitrogen with four neighbours.

`X3` forbids that, because it fixes the total connection count at three.

- `[OX1]=CN` pins the oxygen as terminal but still writes a bare `N`.
- Like `C(=O)N`, it doesn't constrain the carbonyl carbon's third neighbour. The `[#6]` term in the canonical pattern is what closes that gap.

- `CX3-NX3` has no `=O`, so it matches carbons with no carbonyl at all.
- It accepts any three-connected carbon bonded to a three-connected nitrogen, including carbons whose double bond goes to something other than oxygen.

Its connectivity constraints are the only part that carries over from the amide pattern. For a query that keeps the carbonyl, see the [SMARTS query writing guide](https://mossflux.com/blog/smarts-query-writing-guide).

## Which amide matches differ between toolkits and input forms?

Only the Daylight-syntax core, `[NX3][CX3](=[OX1])[#6]`, is portable across toolkits. RDKit extensions and the form of your input decide the rest.

[The RDKit Book's section](https://www.rdkit.org/docs/RDKit_Book.html) "SMARTS Support and Extensions" documents hybridization queries, dative bonds, heteroatom neighbour queries, range queries and CXSMARTS features that go beyond Daylight SMARTS. Another engine may reject them or read them differently.

Primitives that look standard still carry each tool's own definitions. Before you trust a copied pattern, check how `X`, `v` and aromaticity are defined in the [Daylight SMARTS manual](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html), the RDKit Book and the mossflux docs.

Charge-separated and tautomer forms don't match unless the query names them. The imidic acid `OC(=N)C` has no C=O, so the canonical pattern passes over it.

A charge-separated `[O-][C+]` carbonyl has no double bond to `=[OX1]` either. Each needs its own query, such as `[OX2H][CX3](=[NX2])[#6]` for the imidic acid.

mossflux matches the form in your file. Its [design documentation](https://mossflux.com/docs/design) says it parses chirality and ignores it, does no salt stripping, does no tautomer handling and uses its own Hückel aromaticity model.

Canonicalise before ingestion, because the stereo, salt and tautomer form in your file is the form that gets matched. A lactam stored as an imidic acid stays one.

On the [mossflux correctness page](https://mossflux.com/docs/correctness), the RDKit differential reports 114 of 114 queries in agreement. For a side-by-side view, see [mossflux vs RDKit SMARTS](https://mossflux.com/blog/mossflux-vs-rdkit-smarts).

## How do you run a SMARTS pattern for amide bond over a whole SMILES library?

mossflux runs a SMARTS pattern for amide bond over a SMILES library through `mossflux substruct`, `POST /v1/substructure` or the MCP tool `substructure_search`, and all three return the same rows as a brute-force scan.

On the command line, point `mossflux substruct` at your SMILES file (gzip is fine) with the pattern `[NX3][CX3](=[OX1])[#6]`. Add `--limit 20` to shorten the printout. The [mossflux CLI documentation](https://mossflux.com/docs/cli) says `--limit` caps only the printed hits, and the reported count stays exact.

Add `--timeout` for any query you don't control. Subgraph matching is NP-complete, so past the deadline the answer is an error, never a partial list.

To query over REST, start `mossflux serve --db library=library.smi`, then send one JSON POST:

```sh
curl -s https://api.mossflux.com/v1/substructure \
  -H 'Content-Type: application/json' \
  -d '{"smarts": "[NX3][CX3](=[OX1])[#6]", "limit": 100, "offset": 0, "timeout_ms": 20000, "db": "library"}'
```

The [mossflux API reference](https://mossflux.com/docs/api) lists the parameters: the endpoint takes `smarts`, `limit`, `offset`, `timeout_ms` and `db`. Page through a large result by raising `offset`. A request returns at most 10,000 hits.

The server deadline defaults to 10 s with a maximum of 60 s, so a `timeout_ms` above 60,000 won't buy more time.

There are two outcomes to handle:

- A successful call returns a hit list plus an exact count.
- An error means the deadline passed. Don't resend the same request unchanged: tighten the SMARTS or raise `timeout_ms` toward the 60 s ceiling.

From an agent, the MCP tool `substructure_search` runs the same query. Connect over `/mcp` or over stdio with `mossflux mcp`, and send only the arguments the tool's schema lists.

For Claude Code, run `claude mcp add --transport http mossflux https://api.mossflux.com/mcp`. The guide to an [MCP server for chemistry agents](https://mossflux.com/blog/mcp-server-chemistry-agents) covers the setup.

Inside the engine, the order is fixed. [mossflux's design documentation](https://mossflux.com/docs/design) says the engine parses the SMARTS, perceives rings and aromaticity, then runs a path screen, a superset filter that never drops a match. A census of 32 count classes follows; exact classes skip VF2, and VF2 verifies the rest.

The [correctness documentation](https://mossflux.com/docs/correctness) states that the result equals the brute-force oracle.

The primitives in your pattern therefore decide which rows come back. The engine returns every molecule that satisfies what you wrote, so dropping `X3` or `[#6]` returns more rows, exactly. Perception also sets which atoms count as aromatic, which is why `[#6X3]` suits lactams.

To see this on real data, paste `[NX3][CX3](=[OX1])[#6]` into the ChEMBL 37 demo, then `[OX1]=CN`, and compare the two exact counts yourself. [Try the demo](https://mossflux.com/#demo) before you point the server at your own file.

## Frequently asked questions

### Does the amide SMARTS match a peptide bond?

The pattern `[NX3][CX3](=[OX1])[#6]` matches every peptide bond, because a peptide link is an amide whose carbonyl carbon is bonded to a carbon, the alpha carbon of the residue. The pattern has no stereo constraint, so the match does not depend on a residue's configuration.

### Do I need explicit hydrogens in the query?

No. Use the `H` and `X` primitives instead of hydrogen atoms: `[NX3;H2]` for a primary amide nitrogen, `[NX3;H1]` for a secondary one and `[NX3;H0]` for a tertiary one. The canonical pattern needs none of them, because it leaves the hydrogen count open.

### Does an amide search include thioamides?

An amide search skips thioamides, because `[OX1]` accepts only oxygen. To catch both, write the carbonyl atom as `=[#8,#16;X1]`, or keep the canonical pattern and run the separate thioamide pattern, `[NX3][CX3](=[SX1])[#6]`, so the two hit lists stay apart.

### Does the same pattern run in RDKit?

The same pattern runs in RDKit, because the amide patterns use Daylight syntax only: `X`, `H`, `#6`, `=` and recursive `$(...)`. For lactams that a toolkit perceives as aromatic, use `[#6X3]` in place of `[CX3]`. The [comparison of mossflux and RDKit SMARTS](https://mossflux.com/blog/mossflux-vs-rdkit-smarts) covers the remaining differences.

## Run the amide pattern on your own SMILES library

Pick the row of the variant table that matches the class you need. Keep `[NX3][CX3](=[OX1])[#6]` as the default smarts pattern for amide bond, and use `[#6X3]` in place of `[CX3]` if your library holds 2-pyridone-type lactams.

Settle salts, tautomers and stereo in your own pipeline, then load the canonical SMILES file.

There's no crates.io release and no prebuilt binary.

Run the pattern with `mossflux substruct`, or send it to `POST /v1/substructure` with a `timeout_ms` value. [Run it on your library](https://mossflux.com/#get).

## Sources

[openbabel/data/SMARTS_InteLigand.txt at master - GitHub](https://github.com/openbabel/openbabel/blob/master/data/SMARTS_InteLigand.txt) · [4. SMARTS - A Language for Describing Molecular Patterns…](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) · [The RDKit Book — Aromaticity](https://www.rdkit.org/docs/RDKit_Book.html) · [mossflux design](https://mossflux.com/docs/design) · [How to exclude amide C-N bond from rotatable bond SMARTS…](https://chemistry.stackexchange.com/questions/188097/how-to-exclude-amide-c-n-bond-from-rotatable-bond-smarts-patterns) · [mossflux correctness](https://mossflux.com/docs/correctness) · [mossflux CLI](https://mossflux.com/docs/cli) · [mossflux API](https://mossflux.com/docs/api)

Facts checked on 25 December 2026 against 8 sources.
