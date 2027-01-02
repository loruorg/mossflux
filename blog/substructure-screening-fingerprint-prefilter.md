---
description: Does a substructure screening fingerprint prefilter lose hits? Not if every required bit occurs in all matches. Learn safe SMARTS rules and brute-force tests.
faq:
  - answer: "Substructure search and Tanimoto similarity search answer different questions, so they aren't the same. Substructure search returns every molecule that contains your query pattern, checked by graph matching. Similarity search scores shared fingerprint bits, then returns molecules above a threshold or the k nearest. A high score doesn't show that one molecule contains the other."
    question: Is substructure search the same as Tanimoto similarity search?
  - answer: "mossflux doesn't read SDF, MOL or InChI formats, so convert those records to SMILES first. The mossflux substruct command runs your SMARTS over a SMILES file. After conversion, compare record counts and check any rejected rows, so a failed conversion doesn't silently remove a compound from your search."
    question: Can mossflux screen SDF or InChI input?
  - answer: "You don't need to run a separate rebuild step, because the server builds its index again in memory at every start. It doesn't load a saved index from disk. Have your load balancer or orchestrator wait on /ready, which returns 503 until the databases are loaded, before it sends searches."
    question: Do I need to rebuild the index after a server restart?
  - answer: "You can add a screen without changing which molecules match, provided it rejects only molecules that can't match the query. Every true match must pass, and your existing matcher must still check each survivor using the same ring and aromaticity rules. The matching rows then stay the same, while the number of graph searches can fall."
    question: Can I add a screen without changing which molecules match?
image: /blog/substructure-screening-fingerprint-prefilter/featured-c82f06fe5791.webp
image_alt: Illustration for How fingerprints prefilter substructure screening
publishDate: "2026-12-31"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/substructure-screening-fingerprint-prefilter#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q130850909\",\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]}],\"datePublished\":\"2026-12-31\",\"description\":\"Does a substructure screening fingerprint prefilter lose hits? Not if every required bit occurs in all matches. Learn safe SMARTS rules and brute-force tests.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Substructure search and Tanimoto similarity search answer different questions, so they aren't the same. Substructure search returns every molecule that contains your query pattern, checked by graph matching. Similarity search scores shared fingerprint bits, then returns molecules above a threshold or the k nearest. A high score doesn't show that one molecule contains the other.\"},\"name\":\"Is substructure search the same as Tanimoto similarity search?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mossflux doesn't read SDF, MOL or InChI formats, so convert those records to SMILES first. The mossflux substruct command runs your SMARTS over a SMILES file. After conversion, compare record counts and check any rejected rows, so a failed conversion doesn't silently remove a compound from your search.\"},\"name\":\"Can mossflux screen SDF or InChI input?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You don't need to run a separate rebuild step, because the server builds its index again in memory at every start. It doesn't load a saved index from disk. Have your load balancer or orchestrator wait on /ready, which returns 503 until the databases are loaded, before it sends searches.\"},\"name\":\"Do I need to rebuild the index after a server restart?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can add a screen without changing which molecules match, provided it rejects only molecules that can't match the query. Every true match must pass, and your existing matcher must still check each survivor using the same ring and aromaticity rules. The matching rows then stay the same, while the number of graph searches can fall.\"},\"name\":\"Can I add a screen without changing which molecules match?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q151332\",\"@type\":\"Thing\",\"description\":\"journal\",\"name\":\"Molecules\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Molecules_(journal)\",\"https://www.wikidata.org/wiki/Q151332\",\"https://www.google.com/search?kgmid=/m/073py9\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q170409\",\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q153\",\"@type\":\"Thing\",\"description\":\"chemical compound\",\"name\":\"Ethanol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Ethanol\",\"https://www.wikidata.org/wiki/Q153\",\"https://www.google.com/search?kgmid=/m/02qvz\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q247556\",\"@type\":\"Organization\",\"description\":\"professional society, publisher\",\"name\":\"American Chemical Society\",\"sameAs\":[\"https://en.wikipedia.org/wiki/American_Chemical_Society\",\"https://www.wikidata.org/wiki/Q247556\",\"https://www.google.com/search?kgmid=/m/027bv9\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q186011\",\"@type\":\"Thing\",\"description\":\"subdiscipline of chemistry about stereoisomers and the relative spatial arrangement of atoms\",\"name\":\"Stereochemistry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Stereochemistry\",\"https://www.wikidata.org/wiki/Q186011\",\"https://www.google.com/search?kgmid=/m/073vq\"]}],\"name\":\"How fingerprints prefilter substructure screening\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/2HF9yKMd25W1e_mnCt5a2dRJxEobx0yY.webp\"},\"url\":\"https://mossflux.com/blog/substructure-screening-fingerprint-prefilter\"},{\"@id\":\"https://mossflux.com/blog/substructure-screening-fingerprint-prefilter#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q130850909\"},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mossflux\",\"url\":\"https://mossflux.com\"},{\"@type\":\"CreativeWork\",\"name\":\"Daylight Theory Manual: Fingerprints\",\"url\":\"https://www.daylight.com/dayhtml/doc/theory/theory.finger.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Daylight Theory Manual: SMARTS - A Language for Describing Molecular Patterns\",\"url\":\"https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html\"},{\"@type\":\"CreativeWork\",\"name\":\"The RDKit Book\",\"url\":\"https://www.rdkit.org/docs/RDKit_Book.html\"},{\"@type\":\"CreativeWork\",\"name\":\"rdkit.Chem.rdSubstructLibrary module\",\"url\":\"https://www.rdkit.org/docs/source/rdkit.Chem.rdSubstructLibrary.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Extended-Connectivity Fingerprints, J. Chem. Inf. Model.\",\"url\":\"https://pubs.acs.org/doi/10.1021/ci100050t\"},{\"@type\":\"CreativeWork\",\"name\":\"PubChem Substructure Fingerprint specification\",\"url\":\"https://ftp.ncbi.nlm.nih.gov/pubchem/specifications/pubchem_fingerprints.txt\"},{\"@type\":\"CreativeWork\",\"name\":\"Substructure search hard deadline: How to set\",\"url\":\"https://mossflux.com/blog/substructure-search-hard-deadline\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux design\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux API\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux deploy\",\"url\":\"https://mossflux.com/docs/deploy\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux benchmarks\",\"url\":\"https://mossflux.com/docs/benchmarks\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux design\",\"url\":\"https://mossflux.com/blog/exact-substructure-search-api\"},{\"@type\":\"CreativeWork\",\"name\":\"Daylight Theory: SMILES\",\"url\":\"https://www.daylight.com/dayhtml/doc/theory/theory.smiles.html\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux correctness documentation\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"What is the difference between SMILES and SMARTS?\",\"url\":\"https://mossflux.com/blog/smiles-vs-smarts-difference\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mossflux on GitHub\",\"url\":\"https://github.com/loruorg/mossflux\"},{\"@type\":\"CreativeWork\",\"url\":\"https://mossflux.com/#demo\"}],\"dateModified\":\"2026-12-31\",\"datePublished\":\"2026-12-31\",\"description\":\"Does a substructure screening fingerprint prefilter lose hits? Not if every required bit occurs in all matches. Learn safe SMARTS rules and brute-force tests.\",\"headline\":\"How fingerprints prefilter substructure screening\",\"image\":\"https://api.birchseek.com/m/2HF9yKMd25W1e_mnCt5a2dRJxEobx0yY.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/substructure-screening-fingerprint-prefilter#webpage\"},\"keywords\":[\"substructure screening fingerprint prefilter\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/substructure-screening-fingerprint-prefilter#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q151332\"},{\"@id\":\"https://www.wikidata.org/wiki/Q170409\"},{\"@id\":\"https://www.wikidata.org/wiki/Q153\"},{\"@id\":\"https://www.wikidata.org/wiki/Q247556\"},{\"@id\":\"https://www.wikidata.org/wiki/Q186011\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":3198},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"type of molecular fingerprint\",\"name\":\"extended-connectivity fingerprint\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q126094665\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"academic discipline in cheminformatics\",\"name\":\"Virtual screening\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Virtual_screening\",\"https://www.wikidata.org/wiki/Q4112105\",\"https://www.google.com/search?kgmid=/m/025tl5f\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - substructure search
  - molecular fingerprints
  - smarts
  - cheminformatics
  - subgraph isomorphism
title: How fingerprints prefilter substructure screening
---

**A substructure screening fingerprint prefilter rejects any molecule whose fingerprint lacks a bit the query requires: a target passes only if (query AND target) equals query. Survivors are only candidates, and subgraph matching decides the hits. The screen is safe on one condition: every feature it requires from the query must be present in every possible match.**

Without a substructure screening fingerprint prefilter, a SMARTS search runs the graph matcher on every row of your library. That includes molecules that lack a required atom. A faulty screen does more damage than having none, because it drops a true hit and reports no error.

You can avoid that by deciding which query features are safe to screen on, then checking that no row went missing. An exact result in [mossflux, a Rust search engine](https://mossflux.com), has the same rows as a brute-force scan, without false negatives or false positives.

> **Key Takeaways**
> - An OR list such as `[N,O]` can't require either element, and `[!C]` names no element a target must contain.
> - Circular ECFP-style fingerprints are unsafe as screens: a larger target's extra neighbours can change atom environments.
> - A timed-out verification must return an error, because a partial list hides missing matches.
> - Test the screen against a brute-force scan, and separately against another toolkit.

## How does a substructure screening fingerprint prefilter work?

A substructure screening fingerprint prefilter compares the bits of the query and each molecule before any graph matching, and keeps only molecules that have every query bit. A subgraph matcher then checks whether each survivor's atoms and bonds connect as the query requires.

![Illustration for How does a substructure screening fingerprint prefilter work?](/blog/substructure-screening-fingerprint-prefilter/image-1-36ffed3fa3f6.webp)

The [Daylight theory manual](https://www.daylight.com/dayhtml/doc/theory/theory.finger.html) calls a fingerprint "a very abstract representation of certain structural features of a molecule." Its method records each atom, each atom with its neighbours, and longer bonded paths. Each pattern then "serves as a seed to a pseudo-random number generator" that picks which bits to set, a step called hashing.

With ethanol, `CCO`, as the query and hydrogens ignored, the paths are C, O, C-C, C-O and C-C-O. A molecule that contains this chain, such as 1-propanol `CCCO`, must contain all five paths, because you can trace each one along the matched atoms.

Ethane `CC` has no oxygen, so it lacks three of the five. The screen rejects it unless other patterns happen to set all the missing bits.

The containment test is one AND and one comparison. Assume these 8-bit vectors, which are made up for the example:

```python
query    = 0b00101001
target_a = 0b10111011
target_b = 0b10110011

(query & target_a) == query  # True: keep
(query & target_b) == query  # False: reject
```

`target_a` has all three query bits, and its extra bits don't affect the result. `target_b` lacks one, so the matcher never sees it.

A pass shows only that the required bits are set. Consider a screen that records which paths occur, with neopentane `CC(C)(C)C` as the query. Pentane `CCCCC` contains the same path types (C, C-C and C-C-C), yet it has no carbon bonded to four other carbons.

Exact verification catches this by solving [subgraph isomorphism](https://mossflux.com/blog/substructure-search-np-complete): it looks for a placement of every query atom and bond onto the target. Pentane has no such placement, so the matcher drops it.

A substructure screening fingerprint prefilter can make two errors, and their costs are unequal:

- **False positive:** costs time, because the matcher has to reject it.
- **False negative:** costs you a correct answer, since a rejected molecule is never checked again.

## Which SMARTS features can a query safely require?

A SMARTS query can safely require a feature only if every possible match must contain it.

| SMARTS construct | Example | Can it set required bits? | Why |
| --- | --- | --- | --- |
| Plain atoms, written bonds | `S(=O)N` | Yes | Present in every match |
| Implicit bond | `cc` | Atoms yes, exact order no | Single or aromatic |
| OR list | `[O,S]`, `[#7,#8]` | Shared traits only | Either branch can match |
| Negation, wildcards | `[!#6]`, `!@`, `*`, `~` | No element or bond order | None named as required |
| Ring constraints | `[R]`, `[r6]`, `@` | Yes, ring traits | Ring membership demanded |
| Recursive `$(...)` | `[$(NC=O)]` | Positive yes, negated no, OR shared | Depends on logical position |

 A query describes a set of molecules, as our comparison of [SMILES and SMARTS](https://mossflux.com/blog/smiles-vs-smarts-difference) explains, and a required bit must hold across that whole set.

Require too much and the screen drops a true match before the matcher sees it. Require too little and verification has more candidates to reject, so caution costs only speed.

### OR lists and operator precedence

Operator precedence decides what the branches of an OR list share. The [Daylight SMARTS chapter](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) lists the logical operators "in order of decreasing precedence": `!`, `&`, `,` and then `;`.

In `[#7,#8;R]`, ring membership applies to nitrogen and oxygen alike, so it's safe to require. In `[#7&R,#8]`, the oxygen branch has no ring condition. Both branches of `[n,N]` are nitrogen, so nitrogen stays required.

### Implicit bonds

An unwritten bond in SMARTS leaves the bond order open. In the Daylight manual's words, "a missing bond symbol is interpreted as 'single or aromatic'". A screen that read `cc` as requiring a single bond would wrongly reject benzene.

### Recursive environments

Recursive SMARTS describes an atom's environment, and Daylight says such definitions "may be considered atomic properties". A positive `[$(NC=O)]` logically implies that the target contains that nitrogen, carbon and double-bonded oxygen.

Don't add those atoms to the outer query's counts. In `[$(NC=O)]C=O`, the environment and the outer pattern can land on the same carbonyl, so one C=O satisfies both.

Negation reverses the logic: `[!$(NC=O)]` rules an environment out and gives a screen nothing to demand. For `[$(NC=O),$(NS=O)]`, only the overlap is safe, such as nitrogen and a double bond to oxygen.

When you build the query's bits, apply these rules term by term:

- Require the feature for written atoms and bonds, non-negated ring conditions and positive recursion.
- Require only the overlap for OR lists, including alternative `$(...)` environments.
- Require nothing from a term that is a wildcard or a negated property.

## What can serve as a substructure screening fingerprint prefilter?

Path, pattern and structural-key fingerprints can screen for substructures when every bit set by a fragment stays set in any molecule containing it; circular ECFP-style fingerprints don't meet that condition.

| Criterion | Path or pattern | Fixed structural keys | Circular ECFP-style |
| --- | --- | --- | --- |
| Bits describe | Paths or generic patterns | A predefined list | Atom neighbourhoods |
| Fragment's bits guaranteed in a larger molecule? | Yes, if features survive added atoms | Yes, if every key survives added atoms | No |
| Example | Daylight, RDKit Pattern | PubChem | ECFP4 |
| Safe as a screen? | Yes, after testing | Yes, after checking each key | No |

### Path and pattern fingerprints

Path and pattern fingerprints suit open-ended SMARTS queries, provided query features are handled safely. The [Daylight fingerprints chapter](https://www.daylight.com/dayhtml/doc/theory/theory.finger.html) contrasts its path-based method with keys: "Unlike a structural key with its pre-defined patterns, the patterns for a molecule's fingerprint are generated from the molecule itself."

The RDKit Book says of its [Pattern fingerprints](https://www.rdkit.org/docs/RDKit_Book.html): "These fingerprints were designed to be used in substructure screening." In RDKit's SubstructLibrary, a [PatternHolder](https://www.rdkit.org/docs/source/rdkit.Chem.rdSubstructLibrary.html) holds fingerprints used to filter molecules.

### Fixed structural keys

Fixed keys fit best when your queries revolve around a known set of fragments. NCBI's [PubChem fingerprint specification](https://ftp.ncbi.nlm.nih.gov/pubchem/specifications/pubchem_fingerprints.txt) shows the design: each bit tests for a feature such as an element count, ring system or atom environment.

Check how each key is defined before you require it. A key that can switch off when atoms are added to a fragment will reject true matches.

### Circular fingerprints

Circular fingerprints record what surrounds each atom, which suits similarity search and structure-activity models. Rogers and Hahn's [Extended-Connectivity Fingerprints paper](https://pubs.acs.org/doi/10.1021/ci100050t) states: "ECFPs were developed specifically for structure-activity modeling." Our guide to [how ECFP4 relates to Morgan fingerprints](https://mossflux.com/blog/ecfp4-vs-morgan-fingerprint) covers the naming and radius.

A two-molecule test shows why they fail as screens. The SMARTS `CCO`, which is ethanol as a fragment, matches isopropanol, `CC(C)O`. Suppose each atom's starting identifier records its heavy neighbours and hydrogens, as in ECFP.

Ethanol's middle carbon has two heavy neighbours and two hydrogens. No isopropanol atom does, so that feature is missing and a bit-containment screen can reject a true match.

## Why do molecules pass the screen and still fail to match?

A molecule passes the screen and still fails to match because fingerprint bits record which features may be present, without saying how they connect or how many there are.

The sulfonamide query `S(=O)(=O)N` shows the connection problem on a fingerprint of linear atom paths. A molecule with a sulfone at one end and a sulfinamide at the other has both `O=S=O` and `O=S-N` paths. It can pass, although neither sulfur carries the whole group.

Counts cause the same trouble. If a query needs two sulfonamide groups, a target with one can set every required bit, because a presence bit only says "at least once". 

### Collisions from hashing and folding

Hashing adds false positives you can tune. In the [Daylight theory manual](https://www.daylight.com/dayhtml/doc/theory/theory.finger.html), each pattern produces a small set of bits that is "added (with a logical OR) to the fingerprint." Two different patterns can land on the same bit, which is called a collision.

The manual also describes folding, which shortens a fingerprint: "we divide it into two equal halves then combine the two halves using a logical OR." The result has a higher bit density, meaning a larger share of its bits are on. A narrow or heavily folded fingerprint gives unrelated features more chances to cover a query's bits.

Collisions add candidates without removing true matches, as long as query and target use identical feature generation, hash, width and folding. Change one on either side and the containment test is no longer valid.

### What a false positive costs

Each false positive costs one more subgraph isomorphism call, the atom-by-atom graph match that confirms or rejects a candidate. That matching problem is [NP-complete](https://mossflux.com/blog/substructure-search-np-complete), so a wider fingerprint can repay its extra memory when it rejects enough molecules before this step.

## How does VF2 verify candidates, and when should it stop?

In chemistry, atoms are the graph's points and bonds are the lines joining them. Subgraph isomorphism asks whether the query's graph fits inside the molecule's graph.

For the sulfonamide query `S(=O)(=O)N`, the matcher might first pair the query sulfur with a sulfur in the target. Next it tries an oxygen and runs a feasibility check: is the element right, is it joined to that sulfur by a double bond, and is the atom still unused?

If the check passes, the mapping grows by one pair. If no target atom passes, the matcher backtracks: it undoes an earlier choice and tries the next one. Pairing all four query atoms produces a match.

### Why the worst case is slow

Subgraph isomorphism is NP-complete, meaning no known algorithm solves every case in polynomial time.

A fingerprint screen reduces how many molecules reach the matcher, but [NP-complete substructure search](https://mossflux.com/blog/substructure-search-np-complete) can still be slow on the survivors.

### Deadlines and hit limits

If people you don't trust can send queries to your server, give every search a deadline. When time runs out, return an error. A partial list can look complete, so a caller might read a missing molecule as a non-match.

mossflux follows this rule for its [substructure search deadline](https://mossflux.com/blog/substructure-search-hard-deadline): "Past it, mossflux returns an error, never a partial list."

A hit limit caps how many matches come back, such as 100 rows from a longer list, and leaves the set of matching molecules unchanged. Your response should tell the caller when more matches exist.

## How does a sulfonamide query run from SMARTS to verified hits?

Take the SMARTS `S(=O)(=O)N`. The parser reads one sulfur, two double-bonded oxygens and a nitrogen. Uppercase matters: [Daylight's SMILES manual](https://www.daylight.com/dayhtml/doc/theory/theory.smiles.html) writes aliphatic atoms in capitals and aromatic ones in lower case. An aromatic ring nitrogen, as in `CS(=O)(=O)n1cccc1`, therefore doesn't match `N`.

Our [guide to writing a sulfonamide SMARTS](https://mossflux.com/blog/substructure-search-sulfonamide-smarts) compares stricter forms.

Perception marks which atoms are in rings or aromatic, using mossflux's own Hückel model. The [mossflux design docs](https://mossflux.com/docs/design) then describe three stages:

1. The path screen, a superset filter, discards molecules that can't match and never drops a match.
2. The census holds 32 count classes, and exact classes answer without the matcher.
3. VF2 verifies atom-by-atom pairings for the candidates that still need it.

### Run it from the command line, REST or MCP

On the command line, `mossflux substruct` searches a SMILES file. Its arguments are listed in the [CLI reference](https://mossflux.com/docs/cli):

```sh
mossflux substruct --help
```

For REST, start a server on your own file, then send the query from a second terminal:

```sh
mossflux serve --db mylib=library.smi
curl http://localhost:8080/v1/substructure \
  -H 'Content-Type: application/json' \
  -d '{"smarts":"S(=O)(=O)N","db":"mylib","limit":10,"offset":0,"timeout_ms":5000}'
```

An MCP client calls the `substructure_search` tool with these parameters:

```json
{"name": "substructure_search", "arguments": {"smarts": "S(=O)(=O)N", "db": "mylib", "limit": 10}}
```

Stereochemistry is parsed and ignored, and there's no salt stripping or tautomer handling, so prepare your library first. The [exact substructure search API guide](https://mossflux.com/blog/exact-substructure-search-api) covers limits and errors.

### Memory and throughput

To operate the server, budget for an in-memory index that's rebuilt at each start and isn't saved to disk. On ChEMBL 37 (2,896,304 molecules), the [deployment docs](https://mossflux.com/docs/deploy) give a build time of 33 to 41 s and a 5.1 GB index, about 2.5 KB of RAM per molecule.

For other library sizes, see our guide to [sizing a fingerprint index in memory](https://mossflux.com/blog/fingerprint-index-memory-footprint).

The [mossflux benchmarks](https://mossflux.com/docs/benchmarks) report 5.2 to 160 million molecules a second per thread over a 17-query battery: 2M ChEMBL rows, 8 threads, AMD EPYC 9645 VM, median of 3. No billion-scale substructure claim is made. Timings predate the 2026-10-03 hardening pass and weren't re-measured.

To run the sulfonamide pattern without installing anything, [try the demo on ChEMBL 37](https://mossflux.com/#demo).

## How can you prove a screen loses no true hits?

You prove a screen loses no true hits, for the queries and data you test, by getting identical row sets from the screened search and a brute-force scan that uses the same matcher and perception.

To test a substructure screening fingerprint prefilter, you need:

- a fixed SMILES file
- a saved list of SMARTS queries
- a second toolkit such as RDKit

Then work through these steps.

1. Build the reference. Run the matcher on every parsed row with the screen and any count-based shortcut switched off, and save the row IDs. A timed-out query has no reference, so rerun it with more time.

2. Cover the hard query forms. Include OR (`[N,O]C=O`), negation (`[!#6]`), wildcard (`C*O`), ring (`[R]`, `c1ccccc1`) and recursive (`[$(C=O)]N`) queries. Each form should return at least one hit somewhere in your data, because two empty sets prove little.

3. Compare row sets. Run the same queries through the screened path on the same file. The test passes when no row is missing and none is extra. Hit counts and capped lists aren't enough, since different rows can give equal totals.

4. Run a differential test. Send identical SMILES and SMARTS to RDKit and compare row IDs. The test passes when the sets agree, or when you can explain every differing row.

5. Triage disagreements. Reduce each one to a single molecule and query, then check parsing, perception and the screen in that order.

The mossflux [correctness documentation](https://mossflux.com/docs/correctness) describes both kinds of test: a brute-force oracle, `brute.rs`, and an RDKit differential in which 114 of 114 queries agree.

### Trace a disagreement to its stage

Work through these questions on the reduced case:

- Did both toolkits accept both strings and read the same atoms, bonds and hydrogen counts? If they didn't, the difference is in parsing.
- Do they flag the same rings and aromatic atoms? mossflux applies [its own Hückel model](https://mossflux.com/docs/design), so check this before blaming the screen.
- Does your brute-force scan find a row that your screened search drops? If it does, the screening stage has a bug.

If both of your paths agree but RDKit differs after parsing and perception match, inspect how each matcher reads that SMARTS primitive. Brute force can't expose a matcher error that both paths share.

Keep every reduced case as a regression test, and rerun the suite after any change to the parser, perception, screen or matcher. Our guide to [running a Rust SMARTS engine](https://mossflux.com/blog/rust-smarts-engine) covers the search you'd test.

A passing suite is strong evidence that your substructure screening fingerprint prefilter is safe over those queries and rows. It isn't a mathematical proof for all inputs.

## Frequently asked questions

### Is substructure search the same as Tanimoto similarity search?

Substructure search and Tanimoto similarity search answer different questions. Substructure search returns every molecule that contains your query pattern, checked by graph matching. Similarity search scores shared fingerprint bits, then returns molecules above a threshold or the k nearest.

A high score doesn't show that one molecule contains the other. The difference between [SMILES and SMARTS queries](https://mossflux.com/blog/smiles-vs-smarts-difference) reflects that split.

### Can mossflux screen SDF or InChI input?

Convert SDF, MOL or InChI records to SMILES first, because mossflux doesn't read those formats. The [`mossflux substruct` command](https://mossflux.com/docs/cli) runs your SMARTS over a SMILES file.

After conversion, compare record counts and check any rejected rows, so a failed conversion doesn't silently remove a compound from your search.

### Do I need to rebuild the index after a server restart?

You don't run a separate rebuild step, because the server builds its index again in memory at every start. Have your load balancer or orchestrator wait on [the `/ready` endpoint](https://mossflux.com/docs/deploy), which returns 503 until the databases are loaded, before it sends searches.

### Can I add a screen without changing which molecules match?

You can, provided the substructure screening fingerprint prefilter rejects only molecules that can't match the query. Your existing matcher must still check each survivor using the same ring and aromaticity rules. The matching rows then stay the same, while the number of graph searches can fall.

## Run your SMARTS queries against brute force on your own library

Start with the command line tool and a SMILES file you already know.

```sh
RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli
```

mossflux is [free and open source](https://github.com/loruorg/mossflux) under `MIT OR Apache-2.0`.

Next, save three test queries: an OR list such as `[#6][N,O]`, a negation such as `[!C]=O`, and a recursive pattern such as `[NX3;!$(NC=O)]`. Run each with `mossflux substruct`, then compare the matching row IDs with a brute-force scan of the same file.

If you check against another toolkit, trace every differing row to its cause before you change anything. Once no true hit goes missing, you can put the screened search behind an [exact substructure search API](https://mossflux.com/blog/exact-substructure-search-api).

**[Run it on your library](https://mossflux.com/#get)** with those three queries first.

## Sources

[mossflux](https://mossflux.com) · [Daylight Theory Manual: Fingerprints](https://www.daylight.com/dayhtml/doc/theory/theory.finger.html) · [Daylight Theory Manual: SMARTS - A Language for Describing…](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) · [The RDKit Book](https://www.rdkit.org/docs/RDKit_Book.html) · [mossflux design](https://mossflux.com/docs/design) · [mossflux API](https://mossflux.com/docs/cli) · [mossflux deploy](https://mossflux.com/docs/deploy) · [mossflux benchmarks](https://mossflux.com/docs/benchmarks). Every other source is linked where the article cites it.

Facts checked on 28 December 2026 against 18 sources.
