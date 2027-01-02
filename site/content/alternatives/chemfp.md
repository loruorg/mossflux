---
title: "chemfp alternatives, free and open source"
h1: chemfp alternatives
label: chemfp alternatives
order: 1
article: true
description: "Four options when the chemfp Base License, its Linux-only packages or its Python interface do not fit: FPSim2, RDKit, mossflux and chemfp 1.6.1."
faq:
  - question: What is the closest free alternative to chemfp?
    answer: "FPSim2, for Python users. It is MIT licensed, has threshold and top-k search with Tanimoto, Dice, cosine and Tversky, and stores its index in a file. It has no clustering commands."
  - question: Which alternative reads FPS files?
    answer: "mossflux reads them directly, plain or gzip. FPSim2 builds its own file from SMILES or SDF."
  - question: Is there a chemfp alternative for Windows?
    answer: "FPSim2 and RDKit both have Windows packages. chemfp does not run on Windows. mossflux has a Windows binary for x86-64."
  - question: What can replace the Butina clustering of chemfp?
    answer: "RDKit has a Butina module and a MaxMin picker. FPSim2 can write a sparse distance matrix that scikit-learn accepts. mossflux has no clustering."
related: [/compare/chemfp, /compare/fpsim2, /alternatives/fpsim2, /blog/rdkit-chemfp-similarity-search]
---

Before you change tools, check the license first. chemfp gives academics a one-year key at no cost, and its Base License already covers in-house work on sets of up to {{competitors.chemfp.limit}} fingerprints. If neither fits, choose by what stopped you.

| What stopped you | Look at |
| --- | --- |
| The 50,000 limit, in Python | FPSim2 |
| No package for macOS or Windows | FPSim2 or RDKit |
| You need substructure search too | mossflux or RDKit |
| Other programs must call the search | mossflux |
| You need clustering | RDKit |
| You need an MIT baseline to publish against | chemfp 1.6.1 |

## FPSim2

An MIT-licensed Python package from the ChEMBL team, now at version {{competitors.fpsim2.version}}. It makes RDKit fingerprints, saves them in an HDF5 file and searches them with several threads. An experimental engine uses an NVIDIA GPU. Molecule IDs must be integers, so keep a table from your IDs to numbers. More: [mossflux vs FPSim2](/compare/fpsim2).

## RDKit

`BulkTanimotoSimilarity` compares one fingerprint with a list and returns every score. It has no index, so the time grows with the list. For up to a few hundred thousand molecules in a notebook, that is often enough, and RDKit is probably installed already. It also has the clustering and diversity code that the other two lack.

## mossflux

Our own tool, free under MIT or Apache-2.0 with no size limit in the license. The command line searches an FPS file that you made with chemfp or another tool. The server takes a SMILES file and adds SMARTS, exact structure and formula search over REST, gRPC and MCP. A [Python package](/docs/integrations/python) searches inside your process. There is no clustering and no saved index. More: [mossflux vs chemfp](/compare/chemfp).

## chemfp 1.6.1

The last release of the old line, MIT licensed. It works only on Python 2.7, and its author offers it as a baseline for speed comparisons. Do not start a new project on it.
