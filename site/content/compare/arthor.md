---
title: "mossflux vs Arthor"
h1: mossflux vs Arthor
label: Arthor
order: 5
article: true
description: "Arthor is a commercial search system for billions of molecules. mossflux is free and open source and fits one machine's memory. Features, scale and speed."
faq:
  - question: Is mossflux a full replacement for Arthor?
    answer: "For libraries that fit in the memory of one machine, it covers the same kinds of search. For billions of molecules, or for a ready web page with a structure editor, Arthor does things that mossflux does not."
  - question: Is mossflux faster than Arthor?
    answer: "We claim only the rate of one thread: 0.93 to 1.45 billion molecules a second on a build with the same instruction set, against the 0.9 to 1.2 billion that NextMove Software publishes. The machines and data differ. We make no claim against Arthor on its 96-thread server."
  - question: What does Arthor cost?
    answer: "Its product page lists no price. Ask NextMove Software."
  - question: How large a library can mossflux hold?
    answer: "Plan about 2.5 KB of RAM for each molecule on the server. ChEMBL 37, with 2.9 million molecules, takes 5.1 GB. At that rate a billion molecules would need about 2.5 TB."
  - question: Can I try both without an install?
    answer: "mossflux has a [public demo](/#demo) on ChEMBL 37 that needs no account. The ZINC project has run a public Arthor server for its catalogs."
related: [/blog/arthor-alternatives-open-source, /docs/design, /docs/benchmarks]
---

Arthor, from NextMove Software, searches make-on-demand catalogs with billions of compounds. mossflux does similarity, SMARTS, exact structure and formula search on a library that fits in memory, and its source is open. Size decides between the two: millions of molecules fit mossflux, billions need Arthor.

| | mossflux | Arthor |
| --- | --- | --- |
| Version | {{product.version}} | {{competitors.arthor.version}}, {{competitors.arthor.released}} |
| License | MIT or Apache-2.0 | Commercial |
| Source code | [Public](https://github.com/loruorg/mossflux) | Closed |
| Similarity | Tanimoto, Dice, cosine, Tversky | Tanimoto, Dice, Manhattan, Tversky |
| Substructure | SMARTS, with ring and chain locks | SMARTS, with ring and chain locks |
| Exact structure | Built in | Through a separate hash tool |
| Formula | Yes, with ranges and element classes | Yes |
| Hit count | Exact in the first reply | Exact, counted in the background |
| Index | Built in memory at each start | On disk, mapped into memory |
| More than one machine | No | Yes, with Round Table |
| Interfaces | REST, gRPC, MCP, command line | REST, web page with a structure editor |
| Deadline for each search | Yes | No |

## Memory and scale

NextMove Software gives {{competitors.arthor.memory}} for similarity search. mossflux needs more for each molecule, because the server also holds the SMILES, the structure and the data for substructure search. It splits no library over several machines, and a row number has 32 bits.

A restart shows the difference too. Arthor opens a prepared index. mossflux builds it from the SMILES file, which takes 33 to 41 seconds for ChEMBL 37 on an Apple M4 Max.

## Speed for each thread

NextMove Software reports 30 to 50 billion molecules a second for 96 threads on two AMD EPYC 7443 processors, with 256-bit ECFP4 fingerprints of 4.29 billion Enamine compounds. That is {{competitors.arthor.rate}}.

mossflux, built for the same instruction set, scored 0.93 to 0.99 billion a second when it had to check every row, and 1.45 billion at a threshold of 0.85, where a bound skips part of them. This was one thread on 50 million synthetic 256-bit rows, on a newer processor. Totals for whole servers cannot be compared from these numbers.

## Where Arthor is better

Arthor has been used on public catalogs of more than a billion compounds, such as the ZINC20 database. It starts at once from its index, spreads over several servers, and comes with a web page for chemists. mossflux has a demo page and leaves the interface to you.

## How we compared

Arthor's rates and hardware are from the [Sheffield 2023 talk](https://nextmovesoftware.com/talks/Sayle_FngerprntsProcessingJustTheBitsYouNeedAndNoneOfThe1sYouDont_Sheffield_20230621.pdf), its memory figure from the [DOCK 2023 talk](https://nextmovesoftware.com/talks/Mayfield_ManagingAndSearchingOneTrillionCompounds_DOCK_230812.pdf), and its version from the [product page](https://www.nextmovesoftware.com/arthor.html), read in December 2026. We have no license for Arthor and did not run it.
