# Changelog

## Unreleased

- `/v1/molecule`, `molecule_properties` and the gRPC `Molecule` call return the
  similarity fingerprint in hex when `fingerprint` is true.

## 0.1.0: initial release

- Exact similarity search (threshold and kNN) under Tanimoto, Dice, Cosine or
  Tversky, with BitBound pruning, an inverted bitmap index and incremental
  append in memory.
- Exact SMARTS substructure search: SMILES and SMARTS parsers (recursive
  `$(...)`), ring and aromaticity perception, superset screen, census skip
  layer and VF2, tested against a brute-force oracle and RDKit. Ring and chain
  locks keep a query out of a larger ring system.
- Exact structure search, which finds a molecule however its SMILES is written.
- Molecular formula search with ranges, bounds and the element classes `X`,
  `Q`, `M` and `R`.
- Input limits and search deadlines for untrusted input, and no `unsafe` code.
- `mossflux` CLI: `search`, `substruct`, `exact`, `formula`, `info`,
  `tanimoto`, `bench`, `substruct-bench`, `serve` and `mcp`.
- `mossflux serve`: REST, gRPC and MCP (streamable HTTP) over SMILES
  databases, with its own ECFP4-style fingerprints. Hit lists as JSON, TSV,
  CSV or a SMILES file. `mossflux mcp`: MCP over stdio.
- Docker images for linux/amd64 and linux/arm64.
