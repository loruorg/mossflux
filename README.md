# mossflux

mossflux is an exact molecular search engine in Rust. It searches one library by
similarity (Tanimoto, Dice, Cosine or Tversky, threshold and kNN), SMARTS
substructure, exact structure and molecular formula. Every answer is exactly
what a brute-force scan returns. The SMILES and SMARTS parsers, ring and
aromaticity perception, screen and subgraph matcher are all written here, with
no external chemistry library and no `unsafe` code.

Docs: [mossflux.com/docs](https://mossflux.com/docs/). Live demo on ChEMBL 37:
[mossflux.com](https://mossflux.com/#demo).

## Key facts

- What it is: an exact molecular search engine. It searches a SMILES library by
  similarity, SMARTS substructure, exact structure and molecular formula.
- Price: free and open source (MIT or Apache-2.0). There is no account, no API
  key and no paid plan.
- Start: send a request to the public demo at `https://api.mossflux.com`, or
  search your own library: install the command line with
  `curl -fsSL https://mossflux.com/install.sh | sh` or run the Docker image
  `loruorg/mossflux`.
- Interfaces: command line, REST, gRPC and MCP, all in one binary.
- Main difference: every answer is exactly what a brute-force scan returns. The
  parsers and the matcher are its own Rust code, with no external chemistry
  library.

## Features

- Threshold and kNN similarity search with exact f64 scores, under Tanimoto,
  Dice, Cosine or Tversky. Asymmetric Tversky weights find the compounds a
  fragment was built into.
- BitBound pruning over a popcount-sorted arena, and an inverted bitmap index.
- Incremental append in memory with no rebuild and no change to any answer.
- Fingerprints of any width up to 65,472 bits, with folding to smaller widths.
- SMARTS search with recursive `$(...)`, a superset screen, an exact census
  layer and a VF2 matcher, all tested against a brute-force oracle.
- Ring and chain locks, so benzene need not match naphthalene.
- Exact structure search, which finds a compound however its SMILES is written.
- Molecular formula search with ranges (`C6H6O2-4`) and element classes
  (`C6H4X2` is a dihalobenzene).
- Hit lists as JSON, TSV, CSV or a SMILES file.
- Input over a size limit returns an error. A search can run under a deadline,
  and past it returns an error, never a partial list.
- Loads chemfp FPS (plain or gzip) and SMILES files (`.smi`, TSV, ChEMBL
  chemreps).
- A server with REST, gRPC and MCP (for AI agents) endpoints over SMILES
  databases. It computes its own ECFP4-style fingerprints, so a similarity query
  is a SMILES.

## Quick start

Serve a SMILES file (REST and MCP on 8080, gRPC on 50051):

```sh
docker run -p 8080:8080 -p 50051:50051 -v "$PWD/data:/data:ro" \
  loruorg/mossflux serve --db chembl=/data/chembl_37_chemreps.txt.gz

curl -sG localhost:8080/v1/substructure --data-urlencode 'smarts=c1ccc2[nH]ccc2c1' -d limit=5
```

Or install the CLI, one binary for Linux (x86-64, arm64) and macOS (arm64):

```sh
curl -fsSL https://mossflux.com/install.sh | sh
mossflux substruct --smiles my.smi --smarts 'C(=O)[OH]' --format tsv > hits.tsv
mossflux exact --smiles my.smi --query 'OC(=O)c1ccccc1OC(C)=O'
mossflux formula --smiles my.smi --query 'C6H4X2'
```

On Windows, in PowerShell: `irm https://mossflux.com/install.ps1 | iex`. With Rust 1.95 or later:
`cargo install mossflux-cli`. The archives and their SHA-256 sums are on the
[releases page](https://github.com/loruorg/mossflux/releases/latest).

In Python, with RDKit molecules and pandas columns: `pip install mossflux`
([docs](https://mossflux.com/docs/integrations/python)). For DataWarrior there is
a [plugin](https://mossflux.com/docs/integrations/datawarrior).

AI agents run `mossflux instructions`, which prints
[the guide for coding agents](https://mossflux.com/docs/agents). Connect the
public ChEMBL 37 server and install the skill:

```sh
claude mcp add --transport http mossflux https://api.mossflux.com/mcp   # Claude Code
codex mcp add mossflux --url https://api.mossflux.com/mcp               # Codex
npx skills add loruorg/mossflux --yes                                   # the skill, any agent
```

In Claude Code, `/plugin install mossflux --marketplace loruorg/mossflux`
installs both.

More: [Get started](https://mossflux.com/docs/), [CLI](https://mossflux.com/docs/cli),
[API](https://mossflux.com/docs/api), [Deploy](https://mossflux.com/docs/deploy).

## Results

ChEMBL 37 (2.9M compounds), exact on every query. Conditions:
[Benchmarks](https://mossflux.com/docs/benchmarks).

- Similarity vs FPSim2: 2.64x to 2.77x faster, 256-bit Morgan r=2,
  AMD EPYC 9645 VM, 1 thread against 1 worker, search only, median of 11.
- Similarity vs Arthor, per thread: 0.93 to 1.45 B molecules/s on an
  AVX2 `znver3` build, synthetic 50M 256-bit rows, against Arthor's published
  0.9 to 1.2. Arthor's 96-thread aggregate is not claimed.
- Substructure: 5.2 to 160 M molecules/s/thread over a 17-query battery,
  2M ChEMBL, 8 threads, EPYC 9645 VM, median of 3.

## Contributing

Build, test and dataset notes: [Development](https://mossflux.com/docs/development).
Exactness rules: [Correctness](https://mossflux.com/docs/correctness). The docs
are the Markdown files in [`docs/`](docs/). The site build is in
[`scripts/site/`](scripts/site/). Vulnerabilities: [SECURITY.md](SECURITY.md).
Pull requests: [CONTRIBUTING.md](CONTRIBUTING.md).

## Star History

<a href="https://gitdebt.com/loruorg/mossflux?ref=readme">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.gitdebt.com/api/repos/loruorg/mossflux/chart.svg?theme=dark&animate=1" />
    <img alt="Cumulative GitHub stars for loruorg/mossflux over time" src="https://api.gitdebt.com/api/repos/loruorg/mossflux/chart.svg?theme=light&animate=1" />
  </picture>
</a>

## Contributors

<a href="https://gitdebt.com/loruorg/mossflux?ref=readme">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.gitdebt.com/api/repos/loruorg/mossflux/stats/contributors.svg?theme=dark&animate=1" />
    <img alt="Everyone who has landed commits in loruorg/mossflux, ranked by commit count" src="https://api.gitdebt.com/api/repos/loruorg/mossflux/stats/contributors.svg?theme=light&animate=1" />
  </picture>
</a>

## Licence

`MIT OR Apache-2.0`, at your option. See [LICENSE-MIT](LICENSE-MIT) and
[LICENSE-APACHE](LICENSE-APACHE).
