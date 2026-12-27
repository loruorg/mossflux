---
description: What is the SMILES vs SMARTS difference? A SMILES is one molecule and gets ranked neighbours; a SMARTS is a pattern and gets every match. Learn which to use.
faq:
  - answer: SMIRKS is a notation for reaction transforms built on SMARTS, while SMARTS describes a single pattern to find. SMIRKS writes reactant and product patterns with atom maps, so one string says which atoms and bonds change. It describes a pair of patterns and the change between them. mossflux parses atom maps in a SMARTS and ignores them.
    question: What is the difference between SMIRKS and SMARTS?
  - answer: CXSMILES and CXSMARTS add feature fields to SMILES and SMARTS, placed after the string inside pipe characters. Chemaxon documents the layout as the SMILES string, a space, then |feature1,feature2,...|. Plain SMILES parsers either ignore that tail or treat it as a comment.
    question: What do CXSMILES and CXSMARTS add to SMILES and SMARTS?
  - answer: Call MolToSmarts in RDKit on the molecule you already have to produce its SMARTS string. The RDKit SMILES and SMARTS processing documentation lists this function. Edit the result by hand, swapping atoms for wildcards or lists, before you search with it.
    question: How do I get a SMARTS from a molecule I already have?
  - answer: mossflux accepts a SMARTS of up to 2,048 atoms and accepts a query of up to 4,096 bytes. A SMILES in mossflux can be larger, with up to 65,534 atoms, so the SMARTS cap is the tighter one of the two.
    question: What size limits does mossflux put on a SMARTS query?
image: /blog/smiles-vs-smarts-difference/featured-293ed44e233f.webp
image_alt: Illustration for What is the difference between SMILES and SMARTS?
publishDate: "2026-12-27"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/smiles-vs-smarts-difference#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q7544680\",\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q170409\",\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]}],\"datePublished\":\"2026-12-27\",\"description\":\"What is the SMILES vs SMARTS difference? A SMILES is one molecule and gets ranked neighbours; a SMARTS is a pattern and gets every match. Learn which to use.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"SMIRKS is a notation for reaction transforms built on SMARTS, while SMARTS describes a single pattern to find. SMIRKS writes reactant and product patterns with atom maps, so one string says which atoms and bonds change. It describes a pair of patterns and the change between them. mossflux parses atom maps in a SMARTS and ignores them.\"},\"name\":\"What is the difference between SMIRKS and SMARTS?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"CXSMILES and CXSMARTS add feature fields to SMILES and SMARTS, placed after the string inside pipe characters. Chemaxon documents the layout as the SMILES string, a space, then |feature1,feature2,...|. Plain SMILES parsers either ignore that tail or treat it as a comment.\"},\"name\":\"What do CXSMILES and CXSMARTS add to SMILES and SMARTS?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Call MolToSmarts in RDKit on the molecule you already have to produce its SMARTS string. The RDKit SMILES and SMARTS processing documentation lists this function. Edit the result by hand, swapping atoms for wildcards or lists, before you search with it.\"},\"name\":\"How do I get a SMARTS from a molecule I already have?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mossflux accepts a SMARTS of up to 2,048 atoms and accepts a query of up to 4,096 bytes. A SMILES in mossflux can be larger, with up to 65,534 atoms, so the SMARTS cap is the tighter one of the two.\"},\"name\":\"What size limits does mossflux put on a SMARTS query?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q36534\",\"@type\":\"Thing\",\"description\":\"process that results in the interconversion of chemical species\",\"name\":\"Chemical reaction\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_reaction\",\"https://www.wikidata.org/wiki/Q36534\",\"https://www.google.com/search?kgmid=/m/01vx5\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2270\",\"@type\":\"Thing\",\"description\":\"hydrocarbon compound consisting of a 6-sided ring\",\"name\":\"Benzene\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Benzene\",\"https://www.wikidata.org/wiki/Q2270\",\"https://www.google.com/search?kgmid=/m/01c36\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q124450357\",\"@type\":\"Thing\",\"description\":\"superset of \\\"reaction SMILES\\\" and a subset of \\\"reaction SMARTS\\\", is a line notation for specifying reaction transforms\",\"name\":\"SMIRKS\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMIRKS\",\"https://www.wikidata.org/wiki/Q124450357\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q210390\",\"@type\":\"Thing\",\"description\":\"phenomenon providing chemical stability in resonating hybrids of cyclic organic compounds\",\"name\":\"Aromaticity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Aromaticity\",\"https://www.wikidata.org/wiki/Q210390\",\"https://www.google.com/search?kgmid=/m/01jsm7\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q5090292\",\"@type\":\"Organization\",\"description\":\"chemoinformatics company\",\"name\":\"Chemaxon\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemaxon\",\"https://www.wikidata.org/wiki/Q5090292\",\"https://www.google.com/search?kgmid=/m/02qgrz7\"]}],\"name\":\"What is the difference between SMILES and SMARTS?\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/P4wSBdhDta74WwAla54cP0vRSrxYSeSW.webp\"},\"url\":\"https://mossflux.com/blog/smiles-vs-smarts-difference\"},{\"@id\":\"https://mossflux.com/blog/smiles-vs-smarts-difference#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q7544680\"},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q170409\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"4. SMARTS - A Language for Describing Molecular Patterns - Daylight\",\"url\":\"https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux correctness\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux design\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com\"},{\"@type\":\"CreativeWork\",\"name\":\"Subgraph isomorphism problem - Wikipedia\",\"url\":\"https://en.wikipedia.org/wiki/Subgraph_isomorphism_problem\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux API docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux CLI docs\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux CLI\",\"url\":\"https://mossflux.com/blog/smarts-carboxylic-acid\"},{\"@type\":\"CreativeWork\",\"name\":\"Chemaxon Extended SMILES and SMARTS - CXSMILES and CXSMARTS\",\"url\":\"https://docs.chemaxon.com/latest/formats_chemaxon-extended-smiles-and-smarts-cxsmiles-and-cxsmarts.html\"},{\"@type\":\"CreativeWork\",\"name\":\"SMILES and SMARTS Processing | rdkit/rdkit | DeepWiki\",\"url\":\"https://deepwiki.com/rdkit/rdkit/3.1-smiles-and-smarts-processing\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mossflux repository\",\"url\":\"https://mossflux.com/#get\"}],\"dateModified\":\"2026-12-27\",\"datePublished\":\"2026-12-27\",\"description\":\"What is the SMILES vs SMARTS difference? A SMILES is one molecule and gets ranked neighbours; a SMARTS is a pattern and gets every match. Learn which to use.\",\"headline\":\"What is the difference between SMILES and SMARTS?\",\"image\":\"https://api.birchseek.com/m/P4wSBdhDta74WwAla54cP0vRSrxYSeSW.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/smiles-vs-smarts-difference#webpage\"},\"keywords\":[\"smiles vs smarts difference\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/smiles-vs-smarts-difference#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q36534\"},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2270\"},{\"@id\":\"https://www.wikidata.org/wiki/Q124450357\"},{\"@id\":\"https://www.wikidata.org/wiki/Q210390\"},{\"@id\":\"https://www.wikidata.org/wiki/Q5090292\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":2577},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"type of molecular fingerprint\",\"name\":\"extended-connectivity fingerprint\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q126094665\"]},{\"@type\":\"Thing\",\"description\":\"oxoacid having the structure RC(=O)OH, used as a suffix in systematic name formation to denote the –C(=O)OH group including its carbon atom\",\"name\":\"Carboxylic acid\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Carboxylic_acid\",\"https://www.wikidata.org/wiki/Q134856\",\"https://www.google.com/search?kgmid=/m/01ts1\"]},{\"@type\":\"Thing\",\"description\":\"data structure for database query optimization at the expense of write and storage to maintain the index structure\",\"name\":\"Database index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Database_index\",\"https://www.wikidata.org/wiki/Q580427\",\"https://www.google.com/search?kgmid=/m/05q990\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - smiles
  - smarts
  - substructure search
  - similarity search
  - cheminformatics
title: What is the difference between SMILES and SMARTS?
---

**The smiles vs smarts difference: a SMILES string describes one specific molecule, while a SMARTS string describes [a pattern that many molecules match](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html). `S(=O)(=O)N` read as SMILES is one molecule with hydrogens filled by valence; read as SMARTS it is any S(=O)(=O)N unit, with any substituents and any hydrogen count. A SMILES query returns ranked near neighbours, and a SMARTS query returns every molecule containing the pattern.**

The same characters pasted into a compound search can return one molecule's neighbours or every molecule that contains a unit. The result depends on which set of rules the engine reads them under. Aspirin, `CC(=O)Oc1ccccc1C(=O)O`, splits the same way.

If you search compound libraries or put molecular search behind an API, the SMILES vs SMARTS difference decides what comes back. Once you've got it, you can choose the right notation for each task, write the query and predict which rows come back.

> **Key Takeaways**
> - Operator precedence changes hit counts: on aspirin, `[c,n;H1]` hits four atoms and `[c,n&H1]` hits six.
> - `c` and `a` follow the aromaticity model of the toolkit that perceives the molecule. mossflux uses its own Hückel model.
> - A SMARTS search that passes its deadline returns an error, never a partial list, according to [mossflux's correctness page](https://mossflux.com/docs/correctness).
> - [mossflux's design notes](https://mossflux.com/docs/design) say it parses but ignores chirality and atom maps, and has no salt or tautomer handling.

## What is the SMILES vs SMARTS difference?

SMILES and SMARTS differ in what a string stands for: a SMILES fixes every atom and bond of one molecule, and a SMARTS lets atoms and bonds carry wildcards, logic and recursion, so it matches many molecules. Most SMILES are valid SMARTS, but the same characters don't always mean the same thing.

| Reading rule | SMILES | SMARTS |
| --- | --- | --- |
| What the string is | One molecule | One pattern |
| What `N` means | Nitrogen, hydrogens filled by valence | Any aliphatic nitrogen, any hydrogen count |
| Hydrogens | Implicit, filled by valence | Counted only when `H<n>` is written |
| Omitted bond | Single, or aromatic between aromatic atoms | Single or aromatic |
| What a search does | Fingerprint, ranked by Tanimoto | Subgraph match, every hit or none |

These symbols look alike in both languages and change meaning between them:

| Symbol | Read as SMILES | Read as SMARTS |
| --- | --- | --- |
| `C` | Carbon, hydrogens from valence | Any aliphatic carbon |
| `c` | Aromatic carbon | Any aromatic carbon, any hydrogen count |
| `[H]` | A hydrogen atom | A hydrogen atom |
| `[*H2]` | Unknown atom with two hydrogens | Any atom with two hydrogens |

The [Daylight SMARTS chapter](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) lists `C` as an "aliphatic carbon atom" and `c` as an "aromatic carbon atom". Its bond primitives treat an unwritten bond as "single or aromatic".

Hydrogen counts in SMARTS come from primitives such as the "total-H-count" form `H<n>`, so `[*H2]` constrains a neighbour's count and `[H]` names an atom.

In a SMILES, an unbracketed organic-subset atom such as `N` gets implicit hydrogens from its valence, as the Daylight SMILES chapter and the OpenSMILES specification describe. In SMARTS the same `N` doesn't carry a hydrogen rule at all.

Sulfonamide, `S(=O)(=O)N`, shows the SMILES vs SMARTS difference in detail. As a SMILES it is sulfur with two double-bonded oxygens and a single-bonded nitrogen, with hydrogens added to fill each valence.

As a SMARTS it is any aliphatic sulfur with two double-bonded oxygens and a single-bonded aliphatic nitrogen, whatever else is attached. Our [sulfonamide SMARTS walk-through](https://mossflux.com/blog/substructure-search-sulfonamide-smarts) shows what each form matches and misses.

## How do SMARTS primitives and operators match aspirin?

SMARTS primitives and operators match aspirin atom by atom: each atom expression either hits a heavy atom of `CC(=O)Oc1ccccc1C(=O)O` or misses it, so every result can be counted by hand.

Number the heavy atoms left to right. Atom 1 is the methyl carbon, 2 the acetyl carbon, 3 its `=O`, 4 the ester oxygen and 5 the ring carbon bearing that oxygen.

Atoms 6 to 9 are the four ring CH carbons, 10 the ring carbon bearing the acid, 11 the acid carbon, 12 its `=O` and 13 the OH oxygen.

[Daylight's table of atomic primitives](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) defines the counts. `D<n>` counts explicit connections, `X<n>` counts total connections including implicit hydrogens, and `v<n>` is total valence.

`H<n>` is the total hydrogen count and `h<n>` the implicit hydrogen count. `x<n>` counts ring connections, `R<n>` the rings an atom belongs to, `r<n>` its smallest ring size, and `+` or `-` the charge.

| SMARTS | Atoms hit |
|---|---|
| `C` | 1, 2, 11 |
| `c` | 5 to 10 |
| `[O;D1]` | 3, 12, 13 |
| `[O;X2]` | 4, 13 |
| `[c;D3]` | 5, 10 |
| `[c;R1;r6]` | 5 to 10 |
| `[c;h1]` | 6 to 9 |
| `[O-]` | none |

Atom 13 is `D1` because the implicit hydrogen isn't an explicit connection, yet it is `X2` because `X` counts that hydrogen.

Operators bind in this order: `!` first, then `&`, then `,`, then `;`. The same chapter gives the consequence: `&` binds tighter than `,`, and `;` binds loosest, so `[c,n&H1]` matches any aromatic carbon or an aromatic NH, while `[c,n;H1]` needs one hydrogen on either.

On aspirin, `[c,n;H1]` hits atoms 6, 7, 8 and 9, the four ring CH carbons. `[c,n&H1]` accepts any aromatic carbon and hits atoms 5 to 10. Aspirin has no aromatic nitrogen, so the `n&H1` branch adds nothing, and one swapped character moves the count from 4 hits to 6.

The pattern `[CX3](=O)[OX2H1]` is an `&` chain on each atom, and it hits only atom 11. Atom 2 also has three connections and a double-bonded oxygen, but its single-bonded oxygen (atom 4) carries no hydrogen. Our [carboxylic acid SMARTS guide](https://mossflux.com/blog/smarts-carboxylic-acid) covers this pattern in full.

A recursive `$(...)` tests the neighbourhood of one atom. The pattern `[OX2;$(O-c)]` asks for a two-connected oxygen that starts a match of `O-c`, and atom 4 qualifies.

Atom 13 is also `X2`, but it bonds to the aliphatic carbon 11, so it fails. More cases are in our [SMARTS recursion examples](https://mossflux.com/blog/smarts-recursion-examples).

## What happens when you run a SMILES string as a SMARTS query?

A SMILES string run as a SMARTS query is read as a pattern, so the engine asks whether the fragment occurs inside a molecule instead of whether the molecule is the same.

As a SMILES, `c1ccccc1` is benzene. As a SMARTS it means any six-membered ring of aromatic carbons, so it matches the ring in aspirin even though that ring carries two substituents.

Three rules change the question:

- A SMILES fills hydrogens in by valence. A SMARTS atom with no `H` primitive puts no condition on hydrogen count.
- Lowercase `c` matches an atom the toolkit has perceived as aromatic, whatever the query string looked like. `C1=CC=CC=C1` asks for aliphatic carbons instead, so it misses aspirin's ring.
- Atoms outside the pattern are never checked, so extra groups on a matched ring don't block a hit.

That's the SMILES vs SMARTS difference in practice: one string, two different questions. Want one molecule's near neighbours? Send the SMILES to the similarity endpoint. To find every molecule that contains the fragment, send it to the substructure endpoint.

## Why can toolkits disagree on SMARTS aromatic matches?

Toolkits can disagree on SMARTS aromatic matches because `c` and `a` test the aromaticity that a toolkit perceives, and each toolkit perceives it under its own rules.

A SMARTS `c` asks whether the perception step that runs after parsing has marked the atom aromatic. The Daylight SMARTS manual defines the primitive as aromatic carbon; the mark itself comes from the toolkit.

If two toolkits use different ring models, a borderline ring can be aromatic in one and aliphatic in the other. The query `c1ccccc1` then hits that molecule in the first toolkit and misses it in the second, with the same query text and no error from either.

A Kekulé SMILES (`C1=CC=CC=C1`) and a lowercase one (`c1ccccc1`) reach the same perceived state only in a toolkit that perceives rings. An engine that perceives them under one stated model gives one answer for both.

[mossflux's design notes](https://mossflux.com/docs/design) say it perceives rings and aromaticity with the project's own Hückel model, written in the project with no external chemistry library. A `c` query therefore means the same thing on every run and on every transport.

In [mossflux's RDKit differential](https://mossflux.com/docs/correctness), 114 of 114 queries agree. That result covers that query set only and promises nothing for other rings or queries.

For worked aromatic patterns, see [how to match an aromatic nitrogen ring in SMARTS](https://mossflux.com/blog/smarts-match-aromatic-nitrogen-ring). For a side-by-side of the two tools, see [mossflux vs RDKit SMARTS](https://mossflux.com/blog/mossflux-vs-rdkit-smarts).

## How does a similarity query differ from a substructure query?

A similarity query asks which molecules resemble one molecule, and a substructure query asks which molecules contain a pattern.

A SMILES query goes through a fingerprint. The server turns it into a binary fingerprint, a row of 0 and 1 bits, and compares it with every stored fingerprint by Tanimoto score: shared on-bits divided by the bits set in either.

Those bits are mossflux's own and don't match RDKit bit for bit. The [difference between ECFP4 and Morgan fingerprints](https://mossflux.com/blog/ecfp4-vs-morgan-fingerprint) has its own page.

The answer is a ranked list of near neighbours. A threshold search returns every molecule with Tanimoto >= t, and a kNN search returns the k nearest.

A SMARTS query goes to a matcher. [The Daylight manual](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) describes "finding a particular pattern (subgraph) in a molecule (graph)", so the answer is every molecule that contains the pattern, with no score.

In both cases, the [mossflux home page](https://mossflux.com) says, "every result matches a brute-force scan".

```text
POST /v1/similarity    {"smiles": "CC(=O)Oc1ccccc1C(=O)O", "threshold": 0.7}
POST /v1/substructure  {"smarts": "S(=O)(=O)N", "timeout_ms": 10000}
```

Because a SMARTS is a pattern and not a fingerprint, the engine can't compare bits. It runs these stages before the final match:

1. Parse the SMARTS into a query graph.
2. Perceive rings and aromaticity in the query and the molecules.
3. Path screen, which [mossflux's design notes](https://mossflux.com/docs/design) describe as "a superset filter that never drops a match". It rejects only molecules that provably can't match.
4. Census, which uses "32 count classes". Atom counts that settle the answer outright skip the matcher.

The final match needs a time limit. [Wikipedia](https://en.wikipedia.org/wiki/Subgraph_isomorphism_problem) states that subgraph isomorphism "is therefore NP-complete", so a short query can take exponential time on an awkward molecule. A similarity scan has no such case, because its cost depends on the number of bits.

mossflux therefore runs a substructure search under a deadline. The API docs set the server default at 10 s and the maximum at 60 s.

Past the deadline, [the CLI docs](https://mossflux.com/docs/cli) say, "the answer is an error, never a partial list". A partial list would look like a complete answer.

For a worked SMARTS on a real library, see our [sulfonamide substructure search](https://mossflux.com/blog/substructure-search-sulfonamide-smarts).

## How do you send each query to mossflux?

mossflux takes a SMARTS through `mossflux substruct` on the command line or `POST /v1/substructure` over REST, and a SMILES through `POST /v1/similarity`.

On the command line, pass your SMILES file and the SMARTS `[CX3](=O)[OX2H1]` to `mossflux substruct`, and add `--limit 20`. That SMARTS is a carboxylic acid, covered in our [SMARTS carboxylic acid guide](https://mossflux.com/blog/smarts-carboxylic-acid).

The output shows the exact count of matching molecules and at most 20 printed hits, because `--limit` caps only the printed hits. For a query you don't control, add `--timeout`. Argument order and the other flags are in the CLI documentation.

Over REST, start `mossflux serve` on a SMILES file and wait for `/ready`; [how to build a molecular search service](https://mossflux.com/blog/build-molecular-search-service) covers the setup.

```json
{"smarts": "[CX3](=O)[OX2H1]", "limit": 20, "offset": 0, "timeout_ms": 10000, "db": "chembl"}
```

The hits are capped only by `limit` and the per-request ceiling.

This body sends aspirin:

```json
{"smiles": "CC(=O)Oc1ccccc1C(=O)O", "threshold": 0.7, "limit": 20, "db": "chembl"}
```

Use `k` for the nearest neighbours instead. Both bodies point at the same database. Only the endpoint and the query field change, and that's the SMILES vs SMARTS difference showing up in the API.

The `db` value is the name you gave with `--db NAME=PATH`. Send the same bodies to [the demo](https://mossflux.com/#demo) to try both calls first.

## How does the SMILES vs SMARTS difference decide what you write?

The SMILES vs SMARTS difference comes down to intent. Write a SMILES when you've got one molecule and want its neighbours, and a SMARTS when you can describe the group you want.

1. Find near neighbours of a known compound: write a SMILES. The results come back ranked by Tanimoto score, best first.
2. Find every member of a chemotype or functional group: write a SMARTS. You get every molecule that contains the pattern, with no ranking.
3. Store or share a library: write SMILES, one molecule per line, in a plain file that any toolkit can read.
4. Turn a molecule into a starting query: run RDKit `MolToSmarts` on it, then edit the atoms you want to loosen. The SMARTS matches the original molecule and can be relaxed one atom at a time (see our [SMARTS query writing guide](https://mossflux.com/blog/smarts-query-writing-guide)).
5. Describe a reaction transform: write a SMIRKS, which uses SMARTS-style atoms. It gives a rule that rewrites reactant patterns into product patterns, and no hit list.

## Frequently asked questions

### What is the difference between SMIRKS and SMARTS?

[Daylight's theory manual](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) describes SMIRKS as a notation for reaction transforms built on SMARTS: it writes reactant and product patterns with atom maps, so one string says which atoms and bonds change. A SMARTS describes one pattern to find.

### What do CXSMILES and CXSMARTS add to SMILES and SMARTS?

They add feature fields after the string, inside pipe characters. [Chemaxon documents the layout](https://docs.chemaxon.com/latest/formats_chemaxon-extended-smiles-and-smarts-cxsmiles-and-cxsmarts.html) as the SMILES, a space, then |feature1,feature2,...|, and plain SMILES parsers ignore that tail or treat it as a comment.

### How do I get a SMARTS from a molecule I already have?

Call MolToSmarts in RDKit, which the [RDKit SMILES and SMARTS processing documentation](https://deepwiki.com/rdkit/rdkit/3.1-smiles-and-smarts-processing) lists. Edit the result by hand, swapping atoms for wildcards or lists, before you search with it.

### Is every SMILES a valid SMARTS?

Most SMILES are valid SMARTS, but the same characters don't always mean the same thing. Read as a SMARTS, the string becomes a pattern, so hydrogens aren't filled in by valence. That's the core of the SMILES vs SMARTS difference.

## Run both query types on your own SMILES library

Take a SMILES file you already trust and run one query of each type over it.

mossflux [installs from source](https://mossflux.com/docs/cli).

```sh
RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli
```

Then run the two queries:

1. Send a SMILES from your file to `POST /v1/similarity` and keep the ranked list.
2. Run `mossflux substruct` with a SMARTS such as `S(=O)(=O)N` over the same file and keep the rows.
3. Diff both lists against a brute-force scan of the same file, using the same fingerprints for the similarity check.

To run the same queries over a public collection, see [how to search ChEMBL by SMILES locally for free](https://mossflux.com/blog/search-chembl-smiles-locally).

[Run it on your library](https://mossflux.com/#get). mossflux is free and open source, under MIT OR Apache-2.0.

## Sources

[4. SMARTS - A Language for Describing Molecular Patterns…](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) · [mossflux design](https://mossflux.com/docs/design) · [mossflux correctness](https://mossflux.com/docs/correctness) · [mossflux · exact similarity search at billions of molecules…](https://mossflux.com) · [Subgraph isomorphism problem - Wikipedia](https://en.wikipedia.org/wiki/Subgraph_isomorphism_problem) · [mossflux API docs](https://mossflux.com/docs/api) · [mossflux CLI docs](https://mossflux.com/docs/cli) · [mossflux CLI](https://mossflux.com/blog/smarts-carboxylic-acid). Every other source is linked where the article cites it.

Facts checked on 24 December 2026 against 11 sources.
