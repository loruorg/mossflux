---
description: "Morgan fingerprint radius 2 explained: each atom is hashed with its neighbours out to two bonds, matching ECFP4. Learn the RDKit call and how to set a cutoff."
faq:
  - answer: "Neither radius is better in general. Radius 3 matches the ECFP6 name and covers larger atom environments than radius 2, so Tanimoto scores shift and a cutoff chosen at radius 2 doesn't carry over. Compare both on your own library, at one width and toolkit."
    question: Is Morgan radius 3 better than radius 2?
  - answer: Turning includeChirality on can change the radius 2 bits, so test the effect before relying on it. Fingerprint the same molecules with includeChirality on and off, then use one setting for the query and the whole library. Keeping a single setting means every comparison uses the same kind of bits.
    question: Does includeChirality change the radius 2 bits?
  - answer: Counts make sense for radius 2 only if your search tool scores count vectors. RDKit can produce bit vectors or count vectors, so the choice follows what your tool accepts. After switching type, check any cutoff again before trusting your results.
    question: Should I use counts instead of bits for radius 2?
image: /blog/morgan-fingerprint-radius/featured-0e8cc2b785fc.webp
image_alt: Illustration for What morgan fingerprint radius 2 means, explained
publishDate: "2026-12-19"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/morgan-fingerprint-radius#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q126094665\",\"@type\":\"Thing\",\"description\":\"type of molecular fingerprint\",\"name\":\"extended-connectivity fingerprint\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q126094665\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]}],\"datePublished\":\"2026-12-19\",\"description\":\"Morgan fingerprint radius 2 explained: each atom is hashed with its neighbours out to two bonds, matching ECFP4. Learn the RDKit call and how to set a cutoff.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Neither radius is better in general. Radius 3 matches the ECFP6 name and covers larger atom environments than radius 2, so Tanimoto scores shift and a cutoff chosen at radius 2 doesn't carry over. Compare both on your own library, at one width and toolkit.\"},\"name\":\"Is Morgan radius 3 better than radius 2?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Turning includeChirality on can change the radius 2 bits, so test the effect before relying on it. Fingerprint the same molecules with includeChirality on and off, then use one setting for the query and the whole library. Keeping a single setting means every comparison uses the same kind of bits.\"},\"name\":\"Does includeChirality change the radius 2 bits?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Counts make sense for radius 2 only if your search tool scores count vectors. RDKit can produce bit vectors or count vectors, so the choice follows what your tool accepts. After switching type, check any cutoff again before trusting your results.\"},\"name\":\"Should I use counts instead of bits for radius 2?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1992074\",\"@type\":\"Thing\",\"description\":\"array data structure that compactly stores bits\",\"name\":\"Bit array\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Bit_array\",\"https://www.wikidata.org/wiki/Q1992074\",\"https://www.google.com/search?kgmid=/m/04fwd6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2539\",\"@type\":\"Thing\",\"description\":\"scientific study of algorithms and statistical models that computer systems use to perform tasks without explicit instructions\",\"name\":\"Machine learning\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Machine_learning\",\"https://www.wikidata.org/wiki/Q2539\",\"https://www.google.com/search?kgmid=/m/01hyh_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q865360\",\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\",\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]}],\"name\":\"What morgan fingerprint radius 2 means, explained\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/mv8YxyRLG83gx1Fe0WVm0yF-oHekGfJN.webp\"},\"url\":\"https://mossflux.com/blog/morgan-fingerprint-radius\"},{\"@id\":\"https://mossflux.com/blog/morgan-fingerprint-radius#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q126094665\"},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Understanding Morgan Fingerprints - Sinem's Blog\",\"url\":\"https://sinembudak.com/posts/understanding-morgan-fingerprints/\"},{\"@type\":\"CreativeWork\",\"name\":\"Morgan ECFP fingerprints — Machine Learning Knowledge Base\",\"url\":\"https://janiceto.github.io/ml-knowledge-base/02-data-preparation/feature-engineering/morgan.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Morgan Fingerprint Radius 2 vs 3 (ECFP4 vs ECFP6): A Worked Example\",\"url\":\"https://www.chemstitch.ai/blog/morgan-fingerprint-radius-2-vs-3\"},{\"@type\":\"CreativeWork\",\"name\":\"Compare morgan fingerprint 256 vs 2048 bits\",\"url\":\"https://mossflux.com/blog/morgan-fingerprint-bits\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com\"},{\"@type\":\"CreativeWork\",\"name\":\"Pick a Tanimoto cutoff for similar compounds\",\"url\":\"https://mossflux.com/blog/tanimoto-cutoff-similar-compounds\"},{\"@type\":\"CreativeWork\",\"name\":\"Understand Morgan fingerprint bit radius - GitHub\",\"url\":\"https://github.com/rdkit/rdkit/discussions/5826\"},{\"@type\":\"CreativeWork\",\"name\":\"Practical programming in Chemistry - rdkit_fingerprints\",\"url\":\"https://schwallergroup.github.io/practical-programming-in-chemistry/tutorials/lecture_05/03_rdkit_fingerprints.html\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux design\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux API\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux CLI\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux benchmarks\",\"url\":\"https://mossflux.com/docs/benchmarks\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux: install\",\"url\":\"https://mossflux.com/#get\"}],\"dateModified\":\"2026-12-19\",\"datePublished\":\"2026-12-19\",\"description\":\"Morgan fingerprint radius 2 explained: each atom is hashed with its neighbours out to two bonds, matching ECFP4. Learn the RDKit call and how to set a cutoff.\",\"headline\":\"What morgan fingerprint radius 2 means, explained\",\"image\":\"https://api.birchseek.com/m/mv8YxyRLG83gx1Fe0WVm0yF-oHekGfJN.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/morgan-fingerprint-radius#webpage\"},\"keywords\":[\"morgan fingerprint radius 2 explained\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/morgan-fingerprint-radius#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1992074\"},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2539\"},{\"@id\":\"https://www.wikidata.org/wiki/Q865360\"},{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":1204},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"data structure for database query optimization at the expense of write and storage to maintain the index structure\",\"name\":\"Database index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Database_index\",\"https://www.wikidata.org/wiki/Q580427\",\"https://www.google.com/search?kgmid=/m/05q990\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\",\"https://www.google.com/search?kgmid=/m/047gplc\"]},{\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - morgan fingerprint
  - ecfp4
  - rdkit
  - tanimoto similarity
  - cheminformatics
  - similarity search
title: What morgan fingerprint radius 2 means, explained
---

**Morgan fingerprint radius 2 encodes every atom's environment [out to two bonds](https://janiceto.github.io/ml-knowledge-base/02-data-preparation/feature-engineering/morgan.html), with radius 0, 1 and 2 all included, as bits in a [binary vector](https://sinembudak.com/posts/understanding-morgan-fingerprints/). It matches ECFP4 because the number in an ECFP name is a diameter, twice the Morgan radius. Bit meaning varies by toolkit, so check a radius 2 threshold against its width and toolkit before reusing it.**

Papers, toolkits and colleagues use "radius 2", "ECFP4" and "2048 bits" as if they were interchangeable. Then two toolkits set to those values return different hit lists for the same query.

With Morgan fingerprint radius 2 explained at the bit level, you can compute it with the current RDKit call, read a Tanimoto score at that radius, and tell which part of a search result comes from the fingerprint and which from the search engine.

> **Key Takeaways**
> - Folding 2,048 bits to 256 causes [collisions](https://mossflux.com/blog/morgan-fingerprint-bits), so one radius gives different scores per width.
> - An [exact search](https://mossflux.com) returns brute-force rows, so hit errors come from the fingerprint.
> - A cutoff from another toolkit's radius 2 bits doesn't transfer; [set one per fingerprint](https://mossflux.com/blog/tanimoto-cutoff-similar-compounds) from random-pair scores.

## Morgan fingerprint radius 2 explained: what does it mean?

Morgan radius 2 means each atom is described by everything within two bonds of it, and the smaller environments are kept as well. [The Morgan entry in the ML Knowledge Base](https://janiceto.github.io/ml-knowledge-base/02-data-preparation/feature-engineering/morgan.html) gives the steps: radius 2 starts from the atom alone (radius 0), adds its direct neighbours (radius 1), then adds the neighbours of those neighbours (radius 2).

Each environment is hashed to an integer and set as a bit in a fixed-width vector.

In [Rogers and Hahn's naming](https://www.chemstitch.ai/blog/morgan-fingerprint-radius-2-vs-3), ECFP4 covers atom environments up to 4 bonds across, so the Morgan radius is half of it.

[RDKit discussion #5826](https://github.com/rdkit/rdkit/discussions/5826) shows the smaller environments in practice. The user set radius=2, visualised the bits and found that "some bits don't consider neighbors around 2", citing bits 33 and 356. Those bits aren't an error, because a radius 2 vector also holds the radius 0 and radius 1 environments.

A bit isn't a named substructure; it's a hashed environment identifier. Folding 2,048 bits down to 256 maps eight original positions onto each new one, so unrelated environments can share a bit. The [256 versus 2,048 bit comparison](https://mossflux.com/blog/morgan-fingerprint-bits) covers the effect on hits.

## Morgan fingerprint radius 2 explained in RDKit: how do you compute it?

You compute a radius 2 Morgan fingerprint in RDKit by building a generator with `GetMorganGenerator(radius=2, fpSize=2048)` and calling it on each molecule.

The [RDKit tutorial from the Schwaller group](https://schwallergroup.github.io/practical-programming-in-chemistry/tutorials/lecture_05/03_rdkit_fingerprints.html) notes that RDKit "provides a consistent interface for generating different types of fingerprints through the rdFingerprintGenerator module."

1. Create the generator once with `radius=2` and a width such as `fpSize=2048`, then reuse it for every molecule.
2. Choose bits or counts: `GetFingerprint` returns a bit vector, and `GetCountFingerprint` returns counts per hashed environment. Tanimoto on on-bits needs the bit vector from `GetFingerprint`.
3. Score the pair by passing both bit vectors to `DataStructs.TanimotoSimilarity`.

```python
from rdkit import Chem, DataStructs
from rdkit.Chem import rdFingerprintGenerator

gen = rdFingerprintGenerator.GetMorganGenerator(radius=2, fpSize=2048)
aspirin = Chem.MolFromSmiles("CC(=O)Oc1ccccc1C(=O)O")
salicylic = Chem.MolFromSmiles("Oc1ccccc1C(=O)O")

fp_a = gen.GetFingerprint(aspirin)
fp_b = gen.GetFingerprint(salicylic)
print(fp_a.GetNumOnBits(), fp_b.GetNumOnBits())
print(DataStructs.TanimotoSimilarity(fp_a, fp_b))
```

Older scripts call `AllChem.GetMorganFingerprintAsBitVect(mol, 2, nBits=2048)`. Don't copy that into new code; write it against the generator.

Tanimoto is c/(a+b-c), where a is the number of on-bits in the first fingerprint, b the number in the second, and c the number they share. Since a+b-c is the size of the union, this is the Jaccard index on two bit sets.

The snippet prints a, b and the Tanimoto for aspirin against salicylic acid. Count c yourself with `(fp_a & fp_b).GetNumOnBits()`. Those numbers hold only for radius 2, 2,048 bits, bit mode and RDKit's own hashing.

Record these settings next to any radius 2 cutoff:

- radius
- width (`fpSize`)
- bits or counts
- toolkit

Radius changes the score, so a cutoff needs its radius, width and toolkit.

 [Rogers and Hahn](https://www.chemstitch.ai/blog/morgan-fingerprint-radius-2-vs-3) define the number in an ECFP name as a diameter: "ECFP4 covers atom environments up to 4 bonds across, and ECFP6 covers environments up to 6 bonds across." The same page asks whether you can reuse a collaborator's ECFP6 cutoff on radius 2 fingerprints and answers: "Not without checking."

## How does mossflux search radius 2 fingerprints, and what does it not claim?

Threshold search returns every molecule with Tanimoto >= t, and kNN returns the k nearest.

BitBound pruning over a popcount-sorted arena skips rows whose bit counts make that score impossible. Its bound is rational and rounded down, so no true hit is dropped.

The [mossflux API docs](https://mossflux.com/docs/api) state that the server computes its own 2048-bit ECFP4-style fingerprints, and these bits do not match RDKit or other toolkits bit for bit. Choose a threshold on mossflux's bits (see [picking a Tanimoto cutoff](https://mossflux.com/blog/tanimoto-cutoff-similar-compounds) and [checking fingerprints across toolkits](https://mossflux.com/blog/rdkit-fingerprint-compatibility)).

A `POST /v1/similarity` body takes `smiles`, `threshold` and `k` (plus `limit` and `db`). This one asks for aspirin neighbours at 0.7. Send `k` in place of `threshold` for kNN:

```json
{"smiles": "CC(=O)Oc1ccccc1C(=O)O", "threshold": 0.7, "db": "chembl"}
```

Over a chemfp FPS file, `mossflux search` runs the same engine. Its flags are listed by:

```sh
mossflux search --help
```

In the [mossflux CLI](https://mossflux.com/docs/cli), the `--limit` flag caps only the printed hits, and counts stay exact. A score of 1.0 means equal bits, not the same compound.

At 256-bit Morgan r=2, [mossflux ran 2.64x to 2.77x faster](https://mossflux.com/docs/benchmarks) than FPSim2 on an AMD EPYC 9645 VM over ChEMBL 37 (2.9M molecules), with 1 mossflux thread against 1 FPSim2 worker, search only, median of 11.

No aggregate win is claimed. The timings predate the 2026-10-03 hardening pass and were not re-measured.

mossflux does not claim stereochemistry-aware scoring: chirality is parsed and ignored. Canonicalisation of salts, tautomers and stereo is done before ingestion. [Try the demo](https://mossflux.com/#demo) to run a query on ChEMBL 37.

## Frequently asked questions

### Is Morgan radius 3 better than radius 2?

Neither is better in general. [Radius 3](https://www.chemstitch.ai/blog/morgan-fingerprint-radius-2-vs-3) matches the ECFP6 name and covers larger atom environments than radius 2, so Tanimoto scores shift and a cutoff chosen at radius 2 doesn't carry over. Compare both on your own library, at one width and toolkit.

### Does includeChirality change the radius 2 bits?

It can, so test it. Fingerprint the same molecules with `includeChirality` on and off, then use one setting for the query and the whole library.

### Should I use counts instead of bits for radius 2?

Use counts only if your search tool scores count vectors. [RDKit](https://schwallergroup.github.io/practical-programming-in-chemistry/tutorials/lecture_05/03_rdkit_fingerprints.html) can produce bit vectors or count vectors, so check any cutoff again after switching type.

## Morgan fingerprint radius 2 explained: check your threshold on your own library

Fix the radius, width and toolkit first, then choose a threshold from [random-pair scores in your own library](https://mossflux.com/blog/tanimoto-cutoff-similar-compounds). For a morgan fingerprint radius 2 cutoff, that order keeps the number meaningful.

[Install mossflux and run it on your library](https://mossflux.com/#get). mossflux is free and open source (MIT OR Apache-2.0):

```sh
RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli
```

Then search your SMILES or FPS file and compare the hits against your chosen threshold.

## Sources

[Morgan ECFP fingerprints — Machine Learning Knowledge Base](https://janiceto.github.io/ml-knowledge-base/02-data-preparation/feature-engineering/morgan.html) · [Understanding Morgan Fingerprints - Sinem's Blog](https://sinembudak.com/posts/understanding-morgan-fingerprints/) · [Morgan Fingerprint Radius 2 vs 3 (ECFP4 vs ECFP6): A Worked…](https://www.chemstitch.ai/blog/morgan-fingerprint-radius-2-vs-3) · [Compare morgan fingerprint 256 vs 2048 bits](https://mossflux.com/blog/morgan-fingerprint-bits) · [Practical programming in Chemistry - rdkit_fingerprints](https://schwallergroup.github.io/practical-programming-in-chemistry/tutorials/lecture_05/03_rdkit_fingerprints.html) · [mossflux design](https://mossflux.com/docs/design) · [mossflux API](https://mossflux.com/docs/api) · [mossflux benchmarks](https://mossflux.com/docs/benchmarks). Every other source is linked where the article cites it.

Facts checked on 16 December 2026 against 13 sources.
