---
title: "mossflux vs FPSim2"
h1: mossflux vs FPSim2
label: FPSim2
order: 1
article: true
description: "FPSim2 is a Python package for fingerprint similarity. mossflux adds SMARTS, structure and formula search and a server. Features, limits, speed."
faq:
  - question: Is mossflux faster than FPSim2?
    answer: "In our test it was 2.64 to 2.77 times faster: 256-bit Morgan fingerprints of radius 2, ChEMBL 37, one mossflux thread against one FPSim2 worker on an AMD EPYC 9645 virtual machine, search time only, median of 11 runs. FPSim2 can also use a GPU, which we did not test. See the [benchmarks](/docs/benchmarks)."
  - question: Can FPSim2 do substructure search?
    answer: "Only the first half. Its documentation calls the feature a substructure screenout and says that it is not a full substructure search with subgraph isomorphism. You still have to match each candidate with RDKit. mossflux screens and matches in one call."
  - question: Can I use my FPSim2 file with mossflux?
    answer: "No. FPSim2 stores fingerprints in its own HDF5 file, and mossflux does not read it. Write the same fingerprints to a chemfp FPS file and search that with `mossflux search`."
  - question: Do both give the same scores?
    answer: "On the same bits, Tanimoto is the same formula in both. The mossflux server makes its own ECFP4-style bits from your SMILES, and those differ from RDKit's, so a server score is not comparable with an FPSim2 score."
  - question: Does mossflux have a Python package?
    answer: "Yes. `pip install mossflux` searches SMILES lists, pandas columns and RDKit fingerprints inside your Python process. See the [Python page](/docs/integrations/python). Use the server when other programs need the same library."
related: [/compare/chemfp, /alternatives/fpsim2, /blog/mossflux-fpsim2-comparison, /blog/fpsim2-vs-chemfp]
---

Use FPSim2 when your work is in Python with RDKit and you only need similarity. Use mossflux when you also need substructure, exact structure or formula search, or when other programs have to call the search over a network.

| | mossflux | FPSim2 |
| --- | --- | --- |
| Version | {{product.version}} | {{competitors.fpsim2.version}}, {{competitors.fpsim2.released}} |
| Runs as | One program: command line and server | {{competitors.fpsim2.form}} |
| Similarity | Threshold and k nearest | Threshold and top k |
| Coefficients | Tanimoto, Dice, cosine, Tversky | {{competitors.fpsim2.coefficients}} |
| Substructure | SMARTS, each hit matched | Fingerprint screen, no matching |
| Exact structure and formula search | Yes | No |
| Fingerprints | Its own ECFP4-style bits on the server, any FPS file on the command line | {{competitors.fpsim2.fingerprints}} |
| Molecule IDs | Any text | {{competitors.fpsim2.ids}} |
| Larger than RAM | No | On-disk search, which its docs call much slower |
| GPU | No | {{competitors.fpsim2.gpu}} |
| Network API | REST, gRPC, MCP | None. You write the service |
| License | MIT or Apache-2.0 | {{competitors.fpsim2.license}} |

## Where FPSim2 is better

- It returns NumPy arrays. The mossflux Python package returns lists and DataFrames.
- It takes six kinds of RDKit fingerprints. The mossflux server has one kind.
- It keeps its index in a file. mossflux reads the library again at each start: 33 to 41 seconds for ChEMBL 37 on an Apple M4 Max.
- It can search on disk or on an NVIDIA GPU, and it can compute a full distance matrix.
- It has been in production for years. Its README says that ChEMBL and SureChEMBL use it in their web interfaces.

## Where mossflux is better

A question such as "which compounds look like aspirin and carry a sulfonamide" needs two kinds of search. With FPSim2 you add RDKit for the second one and write the service around both. With mossflux you start one server and send two requests:

```sh
curl -sG localhost:8080/v1/similarity --data-urlencode 'smiles=CC(=O)Oc1ccccc1C(=O)O' -d threshold=0.5
curl -sG localhost:8080/v1/substructure --data-urlencode 'smarts=S(=O)(=O)N' -d limit=100
```

A search on the server can have a deadline. Past it the caller gets an error in place of a partial list. AI agents can call the same searches over MCP.

## How we compared

The FPSim2 column comes from its [repository](https://github.com/chembl/FPSim2) and [documentation](https://chembl.github.io/FPSim2/), read in December 2026. The speed test ran both tools on the same 256-bit fingerprints of ChEMBL 37. They used different query sets with the same distribution, and we did not compare the two hit lists. The [benchmarks page](/docs/benchmarks) has the method and the commands.
