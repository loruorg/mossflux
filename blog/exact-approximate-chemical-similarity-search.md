---
description: "Exact vs approximate chemical similarity search: exact returns the same hits as a brute-force scan, approximate trades some for speed. Learn to test recall."
faq:
  - answer: Exact search returns the same ordered list every time for the same query on the same database. mossflux ranks kNN results by the exact fraction and reports exact f64 scores. When molecules tie, the lower popcount wins, and if popcount also ties, the earlier row wins.
    question: Does exact search return the same list every time?
  - answer: mossflux loads FPS files, plain or gzip, and SMILES files with the extensions .smi, .smiles, .ism and .can. It also loads TSV files and ChEMBL chemreps, with gzip accepted for those too. It has no SDF, InChI or 3D input, so those formats cannot be loaded.
    question: Which file formats can mossflux load?
  - answer: "You connect an agent over MCP either through HTTP or through stdio. For Claude Code over HTTP, run claude mcp add --transport http mossflux https://api.mossflux.com/mcp. For stdio, run mossflux mcp. Both reach the same engine as REST and gRPC, so an agent and a service get identical results."
    question: How do I connect an AI agent over MCP?
  - answer: "You can use a SMILES as a substructure query because a SMILES is a valid SMARTS, so you pass it as the query directly. Atom maps and chirality in the query parse but are ignored, so the search doesn't match on stereochemistry."
    question: Can a SMILES be used as a substructure query?
image: /blog/exact-approximate-chemical-similarity-search/featured-4eab86f03c24.webp
image_alt: Illustration for Exact or approximate chemical similarity search?
publishDate: "2026-12-05"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/exact-approximate-chemical-similarity-search#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q17126276\",\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2272153\",\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]}],\"datePublished\":\"2026-12-05\",\"description\":\"Exact vs approximate chemical similarity search: exact returns the same hits as a brute-force scan, approximate trades some for speed. Learn to test recall.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Exact search returns the same ordered list every time for the same query on the same database. mossflux ranks kNN results by the exact fraction and reports exact f64 scores. When molecules tie, the lower popcount wins, and if popcount also ties, the earlier row wins.\"},\"name\":\"Does exact search return the same list every time?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mossflux loads FPS files, plain or gzip, and SMILES files with the extensions .smi, .smiles, .ism and .can. It also loads TSV files and ChEMBL chemreps, with gzip accepted for those too. It has no SDF, InChI or 3D input, so those formats cannot be loaded.\"},\"name\":\"Which file formats can mossflux load?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You connect an agent over MCP either through HTTP or through stdio. For Claude Code over HTTP, run claude mcp add --transport http mossflux https://api.mossflux.com/mcp. For stdio, run mossflux mcp. Both reach the same engine as REST and gRPC, so an agent and a service get identical results.\"},\"name\":\"How do I connect an AI agent over MCP?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can use a SMILES as a substructure query because a SMILES is a valid SMARTS, so you pass it as the query directly. Atom maps and chirality in the query parse but are ignored, so the search doesn't match on stereochemistry.\"},\"name\":\"Can a SMILES be used as a substructure query?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q608751\",\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q847073\",\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q130850909\",\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]}],\"name\":\"Exact or approximate chemical similarity search?\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/B4manmz_trJkmxe8TVbPZ_dPBlbxVQHm.webp\"},\"url\":\"https://mossflux.com/blog/exact-approximate-chemical-similarity-search\"},{\"@id\":\"https://mossflux.com/blog/exact-approximate-chemical-similarity-search#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q17126276\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2272153\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Correctness · mossflux docs\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"Design · mossflux docs\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"API · mossflux docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"Fast and Exact Similarity Search in less than a Blink of an Eye\",\"url\":\"https://arxiv.org/pdf/2411.17483\"},{\"@type\":\"CreativeWork\",\"name\":\"Design · mossflux docs\",\"url\":\"https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html\"},{\"@type\":\"CreativeWork\",\"name\":\"CLI · mossflux docs\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"Benchmarks · mossflux docs\",\"url\":\"https://mossflux.com/docs/benchmarks\"},{\"@type\":\"CreativeWork\",\"name\":\"Deploy · mossflux docs\",\"url\":\"https://mossflux.com/docs/deploy\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com/#demo\"}],\"dateModified\":\"2026-12-05\",\"datePublished\":\"2026-12-05\",\"description\":\"Exact vs approximate chemical similarity search: exact returns the same hits as a brute-force scan, approximate trades some for speed. Learn to test recall.\",\"headline\":\"Exact or approximate chemical similarity search?\",\"image\":\"https://api.birchseek.com/m/B4manmz_trJkmxe8TVbPZ_dPBlbxVQHm.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/exact-approximate-chemical-similarity-search#webpage\"},\"keywords\":[\"exact vs approximate chemical similarity search\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/exact-approximate-chemical-similarity-search#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q608751\"},{\"@id\":\"https://www.wikidata.org/wiki/Q847073\"},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q130850909\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":2398},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"numerical programming package for the Python programming language\",\"name\":\"NumPy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NumPy\",\"https://www.wikidata.org/wiki/Q197520\",\"https://www.google.com/search?kgmid=/m/021plb\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"oxoacid having the structure RC(=O)OH, used as a suffix in systematic name formation to denote the –C(=O)OH group including its carbon atom\",\"name\":\"Carboxylic acid\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Carboxylic_acid\",\"https://www.wikidata.org/wiki/Q134856\",\"https://www.google.com/search?kgmid=/m/01ts1\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - chemical similarity search
  - tanimoto coefficient
  - molecular fingerprints
  - substructure search
  - cheminformatics
  - recall
title: Exact or approximate chemical similarity search?
---

**Exact vs approximate chemical similarity search comes down to one guarantee: exact search returns the same rows as a brute-force scan, with no false negatives or false positives, while approximate search trades some true hits for speed. Exact search stays fast by pruning only on a proven popcount bound. To choose between them, measure an approximate method's recall over the full hit set against an exact scan.**

Cheminformatics engineers face this choice when they need every analogue of aspirin, `CC(=O)Oc1ccccc1C(=O)O`, in a ChEMBL-sized library. A missed hit can go unnoticed, because a shorter list shows no sign of what it left out.

The test used throughout is simple: does every result match a brute-force scan? With it, you can define exactness, find where two tools' results diverge and score an approximate method against the full hit set. It's the yardstick for exact vs approximate chemical similarity search.

> **Key Takeaways**
> - Results can differ in the fingerprint and in the search. Exact search can't repair a lossy fingerprint.
> - Canonicalise salts, tautomers and stereo before ingestion, because mossflux does none of it.
> - A substructure screen is a superset filter, so verification decides the answer; a timed-out search returns an error, never a partial list.
> - A speed figure without machine, ISA, dataset, width, threshold, threads and trials isn't a result.

## What is the difference between exact and approximate chemical similarity search?

Exact chemical similarity search returns the same rows as a brute-force scan, while approximate search examines only part of the collection or a compressed index and can miss true hits. Both can run over a fingerprint that loses information; in exact vs approximate chemical similarity search, the guarantee on the hit set is what separates them.

![Illustration for What is the difference between exact and approximate chemical similarity search?](/blog/exact-approximate-chemical-similarity-search/image-1-b9b5049d674c.webp)

| Criterion | Exact | Approximate |
| --- | --- | --- |
| Guarantee | Same rows as brute force | None on the hit set |
| Missed true hits | None | Possible |
| Speed comes from | Pruning on a proven bound | Searching less of the data |
| Quality measured by | Diff against a brute-force oracle | Recall over the full hit set |
| At a limit | Refuses, answer unchanged | Trades hits for speed |

On binary fingerprints, the Tanimoto coefficient is c / (a + b - c). Here a and b count the bits set in each fingerprint, and c counts the bits set in both.

According to its [design page](https://mossflux.com/docs/design), mossflux is exact only and has no approximate mode. The [correctness page](https://mossflux.com/docs/correctness) defines what "exact" means and the tests that prove it.

A `POST /v1/similarity` request for aspirin, `CC(=O)Oc1ccccc1C(=O)O`, carries `smiles`, `threshold`, `limit` and `db`. Replace `my_db` with your database name; the 0.7 threshold is an example value.

```json
{
  "smiles": "CC(=O)Oc1ccccc1C(=O)O",
  "threshold": 0.7,
  "limit": 10,
  "db": "my_db"
}
```

The [API page](https://mossflux.com/docs/api) lists the endpoints, their fields and the limits.

In exact vs approximate chemical similarity search, exact fits audits, analogue sweeps and any workflow where a missed hit can't go unnoticed. Approximate fits collections where a measured recall loss is acceptable in return for speed.

## How can a Tanimoto search skip fingerprints and still lose no hits?

A Tanimoto search can skip fingerprints and still lose no hits because it rejects a candidate only when a proven bound shows its score can't reach the threshold. Exact means the same rows as a brute-force scan; it doesn't require scoring every row.

The general idea is lower-bounding. The authors of the [SOFA paper on exact data-series search](https://arxiv.org/pdf/2411.17483) say that summarisation techniques reduce the dimensionality of data series.

For Euclidean distance, a summary distance that never exceeds the true distance lets you drop a candidate whose summary distance is already too large. That gives no false dismissals.

Tanimoto has a cheap bound of its own. For popcounts a and b, the shared bits c can't exceed min(a, b), and T = c / (a + b - c) grows with c. So T is at most min(a, b) / max(a, b), and at threshold t only candidates with t·a <= b <= a/t can qualify.

Sort the arena by popcount and that window becomes one contiguous range. Two binary searches find its edges, and every row outside is rejected unscored.

If a query has popcount 40 and t = 0.8, the window admits b from 32 to 50, because 0.8 × 40 = 32 and 40 / 0.8 = 50. A candidate with popcount 31 scores at most 31/40 = 0.775. One with popcount 51 scores at most 40/51, about 0.784.

Both fall under 0.8 whatever bits they hold, so skipping them loses nothing. Rows with popcounts 32 to 50 are scored exactly.

mossflux computes this window with a rational bound rounded down, so rounding can never drop a true hit, as its [design page](https://mossflux.com/docs/design) describes. A floating-point product such as t × a can land a hair above the true integer edge and push a true hit out of range.

Integer arithmetic can't make that error, and rounding down only widens the range. An extra candidate costs one score.

The inverted bitmap index returns the same rows as the linear scan, byte for byte.

## Why can two tools return different hits for the same molecule query?

Two tools return different hits for the same molecule query because results depend on two separate steps: the fingerprint that stands in for each molecule, and the search that runs over those fingerprints.

The fingerprint is a lossy summary that keeps some features of a structure and drops the rest. Its type, its width and the way the input was written all change the bits, so they change the hits.

An exact search is exact with respect to the fingerprints it is given. If one tool uses 2048 bits and another uses 256, both can be exact and still disagree, with no search error anywhere.

Folding is a lossy step: a score on the folded bits is a score for a different fingerprint.

The fingerprint algorithm changes the bits too. The [mossflux server](https://mossflux.com/docs/api) computes its own 2048-bit ECFP4-style fingerprints, and those bits don't match RDKit or other toolkits. The same SMILES can give different bits in two toolkits.

The input string matters before any bit is set. Aspirin can be written `CC(=O)Oc1ccccc1C(=O)O` or `OC(=O)c1ccccc1OC(C)=O`: one molecule, two strings. Writing every molecule in one canonical form before ingestion gives each molecule one string.

Strip salts, pick one tautomer and decide how to treat stereo before you build the database.

The search is the second place results can differ. An approximate search can drop true hits that an exact search over the same fingerprints would return, so compare two tools by checking the fingerprint first and the search second.

Two different molecules can share a fingerprint, especially after folding.

## How does a SMARTS substructure search find every match, and why does it need a deadline?

A SMARTS substructure search finds every match by running a screen that can only over-include, then verifying each survivor with graph matching. It needs a deadline because that verification can take exponential time.

The [Daylight SMARTS theory manual](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) defines the query syntax, and a SMILES is also a valid SMARTS.

The [path screen](https://mossflux.com/docs/design) is a superset filter. It never drops a true match, so it can keep false positives, and verification removes them.

Census has 32 count classes, and the exact classes answer without calling the matcher.

Recursive `$(...)` (depth 10), `v<n>`, `X<n>`, `D` and `H` are supported. Atom maps and chirality parse and are ignored.

The [correctness page](https://mossflux.com/docs/correctness) reports that the engine was checked against a brute-force oracle (`brute.rs`) and against RDKit, where 114 of 114 queries agree.

The [mossflux CLI docs](https://mossflux.com/docs/cli) state that subgraph matching is NP-complete, so a short query can take exponential time. A search cut off early would miss hits, so past the deadline the answer is an error, never a partial list.

On the shell, `mossflux substruct` takes a `--timeout` flag. Over REST, a substructure request sets its deadline with `timeout_ms`, as in this query for `S(=O)(=O)N`:

```json
{"smarts": "S(=O)(=O)N", "limit": 10, "offset": 0, "timeout_ms": 5000}
```

If the search doesn't finish before the deadline, the response is an error, never a partial list.

## Exact vs approximate chemical similarity search: when is approximate justified?

Approximate chemical similarity search is justified only when the exact path fails a stated budget and the measured recall over the full hit set is acceptable.

| Condition you measured | Decision |
| --- | --- |
| Index fits in memory and the exact scan meets your latency target | Exact |
| Index is larger than memory on your hardware | Approximate, if recall is acceptable |
| Exact scan misses your latency target at your width and hardware | Approximate, if recall is acceptable |
| Measured recall over the full hit set is below your bar | Exact |
| Every hit must be accounted for | Exact |

State the budget with its conditions: dataset size, fingerprint width, threshold, hardware and thread count. No dataset size works as a universal cutoff, so a claim that exact search is too slow needs those conditions beside it.

Use an exact scan as the oracle. Run it on a sample of queries, then score the approximate method against it: recall is the number of approximate hits that are also exact hits, divided by the number of exact hits.

Report recall per query and across many queries, with the threshold, k, width and dataset named. Top-1 accuracy hides misses: the top hit can be correct on every query while true hits further down the list are gone.

When you read a published evaluation of approximate or hashing search on chemical fingerprints, quote its recall only with the conditions it states. The mossflux [correctness page](https://mossflux.com/docs/correctness) describes the checks against a brute-force scan.

Exact search fits teams searching up to million-molecule libraries who must show no hit was missed, and AI agents that need repeatable answers.

Approximate search fits teams whose index no longer fits in memory, or whose measured latency misses its target, and whose recall over the full hit set clears their bar.

## Which conditions sit behind each speed figure?

Each mossflux speed figure holds only under the conditions listed for it, and a multiplier with no machine, dataset or thread count isn't a result.

Against FPSim2 at 256 bits, mossflux is 2.64x to 2.77x faster, measured search only, with 1 mossflux thread against 1 FPSim2 worker.

| Measurement | Machine and ISA | Data and width | Threads and trials | Result |
| --- | --- | --- | --- | --- |
| Against FPSim2 | AMD EPYC 9645 VM | ChEMBL 37 (2.9M), 256-bit Morgan r=2 | 1 vs 1, median of 11 | 2.64x to 2.77x faster |
| Per thread, Arthor's ISA class | AVX2 `znver3` build | Synthetic 50M rows, 256-bit | 1 thread | 0.93 to 1.45 billion molecules a second |
| Effective rate | EPYC native | ChEMBL, 256-bit, t = 0.85 | 8 cores | 21.4 billion molecules a second, effective |
| Substructure | AMD EPYC 9645 VM | 2M ChEMBL rows, 17-query battery | 8 threads, median of 3 | 5.2 to 160 million molecules a second per thread |

Arthor's published figure is 0.9 to 1.2 billion molecules a second per thread, and mossflux measured 0.93 to 1.45 on the same ISA class. No aggregate win over Arthor's 96-thread figure is claimed.

The 21.4 billion figure is "effective", so it isn't set against the per-thread rows.

The timings pre-date the 2026-10-03 hardening pass and were not re-measured on the new code. The exactness gates pass on the new code.

## What limits does mossflux state, and how do REST, gRPC and MCP behave at them?

mossflux states its limits as fixed numbers and refuses any request that crosses one, so no limit shortens a hit list or alters a score.

The [index is built in memory](https://mossflux.com/docs/deploy) at start and is not saved to disk. For ChEMBL 37 (2,896,304 molecules), the build takes 33 to 41 s and the index takes 5.1 GB, about 2.5 KB of RAM per molecule.

The limits per request are:

- 10,000 hits.
- 4 concurrent searches by default; more wait.

The [security page](https://mossflux.com/docs/security) allows queries up to 4,096 bytes and request bodies up to 64 KiB. The exact over-limit response is listed in the [API docs](https://mossflux.com/docs/api).

Row ids are u32, and the Docker image is x86-64 only.

`mossflux serve` runs REST (JSON) and MCP on port 8080 and gRPC on 50051, all over one engine. The MCP tools are `list_databases`, `similarity_search`, `substructure_search`, `molecule_properties` and `get_molecule`. An AI agent calling `similarity_search` and a service posting to REST reach the same code, so they get the same rows.

The demo at https://api.mossflux.com and mossflux.com/#demo searches ChEMBL 37 (2.9 million molecules) on one small 4-thread server. The data is ChEMBL 37, CC BY-SA 3.0. [Try the demo](https://mossflux.com/#demo): send one SMILES through REST and through MCP, and compare the two answers.

## Frequently asked questions

### How does mossflux rank kNN results?

mossflux [ranks kNN results](https://mossflux.com/docs/correctness) by the exact fraction and reports exact f64 scores.

### How do I connect an AI agent over MCP?

The [API docs](https://mossflux.com/docs/api) give the command for Claude Code over HTTP: run claude mcp add --transport http mossflux https://api.mossflux.com/mcp. For stdio, run mossflux mcp. Both reach the same engine as REST and gRPC, so an agent and a service get identical results.

### Can I use a SMILES as a substructure query?

The [design page](https://mossflux.com/docs/design) says a SMILES is a valid SMARTS, so you can pass one as the query.

## Test exact vs approximate chemical similarity search on your own library

Test the guarantee on your own data. The [CLI docs](https://mossflux.com/docs/cli) say mossflux has no prebuilt binaries, so build it from source with Rust 1.95 or later:

```sh
RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli
```

Run a threshold search with `mossflux search` on one of your FPS files. Scan the same file with your own brute-force script at the same threshold, and compare the two hit lists row for row.

The [mossflux docs](https://mossflux.com/docs/) cover the invariants behind the exactness claim. [Run it on your library](https://mossflux.com/#get).

## Sources

[Design · mossflux docs](https://mossflux.com/docs/design) · [Correctness · mossflux docs](https://mossflux.com/docs/correctness) · [API · mossflux docs](https://mossflux.com/docs/api) · [Fast and Exact Similarity Search in less than a Blink of an…](https://arxiv.org/pdf/2411.17483) · [Design · mossflux docs](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) · [CLI · mossflux docs](https://mossflux.com/docs/cli) · [Benchmarks · mossflux docs](https://mossflux.com/docs/benchmarks) · [Deploy · mossflux docs](https://mossflux.com/docs/deploy). Every other source is linked where the article cites it.
