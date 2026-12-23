---
description: Does a Tanimoto 1.0 mean the same compound? No, only equal bit vectors. Learn how collisions and preprocessing mislead, and confirm identity with InChI.
faq:
  - answer: "A score of 1.0 means the same thing in both, because Dice and Tanimoto each reach 1.0 only when the two bit vectors are equal. They are still different coefficients. Dice is 2c / (a + b), which equals 2T / (1 + T), so a 0.9 doesn't translate between them."
    question: Is a Dice score of 1.0 the same as a Tanimoto of 1.0?
  - answer: "Not by itself, because no Tanimoto cutoff has that meaning across fingerprints. A 0.99 only means something when tied to one fingerprint, width and implementation. It doesn't guarantee structural similarity, so the score alone can't confirm that two molecules are near-identical."
    question: Does a Tanimoto of 0.99 mean a near-identical molecule?
  - answer: "A stereoisomer or salt form can score 1.0 against its parent when the fingerprint doesn't encode the difference, and it can't score 1.0 when the fingerprint does encode it. Preprocessing decides the rest. Canonicalise salts, tautomers and stereo before ingestion, then compare the canonical structures."
    question: Will a stereoisomer or a salt form score 1.0 against its parent?
publishDate: "2026-12-23"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/tanimoto-same-compound#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q865360\",\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\"]}],\"datePublished\":\"2026-12-23\",\"description\":\"Does a Tanimoto 1.0 mean the same compound? No, only equal bit vectors. Learn how collisions and preprocessing mislead, and confirm identity with InChI.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A score of 1.0 means the same thing in both, because Dice and Tanimoto each reach 1.0 only when the two bit vectors are equal. They are still different coefficients. Dice is 2c / (a + b), which equals 2T / (1 + T), so a 0.9 doesn't translate between them.\"},\"name\":\"Is a Dice score of 1.0 the same as a Tanimoto of 1.0?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Not by itself, because no Tanimoto cutoff has that meaning across fingerprints. A 0.99 only means something when tied to one fingerprint, width and implementation. It doesn't guarantee structural similarity, so the score alone can't confirm that two molecules are near-identical.\"},\"name\":\"Does a Tanimoto of 0.99 mean a near-identical molecule?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A stereoisomer or salt form can score 1.0 against its parent when the fingerprint doesn't encode the difference, and it can't score 1.0 when the fingerprint does encode it. Preprocessing decides the rest. Canonicalise salts, tautomers and stereo before ingestion, then compare the canonical structures.\"},\"name\":\"Will a stereoisomer or a salt form score 1.0 against its parent?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q18216\",\"@type\":\"Thing\",\"description\":\"medication used to treat pain and decrease the risk of heart disease\",\"name\":\"Aspirin\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Aspirin\",\"https://www.wikidata.org/wiki/Q18216\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q186011\",\"@type\":\"Thing\",\"description\":\"subdiscipline of chemistry about stereoisomers and the relative spatial arrangement of atoms\",\"name\":\"Stereochemistry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Stereochemistry\",\"https://www.wikidata.org/wiki/Q186011\"]}],\"name\":\"Does a tanimoto 1.0 mean the same compound?\",\"url\":\"https://mossflux.com/blog/tanimoto-same-compound\"},{\"@id\":\"https://mossflux.com/blog/tanimoto-same-compound#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q865360\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Molecular Fingerprints and Tanimoto Similarity — Worked Examples\",\"url\":\"https://dev.to/_0a63a9baa4fb1573c27f8/molecular-fingerprints-and-tanimoto-similarity-worked-examples-317d\"},{\"@type\":\"CreativeWork\",\"name\":\"Tanimoto Similarity: Definition \\u0026 Formula for Cheminformatics\",\"url\":\"https://inferensys.com/glossary/biomarker-identification-systems/drug-target-interaction-prediction/tanimoto-similarity\"},{\"@type\":\"CreativeWork\",\"name\":\"Tanimoto Similarity: Definition \\u0026 Formula | Inference Systems\",\"url\":\"https://inferensys.com/glossary/molecular-informatics-and-bio-artificial-intelligence/virtual-screening-acceleration/tanimoto-similarity\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux repository\",\"url\":\"https://github.com/loruorg/mossflux\"}],\"dateModified\":\"2026-12-23\",\"datePublished\":\"2026-12-23\",\"description\":\"Does a Tanimoto 1.0 mean the same compound? No, only equal bit vectors. Learn how collisions and preprocessing mislead, and confirm identity with InChI.\",\"headline\":\"Does a tanimoto 1.0 mean the same compound?\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/tanimoto-same-compound#webpage\"},\"keywords\":[\"tanimoto 1.0 same compound\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/tanimoto-same-compound#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q18216\"},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q186011\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":1115},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"data structure for database query optimization at the expense of write and storage to maintain the index structure\",\"name\":\"Database index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Database_index\",\"https://www.wikidata.org/wiki/Q580427\",\"https://www.google.com/search?kgmid=/m/05q990\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\",\"https://www.google.com/search?kgmid=/m/047gplc\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - tanimoto similarity
  - molecular fingerprints
  - cheminformatics
  - inchi
  - duplicate detection
title: Does a tanimoto 1.0 mean the same compound?
---

**A Tanimoto of 1.0 doesn't make two records the same compound. The score [runs from 0 to 1](https://inferensys.com/glossary/biomarker-identification-systems/drug-target-interaction-prediction/tanimoto-similarity), and 1.0 means c = a = b with a non-empty union, so the two bit vectors are equal. Treat "Tanimoto 1.0 same compound" as a hypothesis, and confirm identity by comparing canonicalised structures or standard InChI.**

A duplicate check or a similarity search can return several rows with a score of 1.0. A pipeline that merges those rows as one compound can silently collapse distinct molecules.

Once you know the formula and its failure cases, you can explain any 1.0, spot where it misleads, and add an identity check to your pipeline that doesn't depend on fingerprints.

> **Key Takeaways**
> - T = 1 needs c = a = b, so the score never says which structural features the bits stand for.
> - Hashed fingerprints can write several features to one bit, and folding a vector to fewer bits merges more.
> - [A score or cutoff belongs](https://dev.to/_0a63a9baa4fb1573c27f8/molecular-fingerprints-and-tanimoto-similarity-worked-examples-317d) to one fingerprint, width, implementation and preprocessing.
> - Two empty fingerprints give 0/0, so drop them before you merge rows on 1.0.

## Does a Tanimoto of 1.0 mean the same compound?

A Tanimoto of 1.0 means the two fingerprints have exactly the same set bits, and nothing more about the molecules behind them. The shared count c equals each bit count a and b, and the union is not empty.

The [worked examples for SeqChem's public similarity API](https://dev.to/_0a63a9baa4fb1573c27f8/molecular-fingerprints-and-tanimoto-similarity-worked-examples-317d) say it plainly: "A high score is not a proof that two records are the same compound."

Let a be the bits set in fingerprint A, b the bits set in B, and c the bits set in both. Then T = c / (a + b - c). Inference Systems' glossary notes that on binary vectors this is [the Jaccard index](https://inferensys.com/glossary/molecular-informatics-and-bio-artificial-intelligence/virtual-screening-acceleration/tanimoto-similarity), the ratio of intersection to union. The two names are compared in [Jaccard vs Tanimoto coefficient](https://mossflux.com/blog/jaccard-tanimoto-coefficient).

c can't exceed the smaller of a and b, so the union a + b - c is at least max(a, b). T equals 1 only when c = a = b, and that value must be above zero.

Aspirin `CC(=O)Oc1ccccc1C(=O)O` can also be written `O=C(C)Oc1ccccc1C(=O)O`. One toolkit with one set of settings gives both strings the same bits.

Two worked cases show the arithmetic:

| Bits in A (a) | Bits in B (b) | Shared (c) | Union (a + b - c) | T |
|---|---|---|---|---|
| 20 | 20 | 20 | 20 | 20/20 = 1.0 |
| 20 | 20 | 18 | 22 | 18/22, about 0.818 |

If both fingerprints are empty, a = b = c = 0 and the formula reads 0/0. Each toolkit picks its own return value for that case, so check its documentation.

## Why can two different molecules share identical bits?

Two different molecules share identical bits when the fingerprint can't tell them apart. There are three ways that happens:

- Bit collisions: two features land on the same bit position.
- Coarse features: the fingerprint records too little to separate the molecules.
- Preprocessing: the pipeline makes the two inputs equal before any bit is set.

A hashed fingerprint writes an open-ended set of structural features into a fixed number of bit positions. Once the features outnumber the positions, two features must land on one bit. A set bit then means "some feature mapped here", not which one.

A fingerprint can also be too blunt. Suppose a fingerprint records only which elements occur. Ethanol `CCO` and propan-1-ol `CCCO` both contain only carbon and oxygen, so they get the same bits and T = 1.0 for two different compounds.

Salts, tautomers and stereo change the structure before any bit is set. Aspirin and its sodium salt `CC(=O)Oc1ccccc1C(=O)[O-].[Na+]` are different records. If your pipeline strips the counter-ion first, both yield one fingerprint and T = 1.0. If it doesn't, the fingerprints differ.

Stereo and tautomers follow the same logic: the result depends on whether the preprocessing and the fingerprint encode them.

A score means something only when four things are named: fingerprint type, width, implementation and preprocessing. A 0.8 from one setup says nothing about a 0.8 from another, and the same holds for any threshold you set; see [how to pick a Tanimoto cutoff for similar compounds](https://mossflux.com/blog/tanimoto-cutoff-similar-compounds).

## How do you read a Tanimoto 1.0 hit list and confirm identity?

A Tanimoto 1.0 hit list is a set of candidates with equal bits, and you confirm identity with a structure comparison that doesn't use the fingerprint.

A threshold search at t = 1.0 returns every row whose bits equal the query's, duplicates and distinct compounds alike. The documented result equals a brute-force scan, with no false negatives and no false positives.

A kNN search can show several rows at 1.0.

The engine stops at bits. mossflux does not handle stereochemistry, salts or tautomers, so canonicalise them before ingestion.

The CLI `search` and `tanimoto` subcommands read chemfp FPS files.

To confirm identity without the fingerprint:

- Standardise and canonicalise first, then compare the canonical structures.
- Or compare InChI, and record which kind you used: standard or non-standard.

To see a candidate list for yourself, [try the demo](https://mossflux.com/#demo) with a SMILES query and a threshold of 1.0.

## Frequently asked questions

### Is a Dice score of 1.0 the same as a Tanimoto of 1.0?

At 1.0 they agree: both reach 1.0 only when the two bit vectors are equal. They are still different coefficients. Dice is 2c / (a + b), which equals 2T / (1 + T), so a 0.9 doesn't translate between them.

### Does a Tanimoto of 0.99 mean a near-identical molecule?

Not by itself. As the dev.to worked-examples post puts it, there is [no Tanimoto cutoff that has that meaning across fingerprints](https://dev.to/_0a63a9baa4fb1573c27f8/molecular-fingerprints-and-tanimoto-similarity-worked-examples-317d), so 0.99 only means something for one fingerprint, width and implementation. It doesn't guarantee structural similarity.

### Will a stereoisomer or a salt form score 1.0 against its parent?

It can, when the fingerprint doesn't encode the difference, and it can't when it does. Preprocessing decides the rest, so canonicalise salts, tautomers and stereo before ingestion.

## How do you confirm a Tanimoto 1.0 same compound match?

1. Canonicalise and standardise your library before ingestion.
2. Run an exact search at t = 1.0.
3. Confirm each Tanimoto 1.0 candidate as the same compound on canonical structures or InChI under a stated standard.

To try a search first, use the [public demo](https://mossflux.com/#demo). Then install mossflux from source from [the mossflux repository on GitHub](https://github.com/loruorg/mossflux) and run it on your library.

## Sources

[Molecular Fingerprints and Tanimoto Similarity — Worked…](https://dev.to/_0a63a9baa4fb1573c27f8/molecular-fingerprints-and-tanimoto-similarity-worked-examples-317d) · [Tanimoto Similarity: Definition & Formula for…](https://inferensys.com/glossary/biomarker-identification-systems/drug-target-interaction-prediction/tanimoto-similarity) · [Tanimoto Similarity: Definition & Formula | Inference…](https://inferensys.com/glossary/molecular-informatics-and-bio-artificial-intelligence/virtual-screening-acceleration/tanimoto-similarity) · [mossflux repository](https://github.com/loruorg/mossflux)

Facts checked on 20 December 2026 against 4 sources.
