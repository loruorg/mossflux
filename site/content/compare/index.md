---
title: "mossflux compared with other search tools"
h1: How mossflux compares
label: Comparisons
description: "mossflux next to FPSim2, chemfp, RDKit, the RDKit PostgreSQL cartridge and Arthor: search types, license, and when each one is the better choice."
related: [/alternatives/, /docs/benchmarks, /blog/free-molecular-similarity-search-software]
---

These tools all search chemical libraries, but they start from different places. FPSim2 and chemfp are Python packages for fingerprints. RDKit is a toolkit, and its PostgreSQL cartridge puts search inside a database. Arthor is a commercial search system for libraries of billions. mossflux is one free program that searches a SMILES file from the command line or as a server, with a Python package for the same searches.

| Tool | Similarity | Substructure | Runs as | License |
| --- | --- | --- | --- | --- |
| [mossflux](/) | Yes | Yes | Command line, Python package, or a REST, gRPC and MCP server | MIT or Apache-2.0 |
| [FPSim2](/compare/fpsim2) | Yes | Fingerprint screen only | Python package | {{competitors.fpsim2.license}} |
| [chemfp](/compare/chemfp) | Yes | No | Python package and command line | {{competitors.chemfp.license}} |
| [RDKit](/compare/rdkit) | Yes | Yes | Library for Python, C++, Java, C# and JavaScript | {{competitors.rdkit.license}} |
| [RDKit cartridge](/compare/rdkit-cartridge) | Yes | Yes | PostgreSQL extension | {{competitors.rdkitCartridge.license}} |
| [Arthor](/compare/arthor) | Yes | Yes | Server with a web page and a REST API | Commercial |
