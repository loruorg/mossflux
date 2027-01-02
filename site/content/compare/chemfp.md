---
title: "mossflux vs chemfp"
h1: mossflux vs chemfp
label: chemfp
order: 2
article: true
description: "chemfp is a fingerprint package with a limited free license and paid ones. mossflux is open source and adds SMARTS search and a server. Compare both."
faq:
  - question: Is chemfp free?
    answer: "Partly. The ready-made Linux package comes under the Base License, which allows in-house use but not, for example, searches of in-memory sets above 50,000 fingerprints or Tversky searches. Academics can ask for a one-year key at no cost. Companies buy a license, and the site lists no prices. The old 1.6.1 release is MIT licensed and needs Python 2.7."
  - question: Can mossflux read chemfp files?
    answer: "It reads FPS files, plain or gzip. It does not read the binary FPB format. `mossflux search --fps library.fps.gz` searches the file with exact scores."
  - question: Is mossflux faster than chemfp?
    answer: "We have not measured it. Our published tests cover RDKit and FPSim2 only, so time both on your own library and threshold."
  - question: Does chemfp search substructures?
    answer: "It is a fingerprint package. It can generate substructure fingerprints, and matching a SMARTS pattern against each molecule is left to a chemistry toolkit. mossflux matches SMARTS itself."
  - question: Which one runs on macOS?
    answer: "Both, in different ways. mossflux has a binary for Apple silicon and also runs in Docker. chemfp has no ready-made macOS package, so you need its paid source code."
related: [/compare/fpsim2, /alternatives/chemfp, /blog/fpsim2-vs-chemfp, /blog/chemfp-fps-rust-reader]
---

chemfp does more with fingerprints than any other tool here: it generates them with five toolkits, searches them, and clusters them. mossflux has one fingerprint type of its own, but it is free without limits and also searches by SMARTS, exact structure and formula.

| | mossflux | chemfp |
| --- | --- | --- |
| Version | {{product.version}} | {{competitors.chemfp.version}}, {{competitors.chemfp.released}} |
| License | MIT or Apache-2.0 | {{competitors.chemfp.license}} |
| Price | Free | {{competitors.chemfp.price}} |
| Runs as | Command line, REST, gRPC and MCP server | {{competitors.chemfp.form}} |
| Ready-made for | Linux and Docker on x86-64 and arm64, macOS on arm64, Windows on x86-64 | {{competitors.chemfp.platforms}} |
| Similarity | Threshold and k nearest | Threshold and k-nearest |
| Tversky | Yes | With a license key |
| Substructure, exact structure and formula search | Yes | No |
| Clustering and diversity | No | Taylor-Butina, MaxMin, sphere exclusion |
| Makes fingerprints with | Its own code | {{competitors.chemfp.fingerprints}} |
| File formats | SMILES, FPS | FPS, FPB, FPC |

## What the free chemfp license allows

The Base License covers most features for in-house use. Without a key you cannot:

- create or search in-memory sets of more than {{competitors.chemfp.limit}} fingerprints
- generate FPB files, the format that loads fastest
- run Tversky searches
- run Tanimoto searches of an FPS file with more than 20 queries at a time

ChEMBL 37 has 2.9 million compounds, so a library of that size needs a key or a licensed FPB file. mossflux has no such limit. What stops it is memory: about 2.5 KB for each molecule on the server.

## Where chemfp is better

chemfp is the choice for comparing fingerprint types, because one interface covers RDKit, OpenEye, Open Babel, CDK and jCompoundMapper. It clusters a library, picks diverse subsets and builds a 100,000 by 100,000 distance array in under a minute, by its own figures. Its FPB file is laid out for search, so it loads without a rebuild, and version 5 handles more than a billion fingerprints in one file. A paid source license has no time limit and includes a year of support from the author.

mossflux does none of this. It has no clustering, no index file, no Python interface and no paid support.

## Using both

The two share the FPS format. Generate fingerprints with chemfp, then search the file from a shell script or a machine that has no Python:

```sh
mossflux search --fps library.fps.gz --query-id CHEMBL25 --threshold 0.7 --format tsv
```

## How we compared

The chemfp facts come from its [license page](https://chemfp.com/license/), [installation guide](https://chemfp.com/docs/installing.html) and [release notes](https://chemfp.com/docs/whats_new_in_50.html), read in December 2026. License terms change, so read them before you decide.
