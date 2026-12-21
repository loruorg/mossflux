---
description: Which free molecular similarity search software fits? Use a web form for pasted lists or self-hosted mossflux for whole libraries. Learn limits and RAM cost.
faq:
  - answer: "mossflux can search millions of molecules without an account. It is free, open source (MIT OR Apache-2.0) and covers ChEMBL 37's 2.9 million molecules. It holds the index in memory, at about 2.5 KB per molecule, and does not save the index to disk."
    question: Can free software search millions of molecules without an account?
  - answer: The tool does not match stereoisomers, salts or tautomers. mossflux parses chirality in the SMILES and then ignores it. It also has no salt handling and no tautomer handling. Canonicalise your SMILES before ingestion, since mossflux does not handle salts or tautomers itself.
    question: Will it match stereoisomers, salts or tautomers?
  - answer: An AI agent can run the search through MCP tools such as similarity_search and substructure_search. Agents connect over HTTP at /mcp, or over stdio by running the command mossflux mcp. REST and gRPC are also available and run on the same engine.
    question: Can an AI agent run the search?
image: /blog/free-molecular-similarity-search-software/featured-a337d0add99a.webp
image_alt: Illustration for Run free molecular similarity search software
publishDate: "2026-12-21"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/free-molecular-similarity-search-software#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q130850909\",\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]}],\"datePublished\":\"2026-12-21\",\"description\":\"Which free molecular similarity search software fits? Use a web form for pasted lists or self-hosted mossflux for whole libraries. Learn limits and RAM cost.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mossflux can search millions of molecules without an account. It is free, open source (MIT OR Apache-2.0) and covers ChEMBL 37's 2.9 million molecules. It holds the index in memory, at about 2.5 KB per molecule, and does not save the index to disk.\"},\"name\":\"Can free software search millions of molecules without an account?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The tool does not match stereoisomers, salts or tautomers. mossflux parses chirality in the SMILES and then ignores it. It also has no salt handling and no tautomer handling. Canonicalise your SMILES before ingestion, since mossflux does not handle salts or tautomers itself.\"},\"name\":\"Will it match stereoisomers, salts or tautomers?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"An AI agent can run the search through MCP tools such as similarity_search and substructure_search. Agents connect over HTTP at /mcp, or over stdio by running the command mossflux mcp. REST and gRPC are also available and run on the same engine.\"},\"name\":\"Can an AI agent run the search?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q18216\",\"@type\":\"Thing\",\"description\":\"medication used to treat pain and decrease the risk of heart disease\",\"name\":\"Aspirin\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Aspirin\",\"https://www.wikidata.org/wiki/Q18216\",\"https://www.google.com/search?kgmid=/m/0qkc\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q186011\",\"@type\":\"Thing\",\"description\":\"subdiscipline of chemistry about stereoisomers and the relative spatial arrangement of atoms\",\"name\":\"Stereochemistry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Stereochemistry\",\"https://www.wikidata.org/wiki/Q186011\",\"https://www.google.com/search?kgmid=/m/073vq\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]}],\"name\":\"Run free molecular similarity search software\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/_m07Ir5p2I5O8p5ZMJvX-J8DcN_cI_ee.webp\"},\"url\":\"https://mossflux.com/blog/free-molecular-similarity-search-software\"},{\"@id\":\"https://mossflux.com/blog/free-molecular-similarity-search-software#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q130850909\"},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux design\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"Molecular similarity search Online | ProteinIQ\",\"url\":\"https://proteiniq.io/app/molecular-similarity-search\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux deploy docs\",\"url\":\"https://mossflux.com/docs/deploy\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux docs: get started\",\"url\":\"https://mossflux.com/docs/\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com/\"},{\"@type\":\"CreativeWork\",\"name\":\"Check an open source molecular search license\",\"url\":\"https://mossflux.com/blog/open-source-molecular-search-license\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux demo\",\"url\":\"https://mossflux.com/#demo\"},{\"@type\":\"CreativeWork\",\"name\":\"Molecular Similarity and Substructure Search - moldraw.com\",\"url\":\"https://www.moldraw.com/tools/free-chem-tools/molecular-similarity-substructure-search.html\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux benchmarks\",\"url\":\"https://mossflux.com/docs/benchmarks\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux correctness\",\"url\":\"https://mossflux.com/docs/correctness\"}],\"dateModified\":\"2026-12-21\",\"datePublished\":\"2026-12-21\",\"description\":\"Which free molecular similarity search software fits? Use a web form for pasted lists or self-hosted mossflux for whole libraries. Learn limits and RAM cost.\",\"headline\":\"Run free molecular similarity search software\",\"image\":\"https://api.birchseek.com/m/_m07Ir5p2I5O8p5ZMJvX-J8DcN_cI_ee.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/free-molecular-similarity-search-software#webpage\"},\"keywords\":[\"free molecular similarity search software\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/free-molecular-similarity-search-software#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q18216\"},{\"@id\":\"https://www.wikidata.org/wiki/Q186011\"},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":1235},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"data structure for database query optimization at the expense of write and storage to maintain the index structure\",\"name\":\"Database index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Database_index\",\"https://www.wikidata.org/wiki/Q580427\",\"https://www.google.com/search?kgmid=/m/05q990\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - molecular similarity
  - tanimoto similarity
  - smarts substructure search
  - cheminformatics
  - open source
  - chembl
title: Run free molecular similarity search software
---

**Free molecular similarity search software means an open licence, no account and no quota. A whole library needs a self-hosted tool such as [mossflux](https://mossflux.com), where every result matches a brute-force scan.**

The gap shows up for chemists and engineers with a few million SMILES and one query molecule. Free web forms stop at a pasted list or a small upload, and the library doesn't fit.

By the end you can judge a tool's licence and limits, read a Tanimoto score, write a SMARTS query and work out what an in-memory index costs in RAM.

> **Key Takeaways**
> - `score == 1.0` means equal bits, not the same compound.
> - Scores change with fingerprint type and width, so tools' numbers don't compare.
> - ChEMBL 37 (2,896,304 molecules) needs a 5.1 GB in-memory index, about 2.5 KB of RAM per molecule.

## What makes molecular similarity search software free?

Free molecular similarity search software has an open licence, needs no account and states its limits. Web forms are free to use but cap file size or credits and take pasted lists. Self-hosted open-source engines such as [mossflux](https://mossflux.com/) run on your own library, limited by RAM rather than quotas.

![Illustration for What makes molecular similarity search software free?](/blog/free-molecular-similarity-search-software/image-1-4f4458f6d2c6.webp)

Four checks make "free" testable for any free molecular similarity search software:

- Licence: the code is open source, so you can read and rebuild it.
- Account: there is nothing to register for.
- Where it runs: a web form on someone else's server, or a program on yours.
- Limits: file size, credits, request caps, memory.

[mossflux's get-started docs](https://mossflux.com/docs/) say it is open source under MIT OR Apache-2.0, with no account and no paid plan.

Every result matches a brute-force scan, with no false negatives and no false positives, because a prune rejects only on a proven bound.

Memory is the cost. The index is built in memory at start and isn't saved to disk, so every start rebuilds it.

The [public mossflux demo](https://mossflux.com/#demo) searches that same set, about 2.9 million molecules, on one small 4-thread server.

| Supported | Not supported |
| --- | --- |
| SMILES files, gzip included | SDF/MOL or InChI input |
| chemfp FPS files, gzip included | Stereochemistry-aware matching (chirality is parsed and ignored) |
| Tanimoto threshold and kNN search, SMARTS substructure search | Salt stripping, tautomer handling |
| In-memory index | Persisted index |
| REST, gRPC, MCP, CLI | Python bindings, crates.io release, prebuilt binaries |

A licence check has a second half. As [mossflux's guide to open source search licences](https://mossflux.com/blog/open-source-molecular-search-license) puts it, the code licence doesn't cover the data. Your compound library has its own terms.

## How does Tanimoto similarity search score two molecules?

Tanimoto similarity is the number of fingerprint bits two molecules share divided by the number of bits set in either: T = c / (a + b - c). Here a and b are the bits set in each fingerprint, and c is the count of bits set in both. The score runs from 0 to 1.

A threshold search returns every molecule at or above t. A kNN search returns the k highest scores.

Compare aspirin `CC(=O)Oc1ccccc1C(=O)O` with itself and c = a = b, so T = c / (c + c - c) = 1.0.

If fingerprint A is `10110100` and B is `10010110`, each has 4 bits set (a = 4, b = 4) and 3 positions are set in both (c = 3). T = 3 / (4 + 4 - 3) = 0.6.

A threshold search at t = 0.6 keeps this pair. A kNN search with k = 10 returns the ten best scores, however low. mossflux ranks kNN by exact fraction, and [its design notes](https://mossflux.com/docs/design) say ties go to the lower popcount, then the earlier row.

A score belongs to its fingerprint and width. [MolDraw's similarity tool](https://www.moldraw.com/tools/free-chem-tools/molecular-similarity-substructure-search.html) states that its "scores use a 512-bit substructure-fragment fingerprint", while [ProteinIQ's form](https://proteiniq.io/app/molecular-similarity-search) asks you to pick fingerprint, Morgan radius and size.

mossflux's server builds its own 2048-bit ECFP4-style bits, which don't match RDKit bit for bit.

Exact pruning keeps every true hit. The inverted bitmap returns the same rows as the linear scan.

The [mossflux benchmark tables](https://mossflux.com/docs/benchmarks) report that mossflux is 2.64x to 2.77x faster than FPSim2 on an AMD EPYC 9645 VM, with 256-bit Morgan r=2 fingerprints over ChEMBL 37 (2.9M molecules), 1 mossflux thread against 1 FPSim2 worker, search only, median of 11.

## How does SMARTS substructure search find a match?

SMARTS substructure search finds a match by sending a query pattern through a short pipeline that discards most molecules cheaply and checks the survivors atom by atom.

The sulfonamide pattern `S(=O)(=O)N` reads as a sulfur with two double-bonded oxygens and a nitrogen. Any SMILES is also a valid SMARTS.

The stricter form `[SX4](=O)(=O)[NX3]` uses the `X` primitive (total connections).

For each query, [mossflux's design notes](https://mossflux.com/docs/design) list five steps:

1. Parse the pattern.
2. Perceive rings and aromaticity in each molecule.
3. Screen by atom paths. This filter is a superset, so it never drops a match.
4. Count atoms and bonds in 32 classes. Exact classes answer without the matcher.
5. Verify the remaining candidates with VF2.

If you search a SMILES file for `S(=O)(=O)N`, most rows without sulfur or nitrogen fall at step 3 or 4. Only molecules that pass both reach VF2, which tries to map the pattern's atoms onto the molecule's atoms.

The [mossflux CLI docs](https://mossflux.com/docs/cli) explain why a deadline exists. Subgraph matching is NP-complete, so a short query can take exponential time.

The server default is 10 s and the maximum is 60 s.

mossflux's tests compare it with a brute-force oracle and with RDKit, and all 114 of 114 queries agree in the [RDKit differential](https://mossflux.com/docs/correctness).

The [benchmark documentation](https://mossflux.com/docs/benchmarks) puts speed at 5.2 to 160 million molecules a second per thread. That covers a 17-query battery on 2M ChEMBL rows, 8 threads, an EPYC 9645 VM, median of 3.

The timings predate the 2026-10-03 hardening pass, and no billion-scale substructure claim is made.

## Frequently asked questions

### Can free molecular similarity search software handle millions of molecules without an account?

mossflux can. The [deploy docs](https://mossflux.com/docs/deploy) add that it holds the index in memory, about 2.5 KB per molecule, and doesn't save it to disk.

### Will it match stereoisomers, salts or tautomers?

No. mossflux parses chirality and ignores it, so stereoisomers match as the same structure, and it has no salt stripping or tautomer handling.

### Can an AI agent run the search?

It can, through MCP tools such as `similarity_search` and `substructure_search`, documented in the [mossflux API reference](https://mossflux.com/docs/api). Connect over HTTP at `/mcp` or over stdio with `mossflux mcp`. REST and gRPC run on the same engine.

## Run free molecular similarity search software on your own library

The [mossflux CLI docs](https://mossflux.com/docs/cli) say to install mossflux from source, because there are no prebuilt binaries. It needs Rust 1.95 or later:

```sh
RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli
```

Run `mossflux search` on an FPS file and `mossflux substruct` on a SMILES file, or try the [ChEMBL 37 demo](https://mossflux.com/#demo) first.

Compare the hit lists with a brute-force scan of the same file; the rows should match. The steps for that check are in [how to verify the exact similarity search guarantee](https://mossflux.com/blog/exact-similarity-search-guarantee).

[Run it on your library](https://mossflux.com/#get) with this free molecular similarity search software.

## Sources

[mossflux · exact similarity search at billions of molecules…](https://mossflux.com) · [mossflux design](https://mossflux.com/docs/design) · [Molecular similarity search Online | ProteinIQ](https://proteiniq.io/app/molecular-similarity-search) · [mossflux deploy docs](https://mossflux.com/docs/deploy) · [mossflux docs: get started](https://mossflux.com/docs/) · [mossflux demo](https://mossflux.com/#demo) · [Check an open source molecular search license](https://mossflux.com/blog/open-source-molecular-search-license) · [mossflux benchmarks](https://mossflux.com/docs/benchmarks). Every other source is linked where the article cites it.

Facts checked on 18 December 2026 against 10 sources.
