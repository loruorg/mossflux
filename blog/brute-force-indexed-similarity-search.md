---
description: "Brute force vs indexed similarity search: a scan scores every row; an exact index returns the same hits. Learn the 5 factors that decide and test it yourself."
faq:
  - answer: Brute-force search scores every row, so it returns every true hit, and its cost grows linearly with the library. Indexed search prunes rows before scoring. An exact index prunes only on a proven bound and returns the same rows as the scan; an approximate index trades recall for speed.
    question: What is the difference between brute-force and indexed similarity search?
  - answer: A Tanimoto score of 1.0 means the two fingerprints have equal bits, and equal bits do not establish that the records are the same compound. Canonicalise salts, tautomers and stereo before ingestion, so that the standardisation happens when compounds enter the library and before any similarity score is calculated.
    question: Does a Tanimoto score of 1.0 mean the same compound?
  - answer: "You can search an existing chemfp FPS file, because mossflux loads FPS files in plain or gzip form. Fingerprints in its served databases are its own 2048-bit ECFP4-style bits, and they do not match RDKit bit for bit, so served-database bit patterns differ from RDKit's for the same molecules."
    question: Can I search an existing chemfp FPS file?
image: /blog/brute-force-indexed-similarity-search/featured-3b67899a6825.webp
image_alt: Illustration for Brute force or indexed similarity search?
publishDate: "2026-12-14"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/brute-force-indexed-similarity-search#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q17126276\",\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q608751\",\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]}],\"datePublished\":\"2026-12-14\",\"description\":\"Brute force vs indexed similarity search: a scan scores every row; an exact index returns the same hits. Learn the 5 factors that decide and test it yourself.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Brute-force search scores every row, so it returns every true hit, and its cost grows linearly with the library. Indexed search prunes rows before scoring. An exact index prunes only on a proven bound and returns the same rows as the scan; an approximate index trades recall for speed.\"},\"name\":\"What is the difference between brute-force and indexed similarity search?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A Tanimoto score of 1.0 means the two fingerprints have equal bits, and equal bits do not establish that the records are the same compound. Canonicalise salts, tautomers and stereo before ingestion, so that the standardisation happens when compounds enter the library and before any similarity score is calculated.\"},\"name\":\"Does a Tanimoto score of 1.0 mean the same compound?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can search an existing chemfp FPS file, because mossflux loads FPS files in plain or gzip form. Fingerprints in its served databases are its own 2048-bit ECFP4-style bits, and they do not match RDKit bit for bit, so served-database bit patterns differ from RDKit's for the same molecules.\"},\"name\":\"Can I search an existing chemfp FPS file?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q124785393\",\"@type\":\"Thing\",\"description\":\"graph-based vector index and algorithm for approximate nearest neighbor search, organised in several layers\",\"name\":\"Hierarchical navigable small world\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hierarchical_navigable_small_world\",\"https://www.wikidata.org/wiki/Q124785393\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q580427\",\"@type\":\"Thing\",\"description\":\"data structure for database query optimization at the expense of write and storage to maintain the index structure\",\"name\":\"Database index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Database_index\",\"https://www.wikidata.org/wiki/Q580427\",\"https://www.google.com/search?kgmid=/m/05q990\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q847073\",\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q850362\",\"@type\":\"Thing\",\"description\":\"computer problem-solving technique\",\"name\":\"Brute-force search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Brute-force_search\",\"https://www.wikidata.org/wiki/Q850362\",\"https://www.google.com/search?kgmid=/m/0q09r\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2393193\",\"@type\":\"Thing\",\"description\":\"estimate of time taken for running an algorithm\",\"name\":\"Time complexity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Time_complexity\",\"https://www.wikidata.org/wiki/Q2393193\",\"https://www.google.com/search?kgmid=/m/0c4gy\"]}],\"name\":\"Brute force or indexed similarity search?\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/fnxHA4Cj4Ubv_R-XwDCzfrcWBnjaKP2y.webp\"},\"url\":\"https://mossflux.com/blog/brute-force-indexed-similarity-search\"},{\"@id\":\"https://mossflux.com/blog/brute-force-indexed-similarity-search#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q17126276\"},{\"@id\":\"https://www.wikidata.org/wiki/Q608751\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Brute-Force Search: Exact Nearest Neighbor Retrieval\",\"url\":\"https://inferensys.com/glossary/semantic-search-and-entity-recognition/approximate-nearest-neighbor-search/brute-force-search\"},{\"@type\":\"CreativeWork\",\"name\":\"Correctness · mossflux docs\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"Efficient and robust approximate nearest neighbor search using Hierarchical Navigable Small World graphs\",\"url\":\"https://arxiv.org/abs/1603.09320\"},{\"@type\":\"CreativeWork\",\"name\":\"Design · mossflux docs\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"Deploy · mossflux docs\",\"url\":\"https://mossflux.com/docs/deploy\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux docs\",\"url\":\"https://mossflux.com/docs/\"},{\"@type\":\"CreativeWork\",\"name\":\"Bounds and Algorithms for Fast Exact Searches of Chemical Fingerprints in Linear and Sublinear Time\",\"url\":\"https://pubs.acs.org/doi/10.1021/ci600358f\"},{\"@type\":\"CreativeWork\",\"name\":\"Efficient Search in Graph Edit Distance: Metric Search Trees vs. Brute Force Verification\",\"url\":\"https://arxiv.org/pdf/2405.17434\"},{\"@type\":\"CreativeWork\",\"name\":\"API · mossflux docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"Benchmarks · mossflux docs\",\"url\":\"https://mossflux.com/docs/benchmarks\"},{\"@type\":\"CreativeWork\",\"name\":\"CLI · mossflux docs\",\"url\":\"https://mossflux.com/docs/cli\"}],\"dateModified\":\"2026-12-14\",\"datePublished\":\"2026-12-14\",\"description\":\"Brute force vs indexed similarity search: a scan scores every row; an exact index returns the same hits. Learn the 5 factors that decide and test it yourself.\",\"headline\":\"Brute force or indexed similarity search?\",\"image\":\"https://api.birchseek.com/m/fnxHA4Cj4Ubv_R-XwDCzfrcWBnjaKP2y.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/brute-force-indexed-similarity-search#webpage\"},\"keywords\":[\"brute force vs indexed similarity search\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/brute-force-indexed-similarity-search#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q124785393\"},{\"@id\":\"https://www.wikidata.org/wiki/Q580427\"},{\"@id\":\"https://www.wikidata.org/wiki/Q847073\"},{\"@id\":\"https://www.wikidata.org/wiki/Q850362\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2393193\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":1295},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\",\"https://www.google.com/search?kgmid=/m/047gplc\"]},{\"@type\":\"Thing\",\"description\":\"numerical programming package for the Python programming language\",\"name\":\"NumPy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NumPy\",\"https://www.wikidata.org/wiki/Q197520\",\"https://www.google.com/search?kgmid=/m/021plb\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]},{\"@type\":\"Thing\",\"description\":\"oxoacid having the structure RC(=O)OH, used as a suffix in systematic name formation to denote the –C(=O)OH group including its carbon atom\",\"name\":\"Carboxylic acid\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Carboxylic_acid\",\"https://www.wikidata.org/wiki/Q134856\",\"https://www.google.com/search?kgmid=/m/01ts1\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - similarity search
  - tanimoto
  - molecular fingerprints
  - brute force search
  - exact index
  - cheminformatics
title: Brute force or indexed similarity search?
---

**In brute force vs indexed similarity search, [a brute-force scan](https://inferensys.com/glossary/semantic-search-and-entity-recognition/approximate-nearest-neighbor-search/brute-force-search) scores every row, so it has 100% recall and linear cost. An exact index prunes only on a proven bound and returns the same rows; only an approximate index trades recall for speed. Choose by library size, fingerprint width, threshold or k, memory budget and growth.**

The brute force vs indexed similarity search choice comes up when you need every analogue of aspirin, `CC(=O)Oc1ccccc1C(=O)O`, in ChEMBL 37. One option scores every row. The other builds an index first and prunes.

The choice sets your memory budget, your start-up time and whether you can trust the hit list. You'll be able to apply a decision rule to your own library and check the result.

> **Key Takeaways**
> - BitBound rounds its rational bound down, so rounding can't drop a true hit ([design docs](https://mossflux.com/docs/design)).
> - ChEMBL 37 in mossflux takes a 5.1 GB index, about 2.5 KB of RAM per molecule, built at start ([deploy docs](https://mossflux.com/docs/deploy)).
> - The brute-force scan is the oracle; the RDKit substructure differential agrees on 114 of 114 queries ([correctness docs](https://mossflux.com/docs/correctness)).
> - HNSW is an approximate graph method, so it isn't an exact index ([Malkov and Yashunin](https://arxiv.org/abs/1603.09320)).

## Brute force vs indexed similarity search: which do you need?

A brute-force scan suits a few queries, a low threshold, a tight memory budget or a check on an index; an exact index suits a service that answers many queries against a library that fits in RAM.

![Illustration for Brute force vs indexed similarity search: which do you need?](/blog/brute-force-indexed-similarity-search/image-1-cbac540f366d.webp)

No source gives a single crossover row count, so the choice turns on five conditions.

| Condition | Brute-force scan | Exact index |
| --- | --- | --- |
| Dataset size | Work grows with every row | Skips rows it can bound |
| Fingerprint width | Any width | Any width, or folded |
| Threshold or k | Same work at any value | Saves most at a high threshold |
| Memory budget | Fingerprints only | Index held in RAM |
| Static or growing library | No build, always current | Segments appended in memory |

[Inferensys](https://inferensys.com/glossary/semantic-search-and-entity-recognition/approximate-nearest-neighbor-search/brute-force-search) describes the general method as one that "computes the distance between a query vector and every database vector, guaranteeing perfect recall at the cost of linear time complexity."

That guarantee makes the scan the reference for any other search. [mossflux's docs](https://mossflux.com/docs/) state the standard an index must meet: every answer is exactly what a brute-force scan returns.

That's the dividing line: an exact index meets that standard. It stores fingerprints sorted by popcount and rejects rows only on a proven bound, so no true hit is dropped.

The trade-off comes down to two points:

- The scan needs no extra memory and no build.
- The index pays off when queries are many, the threshold is high and the library fits in RAM.

A growing library doesn't force a rebuild. New rows are appended in segments in memory, with no change to any answer.

## Is indexed similarity search always approximate?

Indexed similarity search is approximate only when the index gives up recall: an exact index prunes only rows that a proven bound rules out, so it returns the same hits as a brute-force scan, with no false negatives and no false positives.

For Tanimoto search, BitBound pruning on popcount is exact. HNSW, by contrast, is a hierarchical proximity-graph method and approximate, according to [Malkov and Yashunin](https://arxiv.org/abs/1603.09320).

The bound comes from [Swamidass and Baldi's 2007 paper on fast exact fingerprint searches](https://pubs.acs.org/doi/10.1021/ci600358f). For a query with popcount a and a threshold t, a row with popcount b can reach Tanimoto >= t only if min(a,b)/max(a,b) >= t.

The shared bits can't exceed the smaller count, and the union can't be smaller than the larger count.

Assume the aspirin query has a = 40 set bits and t = 0.8. The bound then gives two limits:

- Smaller rows need b/40 >= 0.8, so b >= 32.
- Larger rows need 40/b >= 0.8, so b <= 50.

Only popcounts 32 to 50 survive. In a popcount-sorted arena that window is one contiguous slice, and mossflux scores only that slice.

The [design page](https://mossflux.com/docs/design) describes the rational bound, rounded down, so floating-point rounding can't drop a true hit.

A REST request for that query sets the threshold and names the database registered with the `--db NAME=PATH` flag. The name `chembl` is assumed.

```json
POST /v1/similarity
{
  "smiles": "CC(=O)Oc1ccccc1C(=O)O",
  "threshold": 0.8,
  "limit": 10,
  "db": "chembl"
}
```

In kNN mode, ties go to the lower popcount, then the earlier row, so the order is fixed.

Substructure search uses the same filter-then-verify idea.

If a deadline passes, the [mossflux API](https://mossflux.com/docs/api) returns an error, never a partial list. A [2024 arXiv report](https://arxiv.org/pdf/2405.17434) studies the same filter-plus-verification pattern for graph search.

## What does an exact index cost, and how is it checked?

An exact index costs RAM and start-up time, and it is checked by comparing its answers with a brute-force scan.

The [mossflux deploy docs](https://mossflux.com/docs/deploy) give the sizing for ChEMBL 37 (2,896,304 molecules): the build takes 33 to 41 s, the index takes 5.1 GB, and each molecule needs about 2.5 KB of RAM.

Two limits apply:

- The index is built in memory at start and isn't saved to disk, so every start rebuilds it.
- Incremental append works in memory only.

The oracle is a file, `brute.rs`. Every fast path is checked against this brute-force scan, and the RDKit differential for substructure search agrees on 114 of 114 queries.

Every speed figure on the [benchmarks page](https://mossflux.com/docs/benchmarks) comes with its conditions. On Arthor's ISA class (AVX2 `znver3` build, synthetic 50M 256-bit rows), mossflux runs 0.93 to 1.45 billion molecules a second per thread.

Arthor's own published figure is 0.9 to 1.2 per thread. No aggregate win over Arthor's 96-thread figure is claimed.

Against FPSim2, mossflux is 2.64x to 2.77x faster. That run used an AMD EPYC 9645 VM, 256-bit Morgan r=2, ChEMBL 37 (2.9M molecules), 1 mossflux thread against 1 FPSim2 worker, search only, median of 11.

The timings were taken before the 2026-10-03 hardening pass and were not re-measured on the new code. The exactness gates pass on it. No billion-scale substructure claim is made.

To see exact search on ChEMBL 37 before installing anything, [try the demo](https://mossflux.com/#demo).

## Frequently asked questions

### What is the difference between brute-force and indexed similarity search?

[Brute-force search](https://inferensys.com/glossary/semantic-search-and-entity-recognition/approximate-nearest-neighbor-search/brute-force-search) scores every row, so it returns every true hit, and its cost grows linearly with the library. Indexed search prunes rows before scoring: an exact index prunes only on a proven bound and returns the same rows as the scan, while an approximate index trades recall for speed.

### Does a Tanimoto score of 1.0 mean the same compound?

The [mossflux API docs](https://mossflux.com/docs/api) say a score of 1.0 means equal bits, not the same compound.

### Can I search an existing chemfp FPS file?

The [mossflux CLI](https://mossflux.com/docs/cli) loads FPS files, plain or gzip. Its served-database fingerprints are its own 2048-bit ECFP4-style bits and don't match RDKit bit for bit.

## Run an exact similarity search on your own library

Settle brute force vs indexed similarity search on your own data. Write down your library's row count, fingerprint width, threshold or k, memory budget and growth, then match them against the five conditions.

Next, install mossflux, load your FPS file, and compare its hits with a brute-force scan of the same file. Every result matches a brute-force scan, as the [mossflux docs](https://mossflux.com/docs/) state, so any difference is a bug.

```sh
RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli
```

mossflux is free and open source under MIT OR Apache-2.0. The docs also cover loading and searching. [Run it on your library](https://mossflux.com/#get).

## Sources

[Brute-Force Search: Exact Nearest Neighbor Retrieval](https://inferensys.com/glossary/semantic-search-and-entity-recognition/approximate-nearest-neighbor-search/brute-force-search) · [Design · mossflux docs](https://mossflux.com/docs/design) · [Deploy · mossflux docs](https://mossflux.com/docs/deploy) · [Correctness · mossflux docs](https://mossflux.com/docs/correctness) · [Efficient and robust approximate nearest neighbor search…](https://arxiv.org/abs/1603.09320) · [mossflux docs](https://mossflux.com/docs/) · [API · mossflux docs](https://mossflux.com/docs/api) · [Benchmarks · mossflux docs](https://mossflux.com/docs/benchmarks). Every other source is linked where the article cites it.
