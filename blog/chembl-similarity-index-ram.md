---
description: How much RAM for a ChEMBL similarity index? Plan about 2.5 KB per molecule, a 5.1 GB index for ChEMBL 37. Learn how to size your host before you build.
faq:
  - answer: Load the ChEMBL chemreps file, which holds SMILES. mossflux reads ChEMBL chemreps and other SMILES files, and it does not read SDF. Because SMILES is the format it reads, the chemreps download is the right choice for building the index, and an SDF download will not load.
    question: Which ChEMBL file should I load?
  - answer: Folding is supported for 2048-bit fingerprints folded to 256 bits, and it changes how much RAM the index uses. Measure a folded index before you set a container limit, so the limit reflects the footprint of your own folded index, and that measured figure is the one to use.
    question: Will folding 2048-bit fingerprints to 256 bits cut RAM?
  - answer: A newer release can change the figure, because the 5.1 GB number was documented for ChEMBL 37. For a newer release, multiply its molecule count by 2.5 KB to get the RAM needed for the index, and treat the result as an estimate.
    question: Will the figure change with a newer ChEMBL release?
  - answer: Extra requests wait when you send more than 4 searches at once, because 4 concurrent searches is the default. The first four run together, and each additional request waits for its turn behind the searches already running, so a burst above that count is spread out over time.
    question: What if I send more than 4 searches at once?
image: /blog/chembl-similarity-index-ram/featured-9286a82745e5.webp
image_alt: Illustration for How much RAM for a ChEMBL similarity index?
publishDate: "2026-12-03"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/chembl-similarity-index-ram#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\",\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]}],\"datePublished\":\"2026-12-03\",\"description\":\"How much RAM for a ChEMBL similarity index? Plan about 2.5 KB per molecule, a 5.1 GB index for ChEMBL 37. Learn how to size your host before you build.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Load the ChEMBL chemreps file, which holds SMILES. mossflux reads ChEMBL chemreps and other SMILES files, and it does not read SDF. Because SMILES is the format it reads, the chemreps download is the right choice for building the index, and an SDF download will not load.\"},\"name\":\"Which ChEMBL file should I load?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Folding is supported for 2048-bit fingerprints folded to 256 bits, and it changes how much RAM the index uses. Measure a folded index before you set a container limit, so the limit reflects the footprint of your own folded index, and that measured figure is the one to use.\"},\"name\":\"Will folding 2048-bit fingerprints to 256 bits cut RAM?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A newer release can change the figure, because the 5.1 GB number was documented for ChEMBL 37. For a newer release, multiply its molecule count by 2.5 KB to get the RAM needed for the index, and treat the result as an estimate.\"},\"name\":\"Will the figure change with a newer ChEMBL release?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Extra requests wait when you send more than 4 searches at once, because 4 concurrent searches is the default. The first four run together, and each additional request waits for its turn behind the searches already running, so a burst above that count is spread out over time.\"},\"name\":\"What if I send more than 4 searches at once?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q5295\",\"@type\":\"Thing\",\"description\":\"form of computer data storage\",\"name\":\"Random-access memory\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Random-access_memory\",\"https://www.wikidata.org/wiki/Q5295\",\"https://www.google.com/search?kgmid=/g/11gbxcrvbg\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q612752\",\"@type\":\"Thing\",\"description\":\"program and library designed to interconvert between many file formats used in molecular modeling and computational chemistry\",\"name\":\"Open Babel\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open_Babel\",\"https://www.wikidata.org/wiki/Q612752\",\"https://www.google.com/search?kgmid=/m/09wfvw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]}],\"name\":\"How much RAM for a ChEMBL similarity index?\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/i0Wz4Hbw0t8T2u4ecqG64c0tAxHV46A8.webp\"},\"url\":\"https://mossflux.com/blog/chembl-similarity-index-ram\"},{\"@id\":\"https://mossflux.com/blog/chembl-similarity-index-ram#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Deploy · mossflux docs\",\"url\":\"https://mossflux.com/docs/deploy\"},{\"@type\":\"CreativeWork\",\"name\":\"API · mossflux docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"Substructure and similarity searching a large dataset\",\"url\":\"https://openbabel.org/docs/GUITutorial/Searching.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Correctness · mossflux docs\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com/#demo\"},{\"@type\":\"CreativeWork\",\"name\":\"FPSim2 - GitHub Pages\",\"url\":\"https://chembl.github.io/FPSim2/index.html\"}],\"dateModified\":\"2026-12-03\",\"datePublished\":\"2026-12-03\",\"description\":\"How much RAM for a ChEMBL similarity index? Plan about 2.5 KB per molecule, a 5.1 GB index for ChEMBL 37. Learn how to size your host before you build.\",\"headline\":\"How much RAM for a ChEMBL similarity index?\",\"image\":\"https://api.birchseek.com/m/i0Wz4Hbw0t8T2u4ecqG64c0tAxHV46A8.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/chembl-similarity-index-ram#webpage\"},\"keywords\":[\"how much ram for chembl similarity index\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/chembl-similarity-index-ram#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q5295\"},{\"@id\":\"https://www.wikidata.org/wiki/Q612752\"},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":974},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"numerical programming package for the Python programming language\",\"name\":\"NumPy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NumPy\",\"https://www.wikidata.org/wiki/Q197520\",\"https://www.google.com/search?kgmid=/m/021plb\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"name\":\"chemfp - fast and portable fingerprint formats and tools\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q59265935\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"data structure for database query optimization at the expense of write and storage to maintain the index structure\",\"name\":\"Database index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Database_index\",\"https://www.wikidata.org/wiki/Q580427\",\"https://www.google.com/search?kgmid=/m/05q990\"]},{\"@type\":\"Thing\",\"description\":\"oxoacid having the structure RC(=O)OH, used as a suffix in systematic name formation to denote the –C(=O)OH group including its carbon atom\",\"name\":\"Carboxylic acid\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Carboxylic_acid\",\"https://www.wikidata.org/wiki/Q134856\",\"https://www.google.com/search?kgmid=/m/01ts1\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - chembl
  - similarity search
  - ram sizing
  - fingerprints
  - in-memory index
  - cheminformatics
title: How much RAM for a ChEMBL similarity index?
---

**How much RAM for a ChEMBL similarity index comes down to the molecule count: the [mossflux deploy docs](https://mossflux.com/docs/deploy) plan on about 2.5 KB of RAM per molecule, and document a 5.1 GB index for ChEMBL 37 (2,896,304 molecules, 2048-bit ECFP4-style fingerprints). The index is built in memory at every start and isn't saved to disk, so it must fit in RAM, with headroom on top. A raw-bits estimate (256 bytes per fingerprint) is far lower than a working index.**

Engineers who put a ChEMBL similarity index behind an API must set a container memory limit before any data is loaded. Molecule count and fingerprint width give a first estimate, and the server's documented figures give the planning number.

Start with the input file. [Open Babel's tutorial](https://openbabel.org/docs/GUITutorial/Searching.html) starts from ChEMBL's 2D SDF download, while [mossflux's CLI](https://mossflux.com/docs/cli) reads SMILES files and ChEMBL chemreps, gzip included, but not SDF.

> **Key Takeaways**
> - Size the host on the per-molecule rate rather than raw fingerprint bits, and leave headroom above it.
> - A smaller budget only limits what you can host: [mossflux returns the same rows](https://mossflux.com/docs/correctness) as a brute-force scan.
> - [4 searches run at once](https://mossflux.com/docs/api) by default, and more wait. `/ready` returns 503 until every database is loaded.

## How much RAM does a ChEMBL similarity index need?

The [mossflux deploy docs](https://mossflux.com/docs/deploy) give two figures for ChEMBL 37 (2,896,304 molecules): an index of 5.1 GB and a planning rate of about 2.5 KB of RAM per molecule. The build takes 33 to 41 s.

![Illustration for How much RAM does a ChEMBL similarity index need?](/blog/chembl-similarity-index-ram/image-1-d6ba73fd0051.webp)

| Quantity | Documented value | Conditions |
| --- | --- | --- |
| Dataset | ChEMBL 37, 2,896,304 molecules | Whole set, exact search |
| Fingerprint | 2048-bit ECFP4-style | mossflux's own bits |
| Index size | 5.1 GB | Built in memory at start |
| RAM planning rate | about 2.5 KB per molecule | Per molecule |
| Build time | 33 to 41 s | At start |

Every figure refers to 2048-bit ECFP4-style fingerprints, which the server computes itself. The [mossflux API reference](https://mossflux.com/docs/api) says these bits are mossflux's own and don't match RDKit.

Multiplying the rate by the molecule count is arithmetic, not a measurement: 2,896,304 x 2.5 KB is about 7.2 GB. Size the host on the per-molecule rate to stay on the safe side, and leave headroom above that total.

To see the index working, [try the ChEMBL 37 demo](https://mossflux.com/#demo), which runs on one small 4-thread server.

## How do you estimate RAM for a similarity index from molecule count?

To work out how much RAM for ChEMBL similarity index hosting you need, multiply molecules by fingerprint bits and divide by 8 for a raw floor. Then plan on the documented per-molecule rate plus headroom.

```text
raw bytes = molecules x fingerprint bits / 8
```

ChEMBL 37 holds 2,896,304 molecules. A 2048-bit fingerprint is 256 bytes, so 2,896,304 x 256 B is about 0.74 GB of raw fingerprints.

The [mossflux deploy documentation](https://mossflux.com/docs/deploy) puts the working index at about 2.5 KB per molecule, far above the 256 bytes of raw bits. Use the raw figure as a floor and the 2.5 KB rate as the planning number.

The [mossflux API reference](https://mossflux.com/docs/api) caps requests at 4 concurrent searches by default, with extra requests waiting, and at 10,000 hits per request. Those caps bound the load but don't translate into a memory figure, so reserve headroom beyond the index estimate.

[FPSim2 lists multicore searching](https://chembl.github.io/FPSim2/index.html) as a feature too, and the same headroom advice applies when sizing it.

The 2.5 KB rate was documented for ChEMBL 37. Measure an in-house collection before you fix a container limit.

## In-memory or on-disk: which mode does each tool offer?

mossflux offers only an in-memory index, while FPSim2 offers both in-memory and on-disk search.

| Tool | In-memory mode | On-disk mode |
| --- | --- | --- |
| mossflux | Yes, only | None |
| FPSim2 | Yes | Yes |

The [mossflux deploy docs](https://mossflux.com/docs/deploy) say the index is built in memory at start and is not saved to disk, so the whole dataset must fit in RAM. The price is a rebuild at every start, 33 to 41 s for ChEMBL 37 (2,896,304 molecules).

[FPSim2's documentation](https://chembl.github.io/FPSim2/index.html) lists "Supports in-memory and on-disk search modes". If your dataset is bigger than the memory you can give a process, FPSim2 has a path for it and mossflux doesn't.

[Open Babel's documentation](https://openbabel.org/docs/GUITutorial/Searching.html) describes its fs fastsearch index as the format to use "when searching large datasets (like ChEMBL)". That index is a file you build once and reuse.

Which tool suits which case:

- mossflux: a dataset that fits in RAM behind an always-on API.
- FPSim2: data larger than RAM.
- Open Babel: a reusable index file for command-line work.

mossflux returns the same rows as a brute-force scan, so a smaller memory budget never changes an answer; it only limits what you can host. The [mossflux correctness page](https://mossflux.com/docs/correctness) defines what "exact" means.

## Frequently asked questions

### Will folding 2048-bit fingerprints to 256 bits cut RAM?

The documented per-molecule rate assumes full-width fingerprints, so measure a folded index before you set a container limit.

### Will the figure change with a newer ChEMBL release?

The 5.1 GB figure was documented for ChEMBL 37. For a newer release, multiply its molecule count by 2.5 KB and treat the result as an estimate.

### What if I send more than 4 searches at once?

Extra requests wait, since 4 concurrent searches is the default.

## Check your ChEMBL RAM budget, then build the index

Before you set a container limit:

1. Multiply your library's molecule count by about 2.5 KB.
2. Add headroom beyond that estimate.
3. Check that the host holds the total.

## Sources

[API · mossflux docs](https://mossflux.com/docs/api) · [Deploy · mossflux docs](https://mossflux.com/docs/deploy) · [Substructure and similarity searching a large dataset](https://openbabel.org/docs/GUITutorial/Searching.html) · [Correctness · mossflux docs](https://mossflux.com/docs/correctness) · [mossflux · exact similarity search at billions of molecules…](https://mossflux.com/#demo) · [FPSim2 - GitHub Pages](https://chembl.github.io/FPSim2/index.html)
