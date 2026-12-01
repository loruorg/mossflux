---
description: "Morgan fingerprint 256 bits vs 2048 bits: 256 is the same hash folded 8x smaller, so more collisions and different hits. Compare both widths on your library."
faq:
  - answer: Folding to 256 bits can change which molecules a threshold search returns. It maps hashed substructure identifiers onto 256 positions, so more distinct substructures share a bit than at 2,048 positions. Tanimoto values shift, and the same threshold returns different hits. A 256-bit row takes 32 bytes, while a 2,048-bit row takes 256.
    question: Does folding to 256 bits change which molecules a threshold search returns?
  - answer: "Tanimoto scores should be compared only within one fingerprint width. Folding changes the bits before Tanimoto is computed, so one pair can score differently at 256 and 2,048 bits. Landrum's collision analysis folded Morgan fingerprints to sizes from 64 to 16K."
    question: Can I compare Tanimoto scores across fingerprint widths?
  - answer: A 1024-bit fingerprint is a middle option, at 128 bytes per row, between the 32 and 256 bytes of the other two widths. The same RDKit analysis includes 1K among its sizes. Check collisions at your radius, then compare hit sets from your own library at each width.
    question: Is 1024 bits a middle option?
  - answer: "The mossflux server does not use RDKit's bits. It computes its own 2048-bit ECFP4-style fingerprints from a SMILES. Those fingerprints don't match RDKit's bit for bit, so results derived with RDKit aren't directly comparable to results from the mossflux server."
    question: "Does the mossflux server use RDKit's bits?"
image: /blog/morgan-fingerprint-bits/featured-988aa73b54ec.webp
image_alt: Illustration for Compare morgan fingerprint 256 vs 2048 bits
publishDate: "2026-12-01"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/morgan-fingerprint-bits#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q126094665\",\"@type\":\"Thing\",\"description\":\"type of molecular fingerprint\",\"name\":\"extended-connectivity fingerprint\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q126094665\"]}],\"datePublished\":\"2026-12-01\",\"description\":\"Morgan fingerprint 256 bits vs 2048 bits: 256 is the same hash folded 8x smaller, so more collisions and different hits. Compare both widths on your library.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Folding to 256 bits can change which molecules a threshold search returns. It maps hashed substructure identifiers onto 256 positions, so more distinct substructures share a bit than at 2,048 positions. Tanimoto values shift, and the same threshold returns different hits. A 256-bit row takes 32 bytes, while a 2,048-bit row takes 256.\"},\"name\":\"Does folding to 256 bits change which molecules a threshold search returns?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Tanimoto scores should be compared only within one fingerprint width. Folding changes the bits before Tanimoto is computed, so one pair can score differently at 256 and 2,048 bits. Landrum's collision analysis folded Morgan fingerprints to sizes from 64 to 16K.\"},\"name\":\"Can I compare Tanimoto scores across fingerprint widths?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A 1024-bit fingerprint is a middle option, at 128 bytes per row, between the 32 and 256 bytes of the other two widths. The same RDKit analysis includes 1K among its sizes. Check collisions at your radius, then compare hit sets from your own library at each width.\"},\"name\":\"Is 1024 bits a middle option?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The mossflux server does not use RDKit's bits. It computes its own 2048-bit ECFP4-style fingerprints from a SMILES. Those fingerprints don't match RDKit's bit for bit, so results derived with RDKit aren't directly comparable to results from the mossflux server.\"},\"name\":\"Does the mossflux server use RDKit's bits?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q2539\",\"@type\":\"Thing\",\"description\":\"scientific study of algorithms and statistical models that computer systems use to perform tasks without explicit instructions\",\"name\":\"Machine learning\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Machine_learning\",\"https://www.wikidata.org/wiki/Q2539\",\"https://www.google.com/search?kgmid=/m/01hyh_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1026367\",\"@type\":\"Thing\",\"description\":\"machine learning library for the Python programming language\",\"name\":\"Scikit-learn\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Scikit-learn\",\"https://www.wikidata.org/wiki/Q1026367\",\"https://www.google.com/search?kgmid=/m/0h97pvq\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1992074\",\"@type\":\"Thing\",\"description\":\"array data structure that compactly stores bits\",\"name\":\"Bit array\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Bit_array\",\"https://www.wikidata.org/wiki/Q1992074\",\"https://www.google.com/search?kgmid=/m/04fwd6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1324301\",\"@type\":\"Thing\",\"description\":\"annual program that offers open-source software projects to post-secondary student developers\",\"name\":\"Google Summer of Code\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google_Summer_of_Code\",\"https://www.wikidata.org/wiki/Q1324301\",\"https://www.google.com/search?kgmid=/m/08dbnt\"]}],\"name\":\"Compare morgan fingerprint 256 vs 2048 bits\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/C9jhtvpGPGiXl1x90OnBFTp3y7Ydwzpc.webp\"},\"url\":\"https://mossflux.com/blog/morgan-fingerprint-bits\"},{\"@id\":\"https://mossflux.com/blog/morgan-fingerprint-bits#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"},{\"@id\":\"https://www.wikidata.org/wiki/Q126094665\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mossflux docs\",\"url\":\"https://mossflux.com/docs/\"},{\"@type\":\"CreativeWork\",\"name\":\"ECFPFingerprint — scikit-fingerprints documentation\",\"url\":\"https://scikit-fingerprints.readthedocs.io/latest/modules/generated/skfp.fingerprints.ECFPFingerprint.html\"},{\"@type\":\"CreativeWork\",\"name\":\"FingerprintGenerator tutorial - RDKit blog - GitHub Pages\",\"url\":\"https://greglandrum.github.io/rdkit-blog/posts/2023-01-18-fingerprint-generator-tutorial.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Morgan ECFP fingerprints — Machine Learning Knowledge Base\",\"url\":\"https://janiceto.github.io/ml-knowledge-base/02-data-preparation/feature-engineering/morgan.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Colliding bits III, expanded - RDKit blog\",\"url\":\"https://greglandrum.github.io/rdkit-blog/posts/2023-01-23-colliding-bits-iii-expanded.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Correctness · mossflux docs\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"Benchmarks · mossflux docs\",\"url\":\"https://mossflux.com/docs/benchmarks\"},{\"@type\":\"CreativeWork\",\"name\":\"Design · mossflux docs\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"Deploy · mossflux docs\",\"url\":\"https://mossflux.com/docs/deploy\"},{\"@type\":\"CreativeWork\",\"name\":\"MossFlux CLI reference\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"API · mossflux docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mossflux repository\",\"url\":\"https://github.com/loruorg/mossflux\"}],\"dateModified\":\"2026-12-01\",\"datePublished\":\"2026-12-01\",\"description\":\"Morgan fingerprint 256 bits vs 2048 bits: 256 is the same hash folded 8x smaller, so more collisions and different hits. Compare both widths on your library.\",\"headline\":\"Compare morgan fingerprint 256 vs 2048 bits\",\"image\":\"https://api.birchseek.com/m/C9jhtvpGPGiXl1x90OnBFTp3y7Ydwzpc.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/morgan-fingerprint-bits#webpage\"},\"keywords\":[\"morgan fingerprint 256 bits vs 2048 bits\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/morgan-fingerprint-bits#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q2539\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1026367\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1992074\"},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1324301\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":2285},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"numerical programming package for the Python programming language\",\"name\":\"NumPy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NumPy\",\"https://www.wikidata.org/wiki/Q197520\",\"https://www.google.com/search?kgmid=/m/021plb\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]},{\"@type\":\"Thing\",\"name\":\"chemfp - fast and portable fingerprint formats and tools\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q59265935\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"data structure for database query optimization at the expense of write and storage to maintain the index structure\",\"name\":\"Database index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Database_index\",\"https://www.wikidata.org/wiki/Q580427\",\"https://www.google.com/search?kgmid=/m/05q990\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\",\"https://www.google.com/search?kgmid=/m/047gplc\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - morgan fingerprint
  - ecfp
  - tanimoto similarity
  - bit collisions
  - rdkit
  - cheminformatics
title: Compare morgan fingerprint 256 vs 2048 bits
---

**In a morgan fingerprint 256 bits vs 2048 bits comparison, 256 bits is the [same hashed fingerprint](https://scikit-fingerprints.readthedocs.io/latest/modules/generated/skfp.fingerprints.ECFPFingerprint.html) folded onto eight times fewer positions, at 32 bytes per row instead of 256, so more circular substructures share a bit and the molecules that count as similar change. Search on either vector stays exact: every answer [matches a brute-force scan](https://mossflux.com/docs/) of the bits it's given.**

You're setting `fpSize` for a Morgan fingerprint on a ChEMBL-scale or in-house library, and the examples you find use 2048, 1024 or 256 without saying why. The width changes storage, scan time and which molecules count as similar at a given threshold.

After this, you can choose a width from library size, radius, similarity threshold and memory budget. You can then check that choice against a [brute-force scan](https://mossflux.com/docs/correctness) of the same fingerprints on your own data.

> **Key Takeaways**
> - A fixed threshold such as 0.85 can admit different hits at 256 and 2048 bits, so tune it at the width you ship.
> - Compare Tanimoto scores only within one width; a pair can score differently at 256 and 2,048 bits.
> - A width choice holds only for the library, radius and threshold you tested it on.
> - Run RDKit-derived FPS files through the CLI, because the mossflux server computes its own fingerprints.

## Morgan fingerprint 256 bits vs 2048 bits: what changes?

Moving a Morgan fingerprint from 2048 to 256 bits changes the positions per vector, the bytes per row and how often different substructures collide on one bit.

![Illustration for Morgan fingerprint 256 bits vs 2048 bits: what changes?](/blog/morgan-fingerprint-bits/image-1-8d89adb25fa3.webp)

| Criterion | 256 bits | 2048 bits |
| --- | --- | --- |
| Positions per vector | 256 | 2,048 |
| Bytes per row | 32 | 256 |
| Collision pressure | Higher | Lower |
| Wins when | Memory and scan cost decide | Fidelity to the unfolded bits decides |

A Morgan fingerprint is hashed: [scikit-fingerprints documents ECFP](https://scikit-fingerprints.readthedocs.io/latest/modules/generated/skfp.fingerprints.ECFPFingerprint.html) as a fingerprint where fragments are computed from circular substructures around each atom. Folding those hashes onto fewer positions gives a 256-bit vector more collisions.

Storage depends on width alone. If a library holds a million rows, the fingerprints take 32 MB at 256 bits and 256 MB at 2048 bits, before any index is built.

[The RDKit blog's FingerprintGenerator tutorial](https://greglandrum.github.io/rdkit-blog/posts/2023-01-18-fingerprint-generator-tutorial.html) describes the `rdFingerprintGenerator` API as a newer, consistent interface, added in 2018 by Boran Adas as a Google Summer of Code project. The older function names are inconsistent.

With the generator API, the same radius 2 fingerprint of aspirin `CC(=O)Oc1ccccc1C(=O)O` can be built at both widths:

```python
from rdkit import Chem
from rdkit.Chem import rdFingerprintGenerator

mol = Chem.MolFromSmiles("CC(=O)Oc1ccccc1C(=O)O")

gen256 = rdFingerprintGenerator.GetMorganGenerator(radius=2, fpSize=256)
gen2048 = rdFingerprintGenerator.GetMorganGenerator(radius=2, fpSize=2048)

fp256 = gen256.GetFingerprint(mol)
fp2048 = gen2048.GetFingerprint(mol)
```

Only `fpSize` differs between the two generators. Radius, atom invariants and the hashed identifiers stay the same, so any difference in the bits comes from folding.

256 bits suits libraries where row storage and scan cost are the limit, and where you've checked your hits at that width. 2,048 bits suits searches where fewer shared positions matter more than an 8x larger row.

## How does folding cause bit collisions?

Folding causes bit collisions by reducing each hashed substructure identifier to a position within the vector length, so two different circular substructures that land on the same position set the same bit. A 256-bit vector has fewer positions than a 2,048-bit vector, so collisions happen more often.

The identifiers come from the extended-connectivity algorithm. For each atom, it collects the circular neighbourhood out to a chosen **radius**: the atom itself, its immediate neighbours, then the neighbours of those neighbours.

[The Machine Learning Knowledge Base page on Morgan fingerprints](https://janiceto.github.io/ml-knowledge-base/02-data-preparation/feature-engineering/morgan.html) says "Radius 2 (ECFP4) and radius 3 (ECFP6) are commonly used." A larger radius extracts larger fragments.

The [`ECFPFingerprint` class in scikit-fingerprints](https://scikit-fingerprints.readthedocs.io/latest/modules/generated/skfp.fingerprints.ECFPFingerprint.html) defaults to `fp_size=2048` and `radius=2`.

The folding step takes the remainder after dividing an identifier by the vector length. With the identifiers 1,000,003 and 1,000,259 as an example:

| Identifier | Position at 256 bits | Position at 2,048 bits |
| --- | --- | --- |
| 1,000,003 | 67 | 579 |
| 1,000,259 | 67 | 835 |

At 2,048 bits the two substructures get separate bits. At 256 bits both set bit 67, so the vector can't tell them apart any longer.

Radius feeds into collisions directly. Each extra radius step adds a larger environment around every atom. More identifiers then compete for the same 256 positions, and a radius 3 vector sets more bits than a radius 2 vector for the same molecule.

[Greg Landrum's "Colliding bits III, expanded"](https://greglandrum.github.io/rdkit-blog/posts/2023-01-23-colliding-bits-iii-expanded.html) on the RDKit blog measures this on a dataset of 4 million compounds, with Morgan fingerprints of various radii folded to sizes from 64 up to 16K bits, including 256 and 2K.

## Morgan fingerprint 256 bits vs 2048 bits: how far do scores drift?

Folding a Morgan fingerprint from 2048 to 256 bits changes the Tanimoto score of a pair, so a threshold search and a kNN query can each return different molecules at each width. For his RDKit blog post, Greg Landrum writes: "Here I repeat the earlier collision analysis using a dataset of 4 million compounds".

The post also varies the radius, covering "Morgan fingeprints of various radii". Collision counts and score deviations therefore depend on the radius you pick. Read the 256-bit and 2048-bit rows for your own radius in [Landrum's collision post](https://greglandrum.github.io/rdkit-blog/posts/2023-01-23-colliding-bits-iii-expanded.html).

### What a threshold sees

A threshold search keeps every molecule with a score at or above the cut-off, so a shifted score can move a pair across it. At a 0.85 threshold, a pair that scores 0.84 at one width and 0.86 at the other is a hit at only one of them.

### What a kNN query sees

A kNN query returns the k highest scores, and neighbours whose scores sit close together can swap places once the scores shift.

If your 10th and 11th neighbours differ by 0.01 at one width, a shift of that size at the other width can reverse them. The molecule at the k-th position is the one most likely to change.

### How to check your own case

Run the same query at both widths and compare the returned sets.

1. Pick 100 to 1,000 query molecules from your library.
2. Run the threshold you plan to ship at each width, for example 0.85.
3. List the molecules found at one width and missing at the other.
4. Repeat the kNN query and compare the order of the neighbours around position k.

Check each width at your radius, because Landrum's measurements vary with it. A threshold tuned at 2048 bits doesn't carry over to 256 bits unchanged.

## Does folding make a Tanimoto search inexact?

Folding doesn't make a Tanimoto search inexact: the search is exact on whichever bit vector it receives, and folding changes the bits in that vector before the search starts. At each width it returns the rows a [brute-force scan returns](https://mossflux.com/docs/correctness).

That leaves two separate questions. The search question is whether every row scoring at or above the threshold came back for the vectors given, and the answer is yes at 256 and at 2048 bits. The fingerprint question is which molecules those vectors call similar, and the width you pick decides that.

Pruning follows the same rule. The [mossflux design page](https://mossflux.com/docs/design) describes BitBound pruning over a popcount-sorted arena, with a rational bound rounded down.

A Tanimoto score can't exceed the smaller popcount divided by the larger, so rows whose popcount is too far from the query's can be skipped.

Collisions merge set bits and lower popcounts, and the bound uses the popcounts the vectors actually have.

The [deploy and sizing notes](https://mossflux.com/docs/deploy) give ChEMBL 37 (2,896,304 molecules) an index of 5.1 GB and about 2.5 KB of RAM per molecule.

For speed, the [benchmarks page](https://mossflux.com/docs/benchmarks) reports mossflux 2.64x to 2.77x faster than FPSim2 at 256 bits. The conditions are an AMD EPYC 9645 VM, 256-bit Morgan r=2, ChEMBL 37 (2.9M molecules), 1 mossflux thread against 1 FPSim2 worker, search only, median of 11.

The timings predate the 2026-10-03 hardening pass and weren't re-measured on the new code, though the exactness gates pass on it.

mossflux makes no approximate-search claim, no claim of an aggregate win over Arthor and no claim about the quality of 256-bit fingerprints.

## How do you compare hit sets at both widths with mossflux?

You compare hit sets at both widths by running one threshold search on the 2048-bit FPS file, running it again on a copy folded to 256 bits, and taking the set difference of the two hit lists. Both searches run through the `mossflux` CLI.

1. Install from source. `target-cpu=native` turns on hardware popcount, so the binary runs only on CPUs like the build machine.

```sh
RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli
```

2. Search the 2048-bit file at t = 0.85. Take the option that loads an FPS file from the `mossflux search` entry in the [mossflux CLI reference](https://mossflux.com/docs/cli) and use its name exactly. Write the hits to a file as TSV and keep the molecule ids.

3. Repeat at 256 bits. Add the folding option from the same entry, keep t = 0.85, and save the ids again. The source file isn't changed.

4. Diff the two lists. Sort both id files, then run `comm -23 ids2048.txt ids256.txt` for hits that exist only at 2048 bits and `comm -13 ids2048.txt ids256.txt` for hits that exist only at 256 bits.

5. Check each width against a brute-force scan. Compute Tanimoto for every row at that width with your own script and compare the hit counts, which should match at both widths. `--limit` caps only the printed hits, so compare counts, never the number of printed lines.

Each id in the diff is a molecule whose hit status depends on the width, and that's the list you'll review.

The server computes its own fingerprints from SMILES, so run RDKit-derived FPS files through the CLI. The [mossflux API reference](https://mossflux.com/docs/api) describes the server. To try the procedure on your own FPS file, [install the mossflux CLI](https://mossflux.com/#get).

## Which width should you pick for your library?

Pick the narrowest width whose hit set you've compared with a wider reference at your own threshold, radius and library.

| Input | 256 bits | 2048 bits |
| --- | --- | --- |
| Memory budget | 32 bytes per row | 256 bytes per row |
| Library size | Scan cost decides | Index fits in RAM |
| Radius | 2 (ECFP4), verified | 3 (ECFP6), verify first |
| Molecule size | Small, verified | Large or untested |
| Threshold | Hit set matches reference | Hit set differs at 256 |

Width fixes storage and scan cost before any search runs. If a library has 100 million rows, fingerprints alone take 3.2 GB at 256 bits and 25.6 GB at 2048.

Radius changes what gets hashed, so test at the radius you ship. Include your largest molecules in the test set.

Then run the cut-off you'll deploy, such as 0.85, at both widths and diff each hit list against the brute-force scan, as in the CLI steps. Repeat for any looser cut-off you offer, because each cut-off has its own hit set. The result certifies a width only for the library, radius and threshold you tested.

For the server, `mossflux serve` uses 2048-bit fingerprints and plans about 2.5 KB of RAM per molecule. The [mossflux deploy guide](https://mossflux.com/docs/deploy) covers sizing.

- 256 bits fits large libraries under a tight memory budget, where the folded hit set matched the reference at your threshold and radius.
- 2,048 bits fits libraries that fit in RAM, larger molecules, radius 3, or any case where the 256-bit hit set differed from the reference.

## Frequently asked questions

### Does folding to 256 bits change which molecules a threshold search returns?

Folding to 256 bits can change the hits. It maps hashed substructure identifiers onto 256 positions, so more distinct substructures share a bit than at 2,048 positions, Tanimoto values shift, and the same threshold returns different hits.

### Can I compare Tanimoto scores across fingerprint widths?

Compare scores only within one width. Folding changes the bits before Tanimoto is computed, so one pair can score differently at 256 and 2,048 bits. Landrum's [collision analysis](https://greglandrum.github.io/rdkit-blog/posts/2023-01-23-colliding-bits-iii-expanded.html) folded Morgan fingerprints to sizes from 64 to 16K.

### Is 1024 bits a middle option?

It sits between them at 128 bytes per row, and the same RDKit analysis includes 1K among its sizes. Check collisions at your radius, then compare hit sets from your own library at each width.

### Does the mossflux server use RDKit's bits?

No. The [server](https://mossflux.com/docs/api) computes its own 2048-bit ECFP4-style fingerprints from a SMILES. They don't match RDKit bit for bit, so RDKit-derived results aren't directly comparable to server results.

## Test both widths on your library with mossflux

For your own morgan fingerprint 256 bits vs 2048 bits test, start from your 2048-bit FPS file and fold a copy to 256 bits. Run the threshold you plan to ship at both widths, then read the difference between the two hit lists against the brute-force scan.

mossflux returns the scan's rows at either width, so any gap between the lists comes from the fingerprint bits. The [mossflux docs](https://mossflux.com/docs/) list the CLI commands for each step.

[mossflux is free and open source](https://github.com/loruorg/mossflux) (MIT OR Apache-2.0) and [installs from source with cargo](https://mossflux.com/docs/cli):

```sh
RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli
```

[Install mossflux and run both widths on your library](https://mossflux.com/#get).

## Sources

[ECFPFingerprint — scikit-fingerprints documentation](https://scikit-fingerprints.readthedocs.io/latest/modules/generated/skfp.fingerprints.ECFPFingerprint.html) · [mossflux docs](https://mossflux.com/docs/) · [FingerprintGenerator tutorial - RDKit blog - GitHub Pages](https://greglandrum.github.io/rdkit-blog/posts/2023-01-18-fingerprint-generator-tutorial.html) · [Morgan ECFP fingerprints — Machine Learning Knowledge Base](https://janiceto.github.io/ml-knowledge-base/02-data-preparation/feature-engineering/morgan.html) · [Colliding bits III, expanded - RDKit blog](https://greglandrum.github.io/rdkit-blog/posts/2023-01-23-colliding-bits-iii-expanded.html) · [Correctness · mossflux docs](https://mossflux.com/docs/correctness) · [Deploy · mossflux docs](https://mossflux.com/docs/deploy) · [Benchmarks · mossflux docs](https://mossflux.com/docs/benchmarks). Every other source is linked where the article cites it.
