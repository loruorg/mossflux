---
description: "FPSim2 vs chemfp: pick FPSim2 for RDKit pipelines, chemfp for billion-scale sharded search. Compare them with mossflux and learn to verify exact hits yourself."
faq:
  - answer: "mossflux loads chemfp FPS files, plain or gzip, and mossflux search returns exact f64 Tanimoto scores over them. The served database is a SMILES file instead. Its ECFP4-style bits are mossflux's own, so they do not match RDKit or other toolkits bit for bit."
    question: Does mossflux read chemfp FPS files?
  - answer: A score of 1.0 means the two fingerprints have equal bits, which is a weaker statement than identity. Salts, tautomers and stereo are not resolved by the search, so canonicalise them before ingestion. Otherwise two records of one parent compound can sit in your database as separate rows.
    question: Does a Tanimoto score of 1.0 mean two molecules are the same compound?
  - answer: mossflux has no hosted service, accounts or pricing. The public demo at mossflux.com searches ChEMBL 37 and exists to try queries. For your own data, install the CLI from source with the cargo install --git command and run mossflux serve yourself.
    question: Is there a hosted mossflux service?
image: /blog/fpsim2-vs-chemfp/featured-ab11becd4f40.webp
image_alt: Two scientists in a high-tech lab compare side-by-side holographic screens displaying teal and orange data networks.
publishDate: "2026-12-02"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/fpsim2-vs-chemfp#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\",\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]}],\"datePublished\":\"2026-12-02\",\"description\":\"FPSim2 vs chemfp: pick FPSim2 for RDKit pipelines, chemfp for billion-scale sharded search. Compare them with mossflux and learn to verify exact hits yourself.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mossflux loads chemfp FPS files, plain or gzip, and mossflux search returns exact f64 Tanimoto scores over them. The served database is a SMILES file instead. Its ECFP4-style bits are mossflux's own, so they do not match RDKit or other toolkits bit for bit.\"},\"name\":\"Does mossflux read chemfp FPS files?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A score of 1.0 means the two fingerprints have equal bits, which is a weaker statement than identity. Salts, tautomers and stereo are not resolved by the search, so canonicalise them before ingestion. Otherwise two records of one parent compound can sit in your database as separate rows.\"},\"name\":\"Does a Tanimoto score of 1.0 mean two molecules are the same compound?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mossflux has no hosted service, accounts or pricing. The public demo at mossflux.com searches ChEMBL 37 and exists to try queries. For your own data, install the CLI from source with the cargo install --git command and run mossflux serve yourself.\"},\"name\":\"Is there a hosted mossflux service?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q608751\",\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q910164\",\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q197520\",\"@type\":\"Thing\",\"description\":\"numerical programming package for the Python programming language\",\"name\":\"NumPy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NumPy\",\"https://www.wikidata.org/wiki/Q197520\",\"https://www.google.com/search?kgmid=/m/021plb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q5645805\",\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2984686\",\"@type\":\"Thing\",\"description\":\"package list of Python modules\",\"name\":\"Python Package Index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_Package_Index\",\"https://www.wikidata.org/wiki/Q2984686\",\"https://www.google.com/search?kgmid=/m/07kdx48\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q622825\",\"@type\":\"Thing\",\"description\":\"task of grouping a set of objects in such a way that objects in the same group (called a cluster) are more similar (in some sense or another) to each other than to those in other groups (clusters)\",\"name\":\"Cluster analysis\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cluster_analysis\",\"https://www.wikidata.org/wiki/Q622825\",\"https://www.google.com/search?kgmid=/m/031f5p\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\",\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]}],\"name\":\"FPSim2 vs chemfp: Which fits your workload?\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/1PMLkfeHUycW9Rk_4t4H4Ir3PY2BowPc.webp\"},\"url\":\"https://mossflux.com/blog/fpsim2-vs-chemfp\"},{\"@id\":\"https://mossflux.com/blog/fpsim2-vs-chemfp#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"},{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"FPSim2: Simple package for fast molecular similarity searches\",\"url\":\"https://github.com/chembl/FPSim2\"},{\"@type\":\"CreativeWork\",\"name\":\"chemfp\",\"url\":\"https://www.chemfp.com/\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com\"},{\"@type\":\"CreativeWork\",\"name\":\"API · mossflux docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"What's new in chemfp 5.0 — chemfp documentation 5.1 documentation\",\"url\":\"https://chemfp.com/docs/whats_new_in_50.html\"},{\"@type\":\"CreativeWork\",\"name\":\"FPSim2 · PyPI\",\"url\":\"https://pypi.org/project/FPSim2/\"},{\"@type\":\"CreativeWork\",\"name\":\"Similarity Search - FPSim2\",\"url\":\"https://chembl.github.io/FPSim2/user_guide/similarity/\"},{\"@type\":\"CreativeWork\",\"name\":\"The chemfp project - Journal of Cheminformatics\",\"url\":\"https://link.springer.com/article/10.1186/s13321-019-0398-8\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux repository\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"Deploy · mossflux docs\",\"url\":\"https://mossflux.com/docs/deploy\"},{\"@type\":\"CreativeWork\",\"name\":\"Correctness · mossflux docs\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"Benchmarks · mossflux docs\",\"url\":\"https://mossflux.com/docs/benchmarks\"},{\"@type\":\"CreativeWork\",\"name\":\"Design · mossflux docs\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux CHANGELOG.md\",\"url\":\"https://github.com/loruorg/mossflux/blob/main/CHANGELOG.md\"}],\"dateModified\":\"2026-12-02\",\"datePublished\":\"2026-12-02\",\"description\":\"FPSim2 vs chemfp: pick FPSim2 for RDKit pipelines, chemfp for billion-scale sharded search. Compare them with mossflux and learn to verify exact hits yourself.\",\"headline\":\"FPSim2 vs chemfp: Which fits your workload?\",\"image\":\"https://api.birchseek.com/m/1PMLkfeHUycW9Rk_4t4H4Ir3PY2BowPc.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/fpsim2-vs-chemfp#webpage\"},\"keywords\":[\"fpsim2 vs chemfp\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/fpsim2-vs-chemfp#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q608751\"},{\"@id\":\"https://www.wikidata.org/wiki/Q910164\"},{\"@id\":\"https://www.wikidata.org/wiki/Q197520\"},{\"@id\":\"https://www.wikidata.org/wiki/Q5645805\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2984686\"},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q622825\"},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":2069},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"numerical programming package for the Python programming language\",\"name\":\"NumPy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NumPy\",\"https://www.wikidata.org/wiki/Q197520\",\"https://www.google.com/search?kgmid=/m/021plb\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]},{\"@type\":\"Thing\",\"name\":\"chemfp - fast and portable fingerprint formats and tools\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q59265935\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"data structure for database query optimization at the expense of write and storage to maintain the index structure\",\"name\":\"Database index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Database_index\",\"https://www.wikidata.org/wiki/Q580427\",\"https://www.google.com/search?kgmid=/m/05q990\"]},{\"@type\":\"Thing\",\"description\":\"oxoacid having the structure RC(=O)OH, used as a suffix in systematic name formation to denote the –C(=O)OH group including its carbon atom\",\"name\":\"Carboxylic acid\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Carboxylic_acid\",\"https://www.wikidata.org/wiki/Q134856\",\"https://www.google.com/search?kgmid=/m/01ts1\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\",\"https://www.google.com/search?kgmid=/m/047gplc\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - fpsim2
  - chemfp
  - tanimoto similarity
  - chemical fingerprints
  - substructure search
  - mossflux
title: "FPSim2 vs chemfp: Which fits your workload?"
---

**In fpsim2 vs chemfp, [FPSim2](https://github.com/chembl/FPSim2) is the RDKit-based Python/C++ package for fast similarity searches, and [chemfp](https://www.chemfp.com/) is the Python package for working with binary fingerprints in FPS and FPB formats. [mossflux](https://mossflux.com) is a third option: an exact Rust engine for similarity and SMARTS substructure search, served over REST, MCP and gRPC. Each fits a different job, and none wins everywhere.**

The choice falls to anyone who searches a compound library with a query such as aspirin, `CC(=O)Oc1ccccc1C(=O)O`. Each tool expects a different starting point: an RDKit pipeline, a set of fingerprint files, or a network service.

After reading, you can pick a tool for your workload, judge which benchmark numbers to trust, and check what "exact" means on your own data.

> **Key Takeaways**
> - Libraries that outgrow one machine's RAM point to chemfp's FPB format and `shardsearch`, while mossflux keeps its whole index in memory.
> - Compare FPSim2 and mossflux timings only under the published conditions: 256-bit Morgan fingerprints, one thread, ChEMBL 37.
> - mossflux's server fingerprints differ from RDKit's, so reuse existing fingerprints by loading them as chemfp FPS files.
> - Test any "exact" claim by diffing a tool's hits against a brute-force Tanimoto loop on your own queries.

## FPSim2 vs chemfp vs mossflux: what is each tool for?

FPSim2 runs fast similarity search inside RDKit code, chemfp handles and searches fingerprint files in Python, and mossflux adds exact SMARTS search and a network server.

![Illustration for FPSim2 vs chemfp vs mossflux: what is each tool for?](/blog/fpsim2-vs-chemfp/image-1-847d7edf2c01.webp)

| Criterion | FPSim2 | chemfp | mossflux |
| --- | --- | --- | --- |
| Purpose | Fast similarity search | Work with binary fingerprints | Exact similarity and SMARTS search |
| Language and dependencies | Python/C++, built on RDKit | Python | Rust, no external chemistry library |
| Install route | `pip install FPSim2` | `pip install` from chemfp.com's index | `cargo install --git` |
| Beyond Tanimoto search | Dice and cosine metrics | FPB format, `shardsearch`, `simhistogram` | SMARTS search, REST, gRPC and MCP |

[FPSim2's README](https://github.com/chembl/FPSim2) describes a small NumPy-centric Python/C++ package built on RDKit, and says it performs better with high search thresholds (>=0.7).

Its licence is MIT, and its [PyPI page](https://pypi.org/project/FPSim2/) gives `pip install FPSim2` as the install command. Its [similarity guide](https://chembl.github.io/FPSim2/user_guide/similarity/) lists tanimoto (the default), dice and cosine as metrics.

chemfp suits work where fingerprints are the main object. The current chemfp release installs from [chemfp.com's own package index](https://www.chemfp.com/): `python -m pip install chemfp==5.2b2 -i https://chemfp.com/packages/`.

[The chemfp paper](https://link.springer.com/article/10.1186/s13321-019-0398-8) lists promoting the FPS format as a text-based exchange format among the project's goals. [Version 5.0](https://chemfp.com/docs/whats_new_in_50.html) updated the FPB format to handle over 1 billion fingerprints and added the `chemfp shardsearch` and `chemfp simhistogram` tools.

mossflux is the choice when you need SMARTS search or a network service. It is licensed MIT OR Apache-2.0, and the [mossflux CLI reference](https://mossflux.com/docs/cli) gives the install from source: `RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli`. The same reference covers the shell commands.

## How much memory does fingerprint search need when data outgrows RAM?

Fingerprint search needs enough RAM to hold the whole index when a tool searches in memory, so size the machine from that tool's own per-molecule figure and check what it does past that point.

The [mossflux deploy guide](https://mossflux.com/docs/deploy) says mossflux builds its index in memory when the server starts and doesn't save it to disk. On ChEMBL 37 (2,896,304 molecules) the build took 33 to 41 s and the index was 5.1 GB.

The planning figure is about 2.5 KB of RAM per molecule. It comes from this one dataset and isn't a rate to apply to other tools. The same guide covers sizing for Docker, Compose and Kubernetes.

A database larger than RAM is outside its current scope. Each start rebuilds the index, so the build time counts toward startup.

chemfp takes a different route for large collections. The [chemfp 5.0 release notes](https://chemfp.com/docs/whats_new_in_50.html) say the FPB format was updated "to handle over 1 billion fingerprints". They also describe a `shardsearch` command-line tool that "does similarity search across multiple target files and merges the result."

With shards, each target file holds only part of the collection.

## What does exact similarity search mean, and how is it checked?

Exact similarity search returns precisely the molecules a brute-force scan returns: every molecule at or above the Tanimoto threshold, or the true k nearest, with no misses and no extras. Pruning may skip rows only on a proven bound, and scores are computed so rounding cannot change which rows pass.

Pruning is where the check starts.

 [FPSim2's README](https://github.com/chembl/FPSim2) lists "Bounds for sublinear speedups" and gives a DOI, 10.1021/ci600358f, for the paper behind them. [Dalke's chemfp paper](https://link.springer.com/article/10.1186/s13321-019-0398-8) (J. Cheminformatics 11, 76, 2019) names a high-performance implementation of the BitBound algorithm as one of the project's goals.

A bound is safe when it skips a row only because that row's bit count makes the threshold unreachable.

mossflux's [correctness page](https://mossflux.com/docs/correctness) sets out its rules. BitBound runs over a popcount-sorted arena, and the bound is held as a rational and rounded down, so rounding can never drop a true hit.

kNN ranks by exact fraction, ties go to the lower popcount and then the earlier row, and scores are exact f64. The inverted bitmap index returns the same rows as the linear scan, byte for byte, and incremental append changes no answer. A limit refuses; it never changes an answer.

Put three questions to any tool, mossflux included:

- When several molecules tie at the k-th score, which one is returned, and is that rule fixed?
- What precision are the scores, and can rounding move a molecule across the threshold?
- Does the output equal a brute-force scan on your own data, and can you run that comparison yourself?

## Which fingerprint search benchmark numbers can you trust?

A speed claim is trustworthy when it states seven conditions: the machine, the instruction set (ISA), the dataset, the fingerprint width, the threshold, the thread count and the number of trials. Drop one and nobody can reproduce the number or compare it with another.

The chemfp paper sets a model for baselines. Its [stated goal](https://link.springer.com/article/10.1186/s13321-019-0398-8) was a BitBound implementation "that could be used as an effective baseline to benchmark new similarity search implementations". Its Methods section reports hardware, data sets and in-memory search, so quote chemfp timings only from the paper's own text.

The fingerprint type changes the workload too. [chemfp 5.0](https://chemfp.com/docs/whats_new_in_50.html) changed the `rdkit2fps` default to Morgan radius 3, with `--RDK` for the old fingerprint. A timing taken before that release may not describe the same work.

The one comparison mossflux makes against FPSim2 is on its [benchmarks page](https://mossflux.com/docs/benchmarks). mossflux was 2.64x to 2.77x faster at 256 bits, search only, median of 11 trials, at the threshold listed there.

| Condition | Value |
| --- | --- |
| Machine | AMD EPYC 9645 VM |
| Fingerprint | 256-bit Morgan r=2 |
| Dataset | ChEMBL 37, 2.9 million molecules |
| Threads | 1 mossflux thread, 1 FPSim2 worker |
| Timed | Search only |
| Trials | Median of 11 |

The timings predate the 2026-10-03 hardening pass and were not re-measured on the new code, though the exactness gates pass on it. No aggregate win over any tool is claimed, because aggregates across different machines are not comparable.

## Can you search by SMARTS, and what happens at the deadline?

mossflux searches by SMARTS, and a search that passes its deadline returns an error, never a partial list. Fingerprint similarity answers "what looks like this"; substructure search answers "what contains this".

[FPSim2's README](https://github.com/chembl/FPSim2) calls it a "small NumPy centric Python/C++ RDKit based package to run fast compound similarity searches". [chemfp.com](https://www.chemfp.com/) says chemfp is "perhaps best known for its high-performance fingerprint similarity search". Both present themselves as similarity tools, so the SMARTS example uses mossflux.

Take the sulfonamide pattern `S(=O)(=O)N`, first over a SMILES file and then over REST:

```sh
mossflux substruct compounds.smi 'S(=O)(=O)N'

curl -X POST http://localhost:8080/v1/substructure \
  -H 'Content-Type: application/json' \
  -d '{"smarts": "S(=O)(=O)N", "limit": 100, "offset": 0, "timeout_ms": 10000, "db": "chembl"}'
```

The request returns a hit list if the search finishes inside `timeout_ms`, and an error otherwise.

The [design page](https://mossflux.com/docs/design) lists the pipeline: parse, perceive, path screen, census, then VF2 verify. The path screen is a superset filter that never drops a match.

Results were tested against a brute-force oracle and against RDKit, where 114 of 114 queries agree. No billion-scale substructure claim is made. Chirality is parsed and ignored.

## How do you put exact search behind an API or an AI agent?

`mossflux serve` answers REST, gRPC and MCP from one engine, so the three transports cannot disagree, according to the [API documentation](https://mossflux.com/docs/api).

FPSim2 and chemfp are Python packages you call from your own code. The mossflux server is a separate process you query over the network.

Give it a SMILES file as a database:

```sh
mossflux serve --db chembl=chembl.smi
```

Its fingerprint bits are mossflux's own, not RDKit's. Keep that in mind before you compare scores across tools.

A similarity request for aspirin at threshold 0.7:

```sh
curl -X POST http://localhost:8080/v1/similarity \
  -H 'Content-Type: application/json' \
  -d '{"smiles": "CC(=O)Oc1ccccc1C(=O)O", "threshold": 0.7, "limit": 20, "db": "chembl"}'
```

Send `k` instead of `threshold` to get the k nearest neighbours.

An agent uses the same engine through five MCP tools: `list_databases`, `similarity_search`, `substructure_search`, `molecule_properties` and `get_molecule`. Register the public demo in Claude Code with:

```sh
claude mcp add --transport http mossflux https://api.mossflux.com/mcp
```

For a local agent, `mossflux mcp` speaks MCP over stdio. [Try the demo](https://mossflux.com/#demo) to send the aspirin query yourself.

## FPSim2 vs chemfp or mossflux: which one fits your workload?

Pick chemfp for Python analysis and billion-scale sharded search, FPSim2 for existing RDKit pipelines, and mossflux for API, agent or SMARTS work.

1. Python analysis and clustering: chemfp. [chemfp.com](https://www.chemfp.com/) calls it the package for anyone who works "with binary cheminformatics fingerprints in Python". The 5.x line is licensed, so check chemfp.com for the licence terms and free-build limits.
2. Existing RDKit pipelines: FPSim2, which drops into code that already runs on RDKit and favours high search thresholds.

3. Billion-scale sharded search: chemfp 5.0 FPB files with `shardsearch`, under the same licence check as item 1.
4. API, agent or SMARTS work: mossflux. One `mossflux serve` process answers all three transports, and a sulfonamide query is just `S(=O)(=O)N`. Its limits follow.

mossflux is at release 0.1.0, listed in the [changelog](https://github.com/loruorg/mossflux/blob/main/CHANGELOG.md). Know its gaps before you choose it:

- No Python bindings.
- No on-disk index and no sharding.
- No prebuilt binaries and no crates.io release.
- No stereo, salt or tautomer handling.
- Fingerprints that are not RDKit-compatible.

Existing fingerprints still carry over. To reuse fingerprints you already have, mossflux loads chemfp FPS files, plain or gzip.

## Frequently asked questions

### Does mossflux read chemfp FPS files?

Yes, mossflux loads chemfp FPS files, plain or gzip, so you can reuse fingerprints you already have. The served database is a SMILES file, and its ECFP4-style bits are mossflux's own, so they do not match RDKit or other toolkits bit for bit.

### Does a Tanimoto score of 1.0 mean two molecules are the same compound?

A score of 1.0 means the two fingerprints have equal bits, which is a weaker statement than identity. Salts, tautomers and stereo are not resolved by the search, so canonicalise them before ingestion. Otherwise two records of one parent compound can sit in your database as separate rows.

### Is there a hosted mossflux service?

mossflux has no hosted service, accounts or pricing. The public demo at mossflux.com searches ChEMBL 37 and exists to try queries. For your own data, install the CLI from source with `cargo install --git` and run `mossflux serve` yourself.

## Try exact search on your own compound library

Test your choice on your own data before you depend on it. Take 100 query molecules from your library and run them through the tool.

Run the same queries through a plain loop that computes every Tanimoto score. Diff the two hit lists at the threshold you use in practice; any difference is a missed or an extra row.

For the mossflux route, [install it and run it on your library](https://mossflux.com/#get), or try [the demo](https://mossflux.com/#demo) first. Whichever side of fpsim2 vs chemfp you land on, run that diff before you trust the results.

## Sources

[FPSim2: Simple package for fast molecular similarity…](https://github.com/chembl/FPSim2) · [chemfp](https://www.chemfp.com/) · [API · mossflux docs](https://mossflux.com/docs/api) · [The chemfp project - Journal of Cheminformatics](https://link.springer.com/article/10.1186/s13321-019-0398-8) · [What's new in chemfp 5.0 — chemfp documentation 5.1…](https://chemfp.com/docs/whats_new_in_50.html) · [Deploy · mossflux docs](https://mossflux.com/docs/deploy) · [Correctness · mossflux docs](https://mossflux.com/docs/correctness) · [Benchmarks · mossflux docs](https://mossflux.com/docs/benchmarks). Every other source is linked where the article cites it.
