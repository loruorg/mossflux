---
title: "mossflux vs RDKit for library search"
h1: mossflux vs RDKit for library search
label: RDKit
order: 3
article: true
description: "RDKit is a chemistry toolkit that can also search a library. mossflux only searches, as a ready server. When to stay with RDKit and when to add mossflux."
faq:
  - question: Does mossflux replace RDKit?
    answer: "No. RDKit draws molecules, computes descriptors, runs reactions and builds 3D shapes. mossflux only searches. Many projects need both: RDKit to prepare the library, mossflux to search it."
  - question: Do the SMARTS results agree?
    answer: "In our test set, 114 of 114 patterns matched the same molecules in both. mossflux ignores chirality and atom maps in a pattern, so a stereo-specific pattern gives more hits than in RDKit."
  - question: Are the fingerprints the same?
    answer: "No. The server's ECFP4-style bits are its own and differ from RDKit's Morgan bits. To keep RDKit bits, write them to an FPS file and use `mossflux search`."
  - question: Is mossflux built on RDKit?
    answer: "No. It has its own SMILES and SMARTS parsers, ring and aromaticity detection and matcher, all in Rust. It needs neither Python nor RDKit at run time."
  - question: What about salts and tautomers?
    answer: "mossflux stores each SMILES as you give it. Strip salts and standardize tautomers with RDKit first, then load the result."
related: [/compare/rdkit-cartridge, /blog/mossflux-vs-rdkit-smarts, /blog/rdkit-fingerprint-compatibility]
---

RDKit is the general toolkit of open-source cheminformatics, and search is one of its many parts. If you already have a Python process with a few hundred thousand molecules in it, RDKit alone is enough. mossflux is for the case where a whole library has to answer queries from other programs.

| | mossflux | RDKit |
| --- | --- | --- |
| Version | {{product.version}} | {{competitors.rdkit.version}} |
| What it is | A search engine | {{competitors.rdkit.form}} |
| Similarity over a library | Index that skips rows a proven bound rules out | `BulkTanimotoSimilarity`, or your own loop |
| Substructure over a library | Index, screen and matcher | `SubstructLibrary`, with an optional fingerprint screen |
| Stereochemistry in patterns | Ignored | Supported |
| Deadline for a search | Yes, on the server and the command line | No such parameter in `SubstructLibrary` |
| Number of hits | Exact count, even when the list is cut | `maxResults`, 1,000 by default |
| Server | REST, gRPC and MCP included | You write it, or use the [PostgreSQL cartridge](/compare/rdkit-cartridge) |
| License | MIT or Apache-2.0 | {{competitors.rdkit.license}} |

## The same search in both

RDKit, with the library in memory:

```python
from rdkit import Chem
from rdkit.Chem import rdSubstructLibrary as lib

library = lib.SubstructLibrary(lib.CachedTrustedSmilesMolHolder(), lib.PatternHolder())
for line in open("library.smi"):
    library.AddMol(Chem.MolFromSmiles(line.split()[0]))

pattern = Chem.MolFromSmarts("c1[o,s]ncn1")
print(len(library.GetMatches(pattern, maxResults=1_000_000)))
```

mossflux, with the library on a server:

```sh
curl -sG https://api.mossflux.com/v1/substructure --data-urlencode 'smarts=c1[o,s]ncn1' -d limit=2
```

The second command searches ChEMBL 37 on our public demo and finds 37,008 molecules. RDKit gives you Python objects that you can work on further. mossflux gives you IDs and SMILES.

## Where RDKit is better

- It matches stereochemistry, reads SDF and InChI, and handles reactions and 3D structures.
- It has many fingerprint types, and most published models and cutoffs use its bits.
- It has a large community, with a mailing list, a Slack group and a release about once a month.

## Where mossflux is better

A query on a server can be hostile or badly written, and SMARTS matching can take exponential time. mossflux puts a limit on the size of each query and stops at a deadline with an error. It also reads a gzip SMILES file directly, so a new library needs no loading script.

## How we compared

The RDKit facts come from its [overview](https://github.com/rdkit/rdkit/blob/master/Docs/Book/Overview.md) and the [SubstructLibrary reference](https://www.rdkit.org/docs/source/rdkit.Chem.rdSubstructLibrary.html), read in December 2026. Timings against RDKit, with their conditions, are on the [benchmarks page](/docs/benchmarks).
