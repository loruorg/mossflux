# Changelog

## 0.2.2: binaries

- Each release has the binary for Linux (x86-64 and arm64), macOS (arm64) and
  Windows (x86-64), with SHA-256 sums. The Linux binaries need glibc 2.28 or
  later, and the x86-64 binaries a CPU with AVX2.
- Install without Rust on Linux and macOS:
  `curl -fsSL https://mossflux.com/install.sh | sh`. On Windows, in PowerShell:
  `irm https://mossflux.com/install.ps1 | iex`.
- Fingerprint search, FPS loading and SMARTS filtering are faster, with the same
  answers.

## 0.2.1: stdio MCP works

- `mossflux mcp` answers. In 0.1.0 and 0.2.0 it read the messages of its client
  and never wrote a reply.
- `mossflux similarity` does similarity search over a SMILES file.
- `--json` is short for `--format json`, and `exact` takes `--count`.
- A file without a row that is a molecule, such as a CSV file, is an error. It
  was a library with no hits.
- REST refuses an unknown field and lists the known ones.
- Each search reply has the `query` as the server read it.
- `k` with `threshold` applies both. `k` alone used to win.
- `GET /` shows the limits of the server.

## 0.2.0: for coding agents

- `mossflux instructions` prints a guide for coding agents: examples of each
  search, the MCP setup and the errors.
- `--format json` for `search`, `substruct`, `exact` and `formula`: one JSON
  object per query.
- MCP: the stateless protocol 2026-07-28 and version 2025-11-25. Tools have
  titles and read-only hints. An unknown argument is an error that lists the
  known ones.
- REST: each error is JSON and says what to change, also for a wrong path, a
  wrong method and a bad query string.
- The server answers `/robots.txt` and `/llms.txt`.
- `/v1/molecule`, `molecule_properties` and the gRPC `Molecule` call return the
  similarity fingerprint in hex when `fingerprint` is true.
- `mossflux ready` exits 0 when a server has loaded its databases: a health
  check for Docker.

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
