---
description: "What is the ECFP4 vs Morgan fingerprint difference? ECFP4 is the algorithm, Morgan is RDKit's code, and ECFP4 maps to radius 2. Learn which settings to record."
faq:
  - answer: Radius 3 gives ECFP6 in RDKit, and radius 1 gives ECFP2. The number in an ECFP name is a diameter, so the radius is half of it. Halving the diameter in the name gives the radius value to use in RDKit, so 6 divided by 2 is 3 and 2 divided by 2 is 1.
    question: Which RDKit radius gives ECFP6 or ECFP2?
  - answer: RDKit offers both hashed and unhashed ECFP. It can return a folded bit vector (for example nBits=2048) or an unfolded fingerprint. The scores can differ between the two, so a similarity value from a folded vector may not match the value from an unfolded fingerprint of the same molecules.
    question: Is ECFP hashed or unhashed in RDKit?
  - answer: The mossflux tool cannot search count-based Morgan fingerprints, because it searches binary fingerprints only. Reduce counts to bits before you write the FPS file. The FPS file you give mossflux then contains binary fingerprints only, which is the only type the tool searches.
    question: Can mossflux search count-based Morgan fingerprints?
publishDate: "2026-12-24"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/ecfp4-vs-morgan-fingerprint#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q126094665\",\"@type\":\"Thing\",\"description\":\"type of molecular fingerprint\",\"name\":\"extended-connectivity fingerprint\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q126094665\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]}],\"datePublished\":\"2026-12-24\",\"description\":\"What is the ECFP4 vs Morgan fingerprint difference? ECFP4 is the algorithm, Morgan is RDKit's code, and ECFP4 maps to radius 2. Learn which settings to record.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Radius 3 gives ECFP6 in RDKit, and radius 1 gives ECFP2. The number in an ECFP name is a diameter, so the radius is half of it. Halving the diameter in the name gives the radius value to use in RDKit, so 6 divided by 2 is 3 and 2 divided by 2 is 1.\"},\"name\":\"Which RDKit radius gives ECFP6 or ECFP2?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"RDKit offers both hashed and unhashed ECFP. It can return a folded bit vector (for example nBits=2048) or an unfolded fingerprint. The scores can differ between the two, so a similarity value from a folded vector may not match the value from an unfolded fingerprint of the same molecules.\"},\"name\":\"Is ECFP hashed or unhashed in RDKit?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The mossflux tool cannot search count-based Morgan fingerprints, because it searches binary fingerprints only. Reduce counts to bits before you write the FPS file. The FPS file you give mossflux then contains binary fingerprints only, which is the only type the tool searches.\"},\"name\":\"Can mossflux search count-based Morgan fingerprints?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q7197271\",\"@type\":\"Thing\",\"description\":\"desktop software program to process and analyze data\",\"name\":\"Pipeline Pilot\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Pipeline_Pilot\",\"https://www.wikidata.org/wiki/Q7197271\",\"https://www.google.com/search?kgmid=/m/0r3w502\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1130645\",\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]}],\"name\":\"Difference between ECFP4 and morgan fingerprints\",\"url\":\"https://mossflux.com/blog/ecfp4-vs-morgan-fingerprint\"},{\"@id\":\"https://mossflux.com/blog/ecfp4-vs-morgan-fingerprint#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q126094665\"},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Morgan Fingerprint Radius 2 vs 3 (ECFP4 vs ECFP6): A Worked Example\",\"url\":\"https://www.chemstitch.ai/blog/morgan-fingerprint-radius-2-vs-3\"},{\"@type\":\"CreativeWork\",\"name\":\"Which RDKit fingerprint corresponds to the ECFP4 fingerprint\",\"url\":\"https://stackoverflow.com/questions/68359701/which-rdkit-fingerprint-corresponds-to-the-ecfp4-fingerprint\"},{\"@type\":\"CreativeWork\",\"name\":\"[Rdkit-discuss] Difference between ECFP and MorganFingerprint\",\"url\":\"https://rdkit-discuss.narkive.com/fOpYKA9i/difference-between-ecfp-and-morganfingerprint\"},{\"@type\":\"CreativeWork\",\"name\":\"Compare morgan fingerprint 256 vs 2048 bits\",\"url\":\"https://mossflux.com/blog/morgan-fingerprint-bits\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux correctness\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux API\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux CLI\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"Morgan ECFP fingerprints — Machine Learning Knowledge Base\",\"url\":\"https://janiceto.github.io/ml-knowledge-base/02-data-preparation/feature-engineering/morgan.html\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux CLI documentation\",\"url\":\"https://mossflux.com/#get\"}],\"dateModified\":\"2026-12-24\",\"datePublished\":\"2026-12-24\",\"description\":\"What is the ECFP4 vs Morgan fingerprint difference? ECFP4 is the algorithm, Morgan is RDKit's code, and ECFP4 maps to radius 2. Learn which settings to record.\",\"headline\":\"Difference between ECFP4 and morgan fingerprints\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/ecfp4-vs-morgan-fingerprint#webpage\"},\"keywords\":[\"ecfp4 vs morgan fingerprint difference\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/ecfp4-vs-morgan-fingerprint#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q7197271\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1130645\"},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":1113},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\"]},{\"@type\":\"Thing\",\"description\":\"data structure for database query optimization at the expense of write and storage to maintain the index structure\",\"name\":\"Database index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Database_index\",\"https://www.wikidata.org/wiki/Q580427\",\"https://www.google.com/search?kgmid=/m/05q990\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - ecfp4
  - morgan fingerprint
  - rdkit
  - tanimoto similarity
  - cheminformatics
  - similarity search
title: Difference between ECFP4 and morgan fingerprints
---

**ECFP is a [named algorithm](https://www.chemstitch.ai/blog/morgan-fingerprint-radius-2-vs-3) (Rogers & Hahn, J. Chem. Inf. Model. 2010) whose number is a diameter, while Morgan is RDKit's implementation, which takes a radius, so [ECFP4 corresponds to Morgan radius 2](https://stackoverflow.com/questions/68359701/which-rdkit-fingerprint-corresponds-to-the-ecfp4-fingerprint). The ecfp4 vs morgan fingerprint difference is one of scope: algorithm versus implementation. Check bits and scores before treating fingerprints from two toolkits as interchangeable.**

A paper gives a Tanimoto cutoff on ECFP4, or your index was built with one toolkit and your queries come from another. Before you reuse either, you need the ecfp4 vs morgan fingerprint difference in checkable terms.

After reading, you'll be able to tell what the name fixes, what depends on the code that produced the bits, and which settings to record so a hit list can be reproduced.

> **Key Takeaways**
> - [Treat each toolkit's ECFP4](https://www.chemstitch.ai/blog/morgan-fingerprint-radius-2-vs-3) as its own implementation, and check any published cutoff before reuse.
> - Radius, folded width and bits versus counts each move a Tanimoto score further than the label does.
> - Two exact indexes that return different hits are reading different fingerprints.
> - Set a cutoff from random pairs in your own library, at your exact settings.

## What is the ECFP4 vs Morgan fingerprint difference?

ECFP4 is the published algorithm, sized by diameter, and a Morgan fingerprint is RDKit's code for it, sized by radius.

| Criterion | ECFP4 as published | Morgan in RDKit |
| --- | --- | --- |
| What it is | Named algorithm | Library implementation |
| Size parameter | Diameter 4 | Radius 2 |
| Where defined | Rogers & Hahn, 2010 | RDKit documentation |

[Rogers & Hahn's number](https://www.chemstitch.ai/blog/morgan-fingerprint-radius-2-vs-3) counts bonds across: ECFP4 covers atom environments up to 4 bonds across, and ECFP6 up to 6. RDKit counts bonds out from the centre atom, so ECFP2, ECFP4 and ECFP6 map to radius 1, 2 and 3.

The [RDKit documentation](https://stackoverflow.com/questions/68359701/which-rdkit-fingerprint-corresponds-to-the-ecfp4-fingerprint) says a radius of 2 is roughly equivalent to ECFP4. A [2015 rdkit-discuss poster](https://rdkit-discuss.narkive.com/fOpYKA9i/difference-between-ecfp-and-morganfingerprint) wrote that "Most researchers are using Pipeline Pilot to calculate ECFP. But, Pipeline Pilot is not open source," and asked how far Morgan output sits from ECFP.

A collaborator's cutoff of Tanimoto 0.40 cannot be reused without checking it on your own pipeline.

For aspirin, `CC(=O)Oc1ccccc1C(=O)O`, the current RDKit call for radius 2 and 2048 folded bits is:

```python
from rdkit import Chem
from rdkit.Chem import rdFingerprintGenerator

mol = Chem.MolFromSmiles("CC(=O)Oc1ccccc1C(=O)O")
gen = rdFingerprintGenerator.GetMorganGenerator(radius=2, fpSize=2048)
fp = gen.GetFingerprint(mol)
```

When you cite a method, name ECFP4 with the paper and the toolkit. When you write code, use Morgan radius 2 and record the toolkit version, the width and the bit or count mode.

## Which settings change a Tanimoto score more than the name?

Check these generator settings, each of which maps to an RDKit argument:

1. Radius (`radius`). Check which radius a published cutoff used before you compare against it.
2. Folded width (`fpSize`). 2048, 1024 and 256 fold the same hashed environments into fewer positions, so [smaller widths add collisions](https://mossflux.com/blog/morgan-fingerprint-bits) and change hits.
3. Bits or counts (`GetFingerprint` or `GetCountFingerprint`). A count vector records how often each fragment occurs. Compare bits with bits and counts with counts.
4. Chirality (`includeChirality`). This decides whether stereo tags enter the atom hashes. Turn it on only if your library keeps stereo.
5. Feature invariants (`atomInvariantsGenerator`). Swapping the default invariants for the feature-based generator gives FCFP-style bits, which are a different fingerprint from ECFP.

```python
from rdkit import Chem
from rdkit.Chem import rdFingerprintGenerator as rfg

mol = Chem.MolFromSmiles("CC(=O)Oc1ccccc1C(=O)O")
base = rfg.GetMorganGenerator(radius=2, fpSize=2048)
wide = rfg.GetMorganGenerator(radius=3, fpSize=256)
chiral = rfg.GetMorganGenerator(radius=2, fpSize=2048, includeChirality=True)
fcfp = rfg.GetMorganGenerator(
    radius=2, fpSize=2048,
    atomInvariantsGenerator=rfg.GetMorganFeatureAtomInvGen(),
)
bits = base.GetFingerprint(mol)
counts = base.GetCountFingerprint(mol)
```

On aspirin, `base` and `wide` return different vectors for the same molecule. Score a second molecule against each and you get two different Tanimoto values from one structure pair.

Count and bit vectors also diverge. [One RDKit user asked](https://stackoverflow.com/questions/68359701/which-rdkit-fingerprint-corresponds-to-the-ecfp4-fingerprint) why similarity was "much smaller" with `GetMorganFingerprintAsBitVect(nBits=2048)` than with `GetMorganFingerprint`.

## How does the ECFP4 vs Morgan fingerprint difference affect a similarity search index?

An exact similarity index reads whatever bits it is given, so the fingerprint is the only place two toolkits can disagree. [mossflux's correctness documentation](https://mossflux.com/docs/correctness) says both of its engines return exactly what a brute-force scan returns, so a different hit set between two toolkits comes from their fingerprints.

[mossflux's documentation](https://mossflux.com/docs/) notes that `score == 1.0` means equal bits, not the same compound. Canonicalisation (salts, tautomers, stereo) is your job before ingestion, including [salt stripping before fingerprinting](https://mossflux.com/blog/salt-stripping-fingerprinting).

According to the [mossflux API reference](https://mossflux.com/docs/api), `mossflux serve` computes its own 2048-bit ECFP4-style fingerprints, so a query is just a SMILES such as `CC(=O)Oc1ccccc1C(=O)O`. These bits are mossflux's own, and RDKit and other toolkits produce different ones.

To search RDKit Morgan bits instead, generate them with `rdFingerprintGenerator.GetMorganGenerator(radius=2, fpSize=2048)`, write an FPS file and [run `mossflux search`](https://mossflux.com/docs/cli) over it (FPS file, plain or gzip). [Checking RDKit fingerprints across toolkits](https://mossflux.com/blog/rdkit-fingerprint-compatibility) covers the comparison step.

[One worked example](https://www.chemstitch.ai/blog/morgan-fingerprint-radius-2-vs-3) asks "Can you reuse their cutoff?" and answers "Not without checking." Decide as follows:

1. Copying a published cutoff: score random pairs from your own library on your own fingerprint and set the cutoff above that distribution. The noise floor moves with radius and with bits versus counts.
2. Building an index: use one toolkit and one setting per index. Don't mix fingerprints from different toolkits, or different radii, in the same index.
3. Folding: fold to a smaller width only when you record the width. The same molecules score differently at 2048 and 256 bits.
4. Recording: keep the toolkit, its version, the radius, the width, and whether you used bits or counts, so someone else can reproduce the hit list.

You can [try the demo](https://mossflux.com/#demo) to see how a SMILES query is scored on mossflux's own fingerprints.

## Frequently asked questions

### Which RDKit radius gives ECFP6 or ECFP2?

[Radius 3 gives ECFP6](https://janiceto.github.io/ml-knowledge-base/02-data-preparation/feature-engineering/morgan.html), and radius 1 gives ECFP2. The [number in an ECFP name](https://www.chemstitch.ai/blog/morgan-fingerprint-radius-2-vs-3) is a diameter, so the radius is half of it.

### Is ECFP hashed or unhashed in RDKit?

RDKit offers both. [RDKit's Morgan functions](https://stackoverflow.com/questions/68359701/which-rdkit-fingerprint-corresponds-to-the-ecfp4-fingerprint) can return a folded bit vector (for example `nBits=2048`) or an unfolded fingerprint, and the scores can differ between the two.

### Can mossflux search count-based Morgan fingerprints?

If you've got count fingerprints, reduce them to bits before you write the FPS file.

## Search your library with a fingerprint you can reproduce

A reproducible search starts with one fingerprint recipe, written down, and an exact search run over it.

Install [mossflux](https://mossflux.com) from source with `cargo install --git https://github.com/loruorg/mossflux mossflux-cli` and [run it on your library](https://mossflux.com/#get).

## Sources

[Morgan Fingerprint Radius 2 vs 3 (ECFP4 vs ECFP6): A Worked…](https://www.chemstitch.ai/blog/morgan-fingerprint-radius-2-vs-3) · [Which RDKit fingerprint corresponds to the ECFP4 fingerprint](https://stackoverflow.com/questions/68359701/which-rdkit-fingerprint-corresponds-to-the-ecfp4-fingerprint) · [\[Rdkit-discuss\] Difference between ECFP and…](https://rdkit-discuss.narkive.com/fOpYKA9i/difference-between-ecfp-and-morganfingerprint) · [Compare morgan fingerprint 256 vs 2048 bits](https://mossflux.com/blog/morgan-fingerprint-bits) · [mossflux correctness](https://mossflux.com/docs/correctness) · [mossflux API](https://mossflux.com/docs/api) · [mossflux CLI](https://mossflux.com/docs/cli) · [Morgan ECFP fingerprints — Machine Learning Knowledge Base](https://janiceto.github.io/ml-knowledge-base/02-data-preparation/feature-engineering/morgan.html). Every other source is linked where the article cites it.

Facts checked on 21 December 2026 against 9 sources.
