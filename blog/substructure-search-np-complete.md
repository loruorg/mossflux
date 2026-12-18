---
description: Is substructure search NP-complete? Yes, it is subgraph isomorphism. Learn how screening and VF2 keep it fast and why a timed-out search must return an error.
faq:
  - answer: "NP-complete doesn't mean every substructure search is slow, because it describes worst-case hardness only and doesn't prove exponential time on every input. A superset screen rejects molecules that provably cannot match before the matcher runs, and a deadline guards against a slow query: past it, mossflux returns an error, never a partial list."
    question: Does NP-complete mean substructure search is slow?
  - answer: "A fingerprint screen can't replace the atom-by-atom match, because it is a superset filter and passes some molecules that don't match. The screen rejects molecules that provably cannot match before the matcher runs. The exact matcher still decides every hit, so every molecule the screen passes gets checked atom by atom."
    question: Can a fingerprint screen replace the atom-by-atom match?
  - answer: "Mossflux doesn't handle stereochemistry, salts or tautomers in substructure search. Chirality is parsed and ignored, so the search gives it no weight. Canonicalise salts, tautomers and stereo before ingestion, because the matcher does no such handling for you and the data has to arrive already in canonical form."
    question: Does mossflux handle stereochemistry, salts or tautomers in substructure search?
image: /blog/substructure-search-np-complete/featured-b3f5cdde993a.webp
image_alt: Illustration for Is substructure search NP-complete in practice?
publishDate: "2026-12-16"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/substructure-search-np-complete#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q130850909\",\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q215206\",\"@type\":\"Thing\",\"description\":\"complexity class\",\"name\":\"NP-completeness\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NP-completeness\",\"https://www.wikidata.org/wiki/Q215206\",\"https://www.google.com/search?kgmid=/m/09tkl\"]}],\"datePublished\":\"2026-12-16\",\"description\":\"Is substructure search NP-complete? Yes, it is subgraph isomorphism. Learn how screening and VF2 keep it fast and why a timed-out search must return an error.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"NP-complete doesn't mean every substructure search is slow, because it describes worst-case hardness only and doesn't prove exponential time on every input. A superset screen rejects molecules that provably cannot match before the matcher runs, and a deadline guards against a slow query: past it, mossflux returns an error, never a partial list.\"},\"name\":\"Does NP-complete mean substructure search is slow?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A fingerprint screen can't replace the atom-by-atom match, because it is a superset filter and passes some molecules that don't match. The screen rejects molecules that provably cannot match before the matcher runs. The exact matcher still decides every hit, so every molecule the screen passes gets checked atom by atom.\"},\"name\":\"Can a fingerprint screen replace the atom-by-atom match?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Mossflux doesn't handle stereochemistry, salts or tautomers in substructure search. Chirality is parsed and ignored, so the search gives it no weight. Canonicalise salts, tautomers and stereo before ingestion, because the matcher does no such handling for you and the data has to arrive already in canonical form.\"},\"name\":\"Does mossflux handle stereochemistry, salts or tautomers in substructure search?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1137573\",\"@type\":\"Thing\",\"description\":\"time of an algorithm that grows at the rate of a polynomial\",\"name\":\"Polynomial time\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Polynomial_time\",\"https://www.wikidata.org/wiki/Q1137573\",\"https://www.google.com/search?kgmid=/g/12176jrn\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q131476\",\"@type\":\"Thing\",\"description\":\"study of graphs, which are mathematical structures used to model pairwise relations between objects\",\"name\":\"Graph theory\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Graph_theory\",\"https://www.wikidata.org/wiki/Q131476\",\"https://www.google.com/search?kgmid=/m/0382k\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1986794\",\"@type\":\"Thing\",\"description\":\"representation of molecules in terms of graph theory\",\"name\":\"Molecular graph\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Molecular_graph\",\"https://www.wikidata.org/wiki/Q1986794\",\"https://www.google.com/search?kgmid=/m/03cyv4f\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q334640\",\"@type\":\"Thing\",\"description\":\"structural isomers that readily interconvert\",\"name\":\"Tautomer\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Tautomer\",\"https://www.wikidata.org/wiki/Q334640\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q186011\",\"@type\":\"Thing\",\"description\":\"subdiscipline of chemistry about stereoisomers and the relative spatial arrangement of atoms\",\"name\":\"Stereochemistry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Stereochemistry\",\"https://www.wikidata.org/wiki/Q186011\",\"https://www.google.com/search?kgmid=/m/073vq\"]}],\"name\":\"Is substructure search NP-complete in practice?\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/mofop6HOKCBLZObqd8PGpzNmu9EShb2z.webp\"},\"url\":\"https://mossflux.com/blog/substructure-search-np-complete\"},{\"@id\":\"https://mossflux.com/blog/substructure-search-np-complete#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q130850909\"},{\"@id\":\"https://www.wikidata.org/wiki/Q215206\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Substructure search - Wikipedia\",\"url\":\"https://en.wikipedia.org/wiki/Substructure_search\"},{\"@type\":\"CreativeWork\",\"name\":\"Subgraph isomorphism problem - Wikipedia\",\"url\":\"https://en.wikipedia.org/wiki/Subgraph_isomorphism_problem\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux design docs\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux benchmarks\",\"url\":\"https://mossflux.com/docs/benchmarks\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux API docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"Graph isomorphism problem - Wikipedia\",\"url\":\"https://en.wikipedia.org/wiki/Graph_isomorphism_problem\"},{\"@type\":\"CreativeWork\",\"name\":\"Introduction to NP-Complete Complexity Classes - GeeksforGeeks\",\"url\":\"https://www.geeksforgeeks.org/dsa/introduction-to-np-completeness/\"},{\"@type\":\"CreativeWork\",\"name\":\"A (Sub)Graph Isomorphism Algorithm for Matching Large Graphs (Cordella et al., IEEE TPAMI, 2004)\",\"url\":\"https://ieeexplore.ieee.org/document/1323804\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux correctness\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux security docs\",\"url\":\"https://mossflux.com/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"Daylight Theory Manual: SMARTS\",\"url\":\"https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux API docs\",\"url\":\"https://mossflux.com/blog/substructure-search-hard-deadline\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux public demo\",\"url\":\"https://mossflux.com/#demo\"}],\"dateModified\":\"2026-12-16\",\"datePublished\":\"2026-12-16\",\"description\":\"Is substructure search NP-complete? Yes, it is subgraph isomorphism. Learn how screening and VF2 keep it fast and why a timed-out search must return an error.\",\"headline\":\"Is substructure search NP-complete in practice?\",\"image\":\"https://api.birchseek.com/m/mofop6HOKCBLZObqd8PGpzNmu9EShb2z.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/substructure-search-np-complete#webpage\"},\"keywords\":[\"is substructure search np complete\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/substructure-search-np-complete#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1137573\"},{\"@id\":\"https://www.wikidata.org/wiki/Q131476\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1986794\"},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q334640\"},{\"@id\":\"https://www.wikidata.org/wiki/Q186011\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":1341},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\",\"https://www.google.com/search?kgmid=/m/047gplc\"]},{\"@type\":\"Thing\",\"description\":\"data structure for database query optimization at the expense of write and storage to maintain the index structure\",\"name\":\"Database index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Database_index\",\"https://www.wikidata.org/wiki/Q580427\",\"https://www.google.com/search?kgmid=/m/05q990\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]},{\"@type\":\"Thing\",\"description\":\"numerical programming package for the Python programming language\",\"name\":\"NumPy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NumPy\",\"https://www.wikidata.org/wiki/Q197520\",\"https://www.google.com/search?kgmid=/m/021plb\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - substructure search
  - np-completeness
  - subgraph isomorphism
  - smarts
  - vf2
  - cheminformatics
title: Is substructure search NP-complete in practice?
---

**Is substructure search NP-complete? Yes: deciding whether a query graph [embeds in a molecule graph](https://en.wikipedia.org/wiki/Substructure_search) is subgraph isomorphism, [which is NP-complete](https://en.wikipedia.org/wiki/Subgraph_isomorphism_problem). The hardness is worst-case only, so engines screen first, verify survivors with VF2 and run under a deadline. In an exact engine, a timed-out search is an error, never a shortened hit list.**

Engineers who put SMARTS search behind an API ask "is substructure search NP-complete?" because they need to know whether that hardness threatens correctness, latency or both.

Two decisions follow from the answer: what to expect from a typical query, and what the API returns when a query runs long. With the complexity facts and mossflux's documented limits, you can set both policies.

> **Key Takeaways**
> - The NP-complete step runs once per candidate molecule, so the screen decides how many pairs reach it.
> - [mossflux's server deadline](https://mossflux.com/docs/api) defaults to 10 s with a 60 s maximum.
> - mossflux does no chirality, salt or tautomer handling, and [claims no billion-scale substructure rate](https://mossflux.com/docs/benchmarks).

## Is substructure search NP-complete?

Substructure search is NP-complete because it is subgraph isomorphism, a decision problem proven NP-complete.

![Illustration for Is substructure search NP-complete?](/blog/substructure-search-np-complete/image-1-9f5075773336.webp)

[Wikipedia's substructure search entry](https://en.wikipedia.org/wiki/Substructure_search) describes it as "an application of graph theory, specifically subgraph matching in which the query is a hydrogen-depleted molecular graph." Its [entry on the subgraph isomorphism problem](https://en.wikipedia.org/wiki/Subgraph_isomorphism_problem) says the problem is NP-complete.

[Graph isomorphism](https://en.wikipedia.org/wiki/Graph_isomorphism_problem), which asks whether two graphs are identical, is a different problem and is not known to be NP-complete.

The problem is in NP because a proposed answer is quick to check. [GeeksforGeeks defines NP problems](https://www.geeksforgeeks.org/dsa/introduction-to-np-completeness/) as ones that "can be verified in polynomial time by a deterministic Machine."

The check can be done by hand. Take the query `S(=O)(=O)N` and sulfanilamide, `Nc1ccc(cc1)S(=O)(=O)N`. A proposed mapping looks like this:

| Query atom | Maps to in sulfanilamide |
| --- | --- |
| S | the ring-bound sulfur |
| O | the first sulfur oxygen |
| O | the second sulfur oxygen |
| N | the terminal nitrogen on sulfur |

Verifying that mapping means checking four element labels and three bonds (S=O, S=O, S-N). Each is a lookup, so the work grows only with the size of the query. The guide to [writing a sulfonamide SMARTS](https://mossflux.com/blog/substructure-search-sulfonamide-smarts) builds this query step by step.

Aspirin, `CC(=O)Oc1ccccc1C(=O)O`, has no sulfur. No mapping of the query's S can succeed, and one pass over its atoms shows that.

Finding a mapping is the hard part, because a search can't know in advance which assignment works and may have to try many.

## Is substructure search NP-complete in practice for drug-like molecules?

Worst-case hardness describes the hardest inputs a problem can produce as they grow, and a typical drug-like molecule is nowhere near them.

The label applies to a decision problem (does the query embed in the target, yes or no) over all graphs of any size. The [GeeksforGeeks complexity primer](https://www.geeksforgeeks.org/dsa/introduction-to-np-completeness/) states it this way: "A problem L in NP is NP-complete if all other problems in NP can be reduced to L in polynomial time."

Two readings go wrong. The first is "always exponential". No polynomial algorithm is known and whether P equals NP is open, so the claim is "none known", not "none exists". The label doesn't prove a running time for any single input.

The second is "unsafe to run". A query like `S(=O)(=O)N` has four labelled atoms, and each atom carries an element. A sulfur can only map to a sulfur, so most branches of the search end at once.

A worst case still exists, so queries you don't control need a [hard deadline](https://mossflux.com/blog/substructure-search-hard-deadline).

## How does substructure search stay fast when matching is NP-complete?

Substructure search stays fast because a cheap screen removes most molecules before the NP-complete matcher runs on the few that remain. The hard step costs time per query and molecule pair, so the screen sets the whole-database bill.

A screen can't reject a molecule without proof. It works as a superset filter: it can pass molecules that don't match, but it never drops one that does. Because it passes false candidates, the matcher after it must be exact.

Cordella et al. published [VF2 in IEEE TPAMI](https://ieeexplore.ieee.org/document/1323804) (IEEE Transactions on Pattern Analysis and Machine Intelligence) in 2004, as an algorithm for matching large graphs.

[mossflux's documented pipeline](https://mossflux.com/docs/design) runs parse, perceive (rings and aromaticity), path screen, census and VF2 verify. After parsing and perception, a query such as `S(=O)(=O)N` passes three stages:

1. The path screen rejects only molecules that provably cannot match.
2. The census holds 32 count classes. Exact classes answer without the matcher.
3. VF2 verifies the remaining candidates.

[mossflux's correctness tests](https://mossflux.com/docs/correctness) compare results with a brute-force oracle (`brute.rs`), and the RDKit differential agrees on 114 of 114 queries.

The [benchmarks page](https://mossflux.com/docs/benchmarks) reports 5.2 to 160 million molecules a second per thread. Conditions: a 17-query battery, 2M ChEMBL rows, 8 threads, an EPYC 9645 VM, median of 3.

Those timings predate the 2026-10-03 hardening pass and were not re-measured, though the exactness gates pass. No billion-scale substructure claim is made.

To see the pipeline on 2.9 million molecules, [try the demo](https://mossflux.com/#demo).

## What should a search API do when a query hits its deadline?

A search API should return an error when a query reaches its deadline, because a shortened hit list looks like a complete answer and is wrong.

Worst-case cost per query has no upper bound, so any service that accepts queries from other people needs a deadline. What the service does at that deadline decides whether its answers can be trusted.

mossflux applies one rule: a limit refuses, it never changes an answer. A timed-out search returns an error, never a partial list. [The server deadline](https://mossflux.com/docs/api) defaults to 10 s and tops out at 60 s.

`POST /v1/substructure` takes `timeout_ms`, and the CLI takes `--timeout`. The guide to setting a [substructure search hard deadline](https://mossflux.com/blog/substructure-search-hard-deadline) covers how to choose a value, and the [exact substructure search API guide](https://mossflux.com/blog/exact-substructure-search-api) shows how to call the endpoint.

Size limits work the same way. Over-limit input is an error with a position.

A request returns at most 10,000 hits, and 4 searches run concurrently by default.

A query that looks hard risks the deadline, but it doesn't risk accuracy. Recursive SMARTS `$(...)` (depth 10) and the atom-property primitives `v<n>`, `X<n>`, `D` and `H` are matched by [the same exact engine](https://mossflux.com/docs/design).

[The Daylight SMARTS manual](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) defines recursive SMARTS as a way to build an atomic primitive from a full SMARTS expression.

Chirality is parsed and ignored. mossflux does no salt stripping or tautomer handling, so canonicalise molecules before ingestion.

## Frequently asked questions

### Does NP-complete mean substructure search is slow?

NP-complete describes worst-case hardness only and proves no exponential time on any given input. A superset screen rejects molecules that provably cannot match before the matcher runs, and a deadline guards against a slow query: [past it, mossflux returns an error](https://mossflux.com/docs/api), never a partial list.

### Can a fingerprint screen replace the atom-by-atom match?

A screen can't replace the match, because it is a superset filter and passes some molecules that don't match. The exact matcher decides every hit.

### Does mossflux handle stereochemistry, salts or tautomers in substructure search?

No. [Chirality is parsed and ignored](https://mossflux.com/docs/design), so canonicalise salts, tautomers and stereo before ingestion.

## Run exact substructure search on your own library

So is substructure search NP-complete in practice? Only in the worst case, so put a deadline on any search you don't control, and a slow query returns an error instead of a shortened hit list. Then check any engine against a brute-force scan of your own library before you trust it.

Install mossflux from source with Rust 1.95 or later, as the [loruorg/mossflux repository](https://github.com/loruorg/mossflux) describes:

```sh
RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli
```

Run `mossflux substruct` on a SMILES file with a query such as `S(=O)(=O)N`, then diff the rows against your scan. [Run it on your library](https://mossflux.com/#get), try the [public demo on ChEMBL 37](https://mossflux.com/#demo), or build from github.com/loruorg/mossflux.

## Sources

[Substructure search - Wikipedia](https://en.wikipedia.org/wiki/Substructure_search) · [Subgraph isomorphism problem - Wikipedia](https://en.wikipedia.org/wiki/Subgraph_isomorphism_problem) · [mossflux API docs](https://mossflux.com/docs/api) · [mossflux design docs](https://mossflux.com/docs/design) · [mossflux benchmarks](https://mossflux.com/docs/benchmarks) · [Graph isomorphism problem - Wikipedia](https://en.wikipedia.org/wiki/Graph_isomorphism_problem) · [Introduction to NP-Complete Complexity Classes…](https://www.geeksforgeeks.org/dsa/introduction-to-np-completeness/) · [mossflux security docs](https://mossflux.com/docs/security). Every other source is linked where the article cites it.
