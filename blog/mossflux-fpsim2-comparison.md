---
description: How does the mossflux FPSim2 comparison come out? mossflux searches 256-bit fingerprints 2.64x to 2.77x faster, 1 thread each. Learn the limits and rerun it.
faq:
  - answer: Mossflux is 2.64x to 2.77x faster than FPSim2 for similarity thresholds t = 0.70 to 0.90. The test used 256-bit Morgan r=2 fingerprints on ChEMBL 37 (2.9M molecules), on an AMD EPYC 9645 VM, with 1 mossflux thread against 1 FPSim2 worker, search only, median of 11. The query sets differ between tools.
    question: How much faster is mossflux than FPSim2?
  - answer: "Mossflux is not guaranteed to return the same hits as FPSim2. The benchmark has no cross-tool hit-set equality gate. Each tool is checked against its own reference, and mossflux's fingerprints are not bit-identical to RDKit's. The query sets used for the two tools also differ."
    question: Does mossflux return the same hits as FPSim2?
  - answer: You can reach mossflux from Python through its REST API, because it ships no Python package and the API works from any HTTP client. Start the server with mossflux serve, then POST a SMILES string and a threshold to the /v1/similarity endpoint.
    question: Can I use mossflux from Python?
  - answer: Mossflux does not keep its index on disk. It builds the index in memory at every start and does not save it to disk afterward. For ChEMBL 37, which contains 2.9M molecules, the index takes 5.1 GB, and it is rebuilt each time the program starts.
    question: Does mossflux keep its index on disk?
  - answer: "Mossflux is compared with Arthor only per thread on Arthor's ISA class, and no aggregate speed claim is made. On an AVX2 znver3 build with synthetic 50M 256-bit rows, mossflux reaches 0.93 to 1.45 billion molecules a second per thread, against Arthor's published 0.9 to 1.2."
    question: Is mossflux faster than Arthor?
image: /blog/mossflux-fpsim2-comparison/featured-000437271782.webp
image_alt: "Illustration for Mossflux FPSim2 comparison: Speed and limits"
publishDate: "2026-12-30"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/mossflux-fpsim2-comparison#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\",\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q33083031\",\"@type\":\"Thing\",\"description\":\"server processor line by Advanced Micro Devices\",\"name\":\"Epyc\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Epyc\",\"https://www.wikidata.org/wiki/Q33083031\",\"https://www.google.com/search?kgmid=/g/11dy_kks3x\"]}],\"dateModified\":\"2026-12-30\",\"datePublished\":\"2026-12-30\",\"description\":\"How does the mossflux FPSim2 comparison come out? mossflux searches 256-bit fingerprints 2.64x to 2.77x faster, 1 thread each. Learn the limits and rerun it.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Mossflux is 2.64x to 2.77x faster than FPSim2 for similarity thresholds t = 0.70 to 0.90. The test used 256-bit Morgan r=2 fingerprints on ChEMBL 37 (2.9M molecules), on an AMD EPYC 9645 VM, with 1 mossflux thread against 1 FPSim2 worker, search only, median of 11. The query sets differ between tools.\"},\"name\":\"How much faster is mossflux than FPSim2?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Mossflux is not guaranteed to return the same hits as FPSim2. The benchmark has no cross-tool hit-set equality gate. Each tool is checked against its own reference, and mossflux's fingerprints are not bit-identical to RDKit's. The query sets used for the two tools also differ.\"},\"name\":\"Does mossflux return the same hits as FPSim2?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can reach mossflux from Python through its REST API, because it ships no Python package and the API works from any HTTP client. Start the server with mossflux serve, then POST a SMILES string and a threshold to the /v1/similarity endpoint.\"},\"name\":\"Can I use mossflux from Python?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Mossflux does not keep its index on disk. It builds the index in memory at every start and does not save it to disk afterward. For ChEMBL 37, which contains 2.9M molecules, the index takes 5.1 GB, and it is rebuilt each time the program starts.\"},\"name\":\"Does mossflux keep its index on disk?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Mossflux is compared with Arthor only per thread on Arthor's ISA class, and no aggregate speed claim is made. On an AVX2 znver3 build with synthetic 50M 256-bit rows, mossflux reaches 0.93 to 1.45 billion molecules a second per thread, against Arthor's published 0.9 to 1.2.\"},\"name\":\"Is mossflux faster than Arthor?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q7544680\",\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q5645805\",\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q26356541\",\"@type\":\"Thing\",\"description\":\"cross-platform binary RPC protocol\",\"name\":\"GRPC\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GRPC\",\"https://www.wikidata.org/wiki/Q26356541\",\"https://www.google.com/search?kgmid=/g/11cp5mklv8\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\",\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q749568\",\"@type\":\"Thing\",\"description\":\"architectural style for distributed hypermedia systems\",\"name\":\"REST\",\"sameAs\":[\"https://en.wikipedia.org/wiki/REST\",\"https://www.wikidata.org/wiki/Q749568\",\"https://www.google.com/search?kgmid=/m/03nsxd\"]}],\"name\":\"mossflux and FPSim2 speed test: result and limits\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/GYC9m1mmqrxrWXC1HG8476vOkHPe2tgU.webp\"},\"url\":\"https://mossflux.com/blog/mossflux-fpsim2-comparison\"},{\"@id\":\"https://mossflux.com/blog/mossflux-fpsim2-comparison#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"},{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\"},{\"@id\":\"https://www.wikidata.org/wiki/Q33083031\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com/\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux/docs/benchmarks.md at main · loruorg/mossflux · GitHub\",\"url\":\"https://github.com/loruorg/mossflux/blob/main/docs/benchmarks.md\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux deploy docs\",\"url\":\"https://mossflux.com/docs/deploy\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux changelog\",\"url\":\"https://mossflux.com/docs/changelog\"},{\"@type\":\"CreativeWork\",\"name\":\"Design · mossflux docs\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"Benchmarks · mossflux docs\",\"url\":\"https://mossflux.com/docs/benchmarks\"},{\"@type\":\"CreativeWork\",\"name\":\"API · mossflux docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"CLI · mossflux docs\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"Correctness · mossflux docs\",\"url\":\"https://mossflux.com/docs/correctness\"}],\"dateModified\":\"2026-12-30\",\"datePublished\":\"2026-12-30\",\"description\":\"How does the mossflux FPSim2 comparison come out? mossflux searches 256-bit fingerprints 2.64x to 2.77x faster, 1 thread each. Learn the limits and rerun it.\",\"headline\":\"mossflux and FPSim2 speed test: result and limits\",\"image\":\"https://api.birchseek.com/m/GYC9m1mmqrxrWXC1HG8476vOkHPe2tgU.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/mossflux-fpsim2-comparison#webpage\"},\"keywords\":[\"mossflux fpsim2 comparison\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/mossflux-fpsim2-comparison#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q7544680\"},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q5645805\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q26356541\"},{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\"},{\"@id\":\"https://www.wikidata.org/wiki/Q749568\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":2279},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"type of molecular fingerprint\",\"name\":\"extended-connectivity fingerprint\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q126094665\"]},{\"@type\":\"Thing\",\"description\":\"oxoacid having the structure RC(=O)OH, used as a suffix in systematic name formation to denote the –C(=O)OH group including its carbon atom\",\"name\":\"Carboxylic acid\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Carboxylic_acid\",\"https://www.wikidata.org/wiki/Q134856\",\"https://www.google.com/search?kgmid=/m/01ts1\"]},{\"@type\":\"Thing\",\"description\":\"academic discipline in cheminformatics\",\"name\":\"Virtual screening\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Virtual_screening\",\"https://www.wikidata.org/wiki/Q4112105\",\"https://www.google.com/search?kgmid=/m/025tl5f\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - mossflux
  - fpsim2
  - tanimoto similarity
  - chemical fingerprints
  - benchmarks
  - chembl
title: "mossflux and FPSim2 speed test: result and limits"
---

**The [mossflux FPSim2 comparison](https://mossflux.com/) gives 2.64x to 2.77x faster search for mossflux at t = 0.70 to 0.90 (256-bit Morgan r=2, ChEMBL 37 with 2.9M molecules, AMD EPYC 9645 VM, 1 mossflux thread against 1 FPSim2 worker, search only, median of 11). [Both tools are exact](https://github.com/loruorg/mossflux/blob/main/docs/benchmarks.md), so the ratio compares like with like. Timings predate the 2026-10-03 hardening pass.**

A speed ratio quoted without its conditions can't be checked or reused. The 2.64x to 2.77x figure comes with all of its conditions, and those conditions decide where it applies.

The timed job is a threshold search: find every molecule in ChEMBL 37 with Tanimoto similarity of at least 0.70 to a query such as aspirin, `CC(=O)Oc1ccccc1C(=O)O`. With the conditions laid out, you can read the ratio correctly, see what it leaves out, and reproduce it on your own machine.

> **Key Takeaways**
> - The ratio holds for 256-bit fingerprints, one thread each and search time only; other widths and thresholds need their own run.
> - Each tool is checked against its own reference, and no gate compares the two tools' hits.
> - Against Arthor, mossflux makes only a per-thread comparison and claims no aggregate win.
> - mossflux has no Python package; Python code reaches it through the REST API.

## Why does exact search make a speed ratio meaningful?

Exact search makes a speed ratio meaningful because both timings then cover the same job: every molecule at or above the threshold, the same rows a brute-force scan returns.

![Illustration for Why does exact search make a speed ratio meaningful?](/blog/mossflux-fpsim2-comparison/image-1-e6eece3cca67.webp)

Exact has three parts. There are no false negatives, so every true hit appears. There are no false positives, so nothing below the threshold appears. The list equals what a brute-force scan returns after scoring every molecule in the library against the query.

A tool that skips molecules finishes sooner because it does less work. Setting its time against an exact tool's time compares two different jobs.

mossflux enforces its side of the comparison with a gate. The [mossflux benchmarks page](https://github.com/loruorg/mossflux/blob/main/docs/benchmarks.md) states: "All runs are exact: each fast path is checked against a brute-force or f64 reference on every query of the run, and the run fails on any difference."

A single query that differs from the reference fails the whole run. The [correctness page](https://mossflux.com/docs/correctness) defines exact for mossflux and lists the tests behind it.

## mossflux FPSim2 comparison: how much faster is it at 256 bits?

[mossflux searches 256-bit fingerprints](https://mossflux.com/) 2.64x to 2.77x faster than FPSim2 when one mossflux thread is timed against one FPSim2 worker on an AMD EPYC 9645 VM.

The data is ChEMBL 37 (2.9M molecules), fingerprinted as 256-bit Morgan r=2. The timing covers search only, as the median of 11 runs, at thresholds t = 0.70 to 0.90.

| Condition | mossflux | FPSim2 |
| --- | --- | --- |
| Parallelism | 1 thread | 1 worker |
| Timed | search only | search only |
| Fingerprint | 256-bit Morgan r=2 | 256-bit Morgan r=2 |
| Data | ChEMBL 37, 2.9M | ChEMBL 37, 2.9M |
| Ratio, t = 0.70 to 0.90 | 2.64x to 2.77x faster | reference |

The mossflux home page rounds the same result to "2.6 to 2.8 times faster". The [mossflux benchmarks page](https://mossflux.com/) gives the per-threshold rows, with the machine, data and method of each run.

The release measured is mossflux 0.1.0, the initial release, according to the [mossflux changelog](https://github.com/loruorg/mossflux/blob/main/CHANGELOG.md).

### Two ChEMBL 37 counts

Both counts describe ChEMBL 37, released under CC BY-SA 3.0. The [GitHub benchmark page](https://github.com/loruorg/mossflux/blob/main/docs/benchmarks.md) counts 2,897,819 compounds. The server loads 2,896,304 molecules when it builds its index, according to the [deploy docs](https://mossflux.com/docs/deploy).

The 2.64x to 2.77x ratio was measured on the benchmark page's 2,897,819 compounds. Use the server's count when you size memory for a deployment.

## Why does the speed gap change with width and threshold?

The speed gap between tools changes with fingerprint width and threshold because a wide linear scan is limited by how fast memory delivers bytes, while pruning and the inverted bitmap reduce how many bytes get read.

On the EPYC machine, the 2048-bit linear scan is bandwidth-bound. The [mossflux benchmark tables](https://mossflux.com/docs/benchmarks) put its cost at 7.58 ns per Tanimoto, moving 33.8 GB/s against a 34.3 GB/s ceiling.

With the scan already at the memory limit, faster arithmetic can't shorten it. Reading fewer bytes can.

mossflux reads fewer bytes in two ways. BitBound pruning works over a popcount-sorted arena, so molecules are grouped by the number of set bits. A higher threshold narrows the range of groups that can still reach it, and the rest are skipped.

The second way is the inverted bitmap index. The [design page](https://mossflux.com/docs/design) describes the arena, BitBound and the inverted bitmap.

The published 2048-bit timings at t = 0.7, with 1 thread on the EPYC machine, are:

| Method | Time |
|---|---|
| mossflux linear scan | 14.29 ms |
| mossflux inverted bitmap | 2.37 ms |

Both rows come from the same run and return the same rows as a brute-force scan. Compare them only with each other: a tool timed in a separate run belongs to a different experiment.

Width also changes the arithmetic. A 256-bit fingerprint is 32 bytes, an eighth of the 256 bytes at 2048 bits, so each molecule costs far less memory traffic. The benchmarks page lists bytes read per molecule at 256 bits on EPYC.

The 256-bit ratio against FPSim2 was measured at one width and one range of thresholds, and it holds only there.

## What does the mossflux FPSim2 comparison not show?

The mossflux vs FPSim2 comparison reports one speed ratio under one set of conditions, and six limits decide how far that ratio can be trusted.

1. The query sets differ. They're distribution-matched, not identical, so the two tools didn't search the same query molecules.
2. No gate checks hit-set equality across tools. [Each tool is checked against its own reference](https://github.com/loruorg/mossflux/blob/main/docs/benchmarks.md), and mossflux's fingerprints are not bit-identical to RDKit's.
3. The timings were taken before the 2026-10-03 hardening pass and were not re-measured on the new code. The exactness gates pass on it.
4. Only search time is measured, with one thread each. Load time and build time are excluded, and the run sets 1 mossflux thread against 1 FPSim2 worker, so multi-core scaling needs a separate measurement.
5. Arthor is compared per thread only. On Arthor's ISA class (AVX2 `znver3` build, synthetic 50M 256-bit rows), mossflux measured 0.93 to 1.45 billion molecules a second per thread. Arthor's published figure is 0.9 to 1.2 per thread, as the [benchmarks page](https://mossflux.com/docs/benchmarks) states. No aggregate win over Arthor's 96-thread figure is claimed.
6. Substructure search is outside the comparison. It covers similarity search at 256 bits and says nothing about SMARTS queries.

## How do you reproduce the 256-bit ratio yourself?

The 256-bit ratio can be reproduced by building mossflux from source, running `mossflux bench` with `--fold 256 --inverted`, and running FPSim2 beside it under the same conditions.

1. Install from source on the machine that will run the benchmark. The [mossflux CLI page](https://mossflux.com/docs/cli) lists every subcommand.

```sh
RUSTFLAGS="-C target-cpu=native" cargo install mossflux-cli
```

2. Open the Reproduce section of the [benchmarks page](https://mossflux.com/docs/benchmarks), which gives the machine, data and method of each run. Copy every argument other than `--fold 256 --inverted` from it, because a flag or file name typed from memory can silently change the run.
3. Run a single search first. `mossflux search` runs similarity over an FPS file (chemfp FPS format, plain or gzip). One query confirms the file loads and returns hits before you spend time on a full benchmark.
4. Add `--fold 256 --inverted` to the `mossflux bench` line from the Reproduce section.
5. Read the result. Each fast path is checked against a brute-force or f64 reference on every query, and any difference fails the run, so a run that finishes has passed the exactness gate.
6. Run the FPSim2 side with FPSim2's own tooling and 1 worker, set as the Reproduce section describes. Divide the FPSim2 time by the mossflux time at the same threshold.

### A worked example

This is the 256-bit line of the Reproduce section, over the 2048-bit fingerprints that ChEMBL publishes:

```sh
mossflux bench --fps data/chembl_37.fps.gz --fold 256 \
  --threshold 0.85 --queries 1000 --repeat 11 --threads 1 --inverted
```

The `--fold 256` flag folds 2048-bit fingerprints down to 256 bits. The `--inverted` flag uses the inverted bitmap index.

The published timings were measured on the EPYC VM, so don't expect your ratio to match the published one.

## mossflux FPSim2 comparison: which tool do you need?

The choice turns on interface: [mossflux is one binary](https://mossflux.com/docs/cli) with a CLI and a server, and it has no Python package.

| Criterion | mossflux | FPSim2 |
| --- | --- | --- |
| Purpose | Exact Tanimoto and SMARTS search | not stated |
| Fingerprint width | 256 bits in the comparison | 256 bits in the comparison |
| Thread model | Threaded, rates quoted per thread | not stated |
| Interface | One binary: CLI, REST, gRPC, MCP | not stated |
| Index persistence | In memory, rebuilt at every start | not stated |
| Fingerprint source | Its own ECFP4-style bits | not stated |

mossflux [searches molecular fingerprints](https://mossflux.com/docs/api) by Tanimoto similarity and SMARTS substructure, and the server answers the same searches over REST, MCP and gRPC.

The mossflux server computes its own ECFP4-style fingerprints from SMILES, and those bits don't match RDKit or other toolkits bit for bit.

It installs with `cargo install mossflux-cli`. The page [mossflux vs FPSim2](https://mossflux.com/compare/fpsim2) lists the features and limits of both.

`score == 1.0` means equal bits, not the same compound.

mossflux fits a service behind an API or an agent, where every result must match a brute-force scan.

## What does mossflux add beyond fingerprint speed?

mossflux adds a server that runs exact similarity and substructure search behind one API. `mossflux serve` puts REST (JSON), gRPC and MCP over one engine, so the three transports cannot disagree.

The [API reference](https://mossflux.com/docs/api) lists the endpoints, fields and limits. Each request is capped at 10,000 hits, and 4 searches run concurrently by default.

A similarity query is just a SMILES, because the server computes its own 2048-bit ECFP4-style fingerprints. This request asks for aspirin at threshold 0.7, where `db` is the name you gave with `--db NAME=PATH`:

```sh
curl -X POST http://localhost:8080/v1/similarity \
  -H 'Content-Type: application/json' \
  -d '{"smiles":"CC(=O)Oc1ccccc1C(=O)O","threshold":0.7,"limit":10,"db":"chembl"}'
```

`GET /ready` returns 503 until every database is loaded, so poll it before sending the request.

The index is built in memory at start and isn't saved to disk. For ChEMBL 37 (2,896,304 molecules), the build takes 33 to 41 s, the index is 5.1 GB, and each molecule needs about 2.5 KB of RAM. The [deploy guide](https://mossflux.com/docs/deploy) covers sizing.

Substructure search takes SMARTS, such as the sulfonamide `S(=O)(=O)N`. A query passes through parse, perceive, path screen, census and VF2 verify, as the [design page](https://mossflux.com/docs/design) sets out.

Subgraph matching is NP-complete, so a deadline applies: 10 s by default, 60 s at most. Past it the answer is an error, never a partial list. In the [RDKit differential](https://mossflux.com/docs/correctness), 114 of 114 queries agree.

On a 17-query battery over 2M ChEMBL rows (8 threads, EPYC 9645 VM, median of 3), the [substructure benchmarks](https://mossflux.com/docs/benchmarks) show a rate from 5.2 to 160 million molecules a second per thread. The timings were taken before the 2026-10-03 hardening pass. No billion-scale substructure claim is made.

To run both searches on real data, [try the demo](https://mossflux.com/): ChEMBL 37 (CC BY-SA 3.0) on one small 4-thread server.

## Frequently asked questions

### How much faster is mossflux than FPSim2?

At 256-bit Morgan r=2 on ChEMBL 37 (2.9M molecules), on an AMD EPYC 9645 VM, with 1 mossflux thread against 1 FPSim2 worker, search only, median of 11, mossflux is 2.64x to 2.77x faster for t = 0.70 to 0.90. The query sets differ and there is no cross-tool hit-set equality gate.

### Does mossflux return the same hits as FPSim2?

The benchmark has no cross-tool hit-set equality gate. Each tool is checked against its own reference, and mossflux's fingerprints are not bit-identical to RDKit's.

### Can I use mossflux from Python?

mossflux has no Python package, but the REST API works from any HTTP client. Start `mossflux serve`, then POST a SMILES and a threshold to `/v1/similarity`.

### Does mossflux keep its index on disk?

mossflux builds its index in memory at every start and doesn't save it to disk. For ChEMBL 37 the index takes 5.1 GB.

### Is mossflux faster than Arthor?

Only a per-thread comparison on Arthor's ISA class is made, with no aggregate claim. On an AVX2 `znver3` build with synthetic 50M 256-bit rows, mossflux reaches 0.93 to 1.45 billion molecules a second per thread, against Arthor's published 0.9 to 1.2 (see the [benchmark tables](https://mossflux.com/docs/benchmarks)).

## Next steps after the mossflux FPSim2 comparison

Start with the conditions on the [benchmarks page](https://mossflux.com/docs/benchmarks), then send a few queries to [the demo](https://mossflux.com/) to get a feel for the API.

Next, install from source and run `mossflux bench` with `--fold 256 --inverted` on your own hardware. Your ratio against FPSim2 is the one that applies to your machine, so record its conditions with it.

Before a deployment, decide whether your workflow needs a package to import or a service to call, since mossflux provides only the service. Size RAM at about 2.5 KB per molecule.

Every mossflux result matches a brute-force scan, and a bench run fails on any difference. [Run it on your library](https://github.com/loruorg/mossflux/blob/main/docs/benchmarks.md) and check the mossflux FPSim2 comparison against your own data before you rely on it.

## Sources

[mossflux · exact similarity search at billions of molecules…](https://mossflux.com/) · [mossflux/docs/benchmarks.md at main · loruorg/mossflux ·…](https://github.com/loruorg/mossflux/blob/main/docs/benchmarks.md) · [Benchmarks · mossflux docs](https://mossflux.com/docs/benchmarks) · [mossflux changelog](https://github.com/loruorg/mossflux/blob/main/CHANGELOG.md) · [mossflux deploy docs](https://mossflux.com/docs/deploy) · [Design · mossflux docs](https://mossflux.com/docs/design) · [CLI · mossflux docs](https://mossflux.com/docs/cli) · [API · mossflux docs](https://mossflux.com/docs/api). Every other source is linked where the article cites it.

Facts checked on 18 November 2026 against 9 sources.
