---
title: "FPSim2 alternatives for similarity search"
h1: FPSim2 alternatives
label: FPSim2 alternatives
order: 2
article: true
description: "FPSim2 has integer IDs, RDKit fingerprints and no SMARTS matching. If one of these stops you, look at chemfp, mossflux and the RDKit cartridge."
faq:
  - question: Is there an FPSim2 alternative with substructure search?
    answer: "mossflux and the RDKit PostgreSQL cartridge both match SMARTS patterns and search by similarity. FPSim2 only screens candidates by fingerprint."
  - question: Which alternative keeps text IDs?
    answer: "mossflux, chemfp and the cartridge all take IDs such as CHEMBL25 as they are."
  - question: Can I keep my RDKit fingerprints?
    answer: "Yes, with chemfp, or with the mossflux command line after you save them as an FPS file. The mossflux server makes its own bits, so its scores differ."
  - question: Should I leave FPSim2 for speed alone?
    answer: "Test first. On 256-bit fingerprints of ChEMBL 37, FPSim2 took 1.79 to 5.04 ms for a query with one worker, and mossflux 0.66 to 1.91 ms with one thread. For a notebook with a few queries, you would not notice."
related: [/compare/fpsim2, /compare/chemfp, /compare/rdkit-cartridge, /blog/speed-up-tanimoto-search]
---

FPSim2 is a good default for similarity search in Python, and most people have no reason to leave it. The usual reasons are integer-only IDs, fingerprints from another toolkit, the lack of real substructure search, or a service that is not written in Python.

| Need | chemfp | mossflux | RDKit cartridge |
| --- | --- | --- | --- |
| Text IDs | Yes | Yes | Yes |
| Fingerprints | From five toolkits | Its own, or any FPS file | RDKit types |
| SMARTS matching | No | Yes | Yes |
| Works without Python | No | Yes | Yes |
| Free for a library of millions | With an academic key | Yes | Yes |

## chemfp, to stay in Python

The nearest in style: a Python package with command-line tools that searches, clusters and picks diverse sets. Fingerprints can come from RDKit, OpenEye, Open Babel, CDK or jCompoundMapper. The free Base License stops at {{competitors.chemfp.limit}} fingerprints in memory, and the ready-made package is for Linux only. More: [mossflux vs chemfp](/compare/chemfp).

## mossflux, to search from any language

One program that serves a SMILES file over REST, gRPC and MCP. A Java service, a web page and an AI agent can use the same server, and SMARTS, exact structure and formula search are included. The price of this is memory, about 2.5 KB for each molecule, and a rebuild at each start. More: [mossflux vs FPSim2](/compare/fpsim2).

## The RDKit cartridge, to search next to your data

If the compounds are in PostgreSQL, the extension puts similarity and substructure operators into SQL, and new rows are searchable at once. FPSim2 can also store fingerprints in PostgreSQL, MySQL or Oracle, but the search itself runs in Python. More: [mossflux vs the RDKit cartridge](/compare/rdkit-cartridge).

## Before you switch

Two settings of FPSim2 solve many speed complaints. It does best at thresholds of 0.7 and above, as its README says, and `n_workers` splits one query over threads. If your library does not fit in RAM, its on-disk mode works where mossflux does not.
