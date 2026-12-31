---
title: "About mossflux, the exact molecular search engine"
h1: About mossflux
label: About
description: mossflux is a free, open-source search engine for molecules. It answers similarity, SMARTS, structure and formula searches exactly. Key facts and contact.
faq:
  - question: Who makes mossflux?
    answer: "mossflux is developed in the open at [github.com/loruorg/mossflux](https://github.com/loruorg/mossflux). Internet Technology Services LLC, a company in the United States, runs this website and the public demo."
  - question: What does "exact" mean here?
    answer: "A search returns the same molecules as a slow scan that compares the query with every row. The tests run both and compare the answers. If a search passes its deadline, you get an error in place of a partial list. The rules are on the [correctness page](/docs/correctness)."
  - question: Are the scores the same as in RDKit?
    answer: "No. The server makes its own ECFP4-style fingerprints from your SMILES, and their bits differ from RDKit's, so the scores differ too. To search fingerprints from RDKit, save them as an FPS file and use the [command line](/docs/cli)."
  - question: Is there a paid version?
    answer: "No. There is no paid plan, no account and no key. You can use mossflux at work under the MIT license or the Apache License 2.0."
related: [/docs/, /docs/benchmarks, /contact]
---

mossflux is a search engine for molecules. Give it a file of SMILES, and it finds the compounds that are similar to a molecule, contain a substructure, are the same structure, or have a given molecular formula.

It is for cheminformatics developers and computational chemists who search ChEMBL, a vendor catalog or an in-house library, and for AI agents that need the same searches as a tool.

## Key facts

| Fact | mossflux |
| --- | --- |
| Searches | Similarity (Tanimoto, Dice, cosine, Tversky), SMARTS substructure, exact structure, molecular formula |
| Interfaces | Command line, REST, gRPC and MCP, in one program |
| Input | SMILES files (`.smi`, TSV, ChEMBL chemreps) and chemfp FPS fingerprint files, plain or gzip |
| Memory | About 2.5 KB for each molecule on the server |
| Language | Rust, with its own SMILES and SMARTS parsers and no external chemistry library |
| Runs on | Linux (x86-64, arm64), macOS (arm64) and Windows (x86-64), and a Docker image for x86-64 and arm64 |
| Price and license | Free, MIT or Apache-2.0 |
| Version | {{product.version}}, public since October 2026 |
| Public demo | ChEMBL 37, 2,896,304 molecules, no key |

## The demo

A similarity search for aspirin finds 4 compounds with a Tanimoto score of 0.7 or more among the 2,896,304 molecules of ChEMBL 37:

<img src="/images/similarity-search-demo.webp" alt="The mossflux demo after a similarity search for the SMILES of aspirin: 4 hits in 6.83 ms, each drawn with its ChEMBL ID and score" width="1520" height="950" loading="lazy" decoding="async">

A substructure search for the steroid core finds 13,545:

<img src="/images/substructure-search-demo.webp" alt="The mossflux demo after a substructure search for the steroid core: 13,545 hits in 112 ms and drawings of the first 6 compounds" width="1520" height="950" loading="lazy" decoding="async">

[Try it with your own query](/#demo).

## How it is tested

Each fast path has a slow twin that checks every molecule in turn. The tests fail when the two disagree on a single row. The SMARTS matcher is also compared with RDKit: 114 of 114 test patterns gave the same answers. [Correctness](/docs/correctness) lists the rules and the commands to run the tests yourself.

Speed is measured against RDKit and FPSim2 on ChEMBL 37. [Benchmarks](/docs/benchmarks) gives the machine, the data and the method of each number.

## Where to find it

- Source code and issues: [github.com/loruorg/mossflux](https://github.com/loruorg/mossflux)
- Docker image: [hub.docker.com/r/loruorg/mossflux](https://hub.docker.com/r/loruorg/mossflux)
- Rust crate: [crates.io/crates/mossflux-cli](https://crates.io/crates/mossflux-cli)
- Mail: [contact@mossflux.com](mailto:contact@mossflux.com)
