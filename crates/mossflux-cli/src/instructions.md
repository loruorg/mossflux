# mossflux for coding agents

How to search molecules with mossflux from a shell, an app or an AI agent.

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

## Choose an interface

| Task | Use |
| --- | --- |
| Try a search, or search ChEMBL 37 | The public demo: `https://api.mossflux.com`, no key |
| Give an agent search tools | MCP: `https://api.mossflux.com/mcp`, or `mossflux mcp` over your own file |
| Search one file from a shell or a script | The command line, with `--json` |
| Search from an app, or many times | `mossflux serve`: REST and MCP on port 8080, gRPC on 50051 |

The command line reads its file again on each run. For ChEMBL 37 that takes more than 30 seconds, so use the server for many searches.

## First request

```sh
curl -sG https://api.mossflux.com/v1/exact --data-urlencode 'smiles=OC(=O)c1ccccc1OC(C)=O'
```

```json
{"query":"OC(=O)c1ccccc1OC(C)=O","hits":[{"id":"CHEMBL25","smiles":"CC(=O)Oc1ccccc1C(=O)O"}],"count":1,"took_us":2077,"total":2896304}
```

Each search is a `GET` with query parameters or a `POST` with the same fields in JSON:

| Path | Required field | Finds |
| --- | --- | --- |
| `/v1/similarity` | `smiles` | Molecules with a score at or above `threshold` (default 0.7), or the `k` nearest |
| `/v1/substructure` | `smarts` | Molecules that contain the pattern |
| `/v1/exact` | `smiles` | The molecule itself, however its SMILES is written |
| `/v1/formula` | `formula` | Molecules with the formula, for example `C9H8O4` or `C6H4X2` |

`limit` caps the hit list (default 100, at most 1,000 on the demo) and `count` stays exact. All fields: https://mossflux.com/docs/api.md. OpenAPI: https://mossflux.com/openapi.json

To give a person a search to look at, make a link to the demo. `mode` is `sim`, `sub`, `exact` or `formula`:

`https://mossflux.com/?mode=sub&q=S(%3DO)(%3DO)N#demo`

## Connect the MCP server

```sh
claude mcp add --transport http mossflux https://api.mossflux.com/mcp
codex mcp add mossflux --url https://api.mossflux.com/mcp
```

Claude Code can also take the server and the mossflux skill as one plugin: `claude plugin install mossflux --marketplace loruorg/mossflux`. Other agents take the skill with `npx skills add loruorg/mossflux --yes`.

For your own library, let the client start the binary:

```json
{"mcpServers": {"mossflux": {"command": "mossflux", "args": ["mcp", "--db", "/path/to/library.smi"]}}}
```

The tools are `similarity_search`, `substructure_search`, `exact_search`, `formula_search`, `molecule_properties`, `get_molecule` and `list_databases`. They all only read.

## Install

No command asks a question. There is no configuration file, login or key.

```sh
curl -fsSL https://mossflux.com/install.sh | sh   # Linux x86-64 and arm64, macOS arm64
docker pull loruorg/mossflux                      # x86-64 and arm64
cargo install mossflux-cli                        # any other machine, with Rust 1.95 or later
```

On Windows x86-64, in PowerShell: `irm https://mossflux.com/install.ps1 | iex`

The script checks the SHA-256 sum and puts one file, `mossflux`, in `~/.local/bin`, or in `/usr/local/bin` for root. When that folder is not in your PATH, it prints the line that adds it. The Linux binaries need glibc 2.28 or later, so not Alpine, and the x86-64 binaries a CPU with AVX2.

For Python, `pip install mossflux` gives a library that searches inside your process, not this program: https://mossflux.com/docs/integrations/python.md. There is no npm, conda or Homebrew package.

## Search a file

Make a small library, one `SMILES name` on each line, and search it:

```sh
printf 'CC(=O)Oc1ccccc1C(=O)O aspirin\nCC(C)Cc1ccc(cc1)C(C)C(=O)O ibuprofen\nCCO ethanol\n' > library.smi

mossflux substruct --smiles library.smi --smarts 'C(=O)[OH]' --json
mossflux exact --smiles library.smi --query 'OCC' --json
mossflux formula --smiles library.smi --query 'C9H8O4' --json
mossflux similarity --smiles library.smi --query 'CC(=O)Oc1ccccc1' --knn 2 --json
```

Each query prints one line of JSON. This is the first one:

```json
{"query":"C(=O)[OH]","count":2,"hits":[{"id":"aspirin","smiles":"CC(=O)Oc1ccccc1C(=O)O"},{"id":"ibuprofen","smiles":"CC(C)Cc1ccc(cc1)C(C)C(=O)O"}]}
```

`--limit` caps the hits (default 20). Results go to stdout and progress to stderr. Exit code 0 is success, also with no hits. 1 is an error and 2 is a wrong flag. `mossflux search` does similarity search over fingerprints from another tool, in a chemfp FPS file.

## Serve a library

```sh
docker run -d --name mossflux -p 8080:8080 -v "$PWD:/data:ro" loruorg/mossflux serve --db /data/library.smi
curl -s --retry 60 --retry-delay 1 --retry-all-errors --fail localhost:8080/ready
curl -sG localhost:8080/v1/similarity --data-urlencode 'smiles=CCO' -d k=2
```

`/ready` answers 503 until the index is built. Plan about 2.5 KB of memory for each molecule. Flags, Compose and Kubernetes: https://mossflux.com/docs/deploy.md

## What goes wrong

- A query is a structure. mossflux has no name search, so turn "aspirin" into a SMILES first. A ChEMBL ID works with `get_molecule` or `/v1/databases/chembl/molecules/CHEMBL25`.
- URL-encode a SMILES or SMARTS in a query string: `#`, `+`, `;`, `<` and `>` are common in both. `curl -G --data-urlencode` does it, and a `POST` needs no encoding. An unencoded `#` cuts the query off without an error, so compare `query` in the reply with what you sent.
- A `POST` needs the header `content-type: application/json`.
- An unknown field or argument is an error that lists the known ones.
- A CSV file is not a SMILES file. Put a tab or a space between the columns.
- Isotopes and stereochemistry are ignored in each search.
- The server's fingerprints are its own. Do not mix its scores with RDKit scores.
- A search past its deadline returns status 408 and no hits. Raise `timeout_ms` (at most 15000 on the demo and 60000 by default on your own server), or use a more specific pattern.
- The public demo runs 4 searches at a time and returns at most 1,000 hits per request. Run your own server for bulk work.

Errors are `{"error": "..."}`, and the text says what to change.

## More

- Docs for agents: https://mossflux.com/llms.txt
- Source and issues: https://github.com/loruorg/mossflux
