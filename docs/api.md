# API

`mossflux serve` answers similarity, substructure, exact structure and formula searches over REST, MCP and gRPC.

| Transport | Default address | Use |
| --- | --- | --- |
| REST (JSON) | `:8080` | Web apps, scripts, `curl` |
| MCP | `:8080/mcp` (HTTP), or `mossflux mcp` (stdio) | AI agents |
| gRPC | `:50051` | Services; schema in [`mossflux.proto`](../crates/mossflux-server/proto/mossflux.proto) |

Public demo (ChEMBL 37): REST and MCP at `https://api.mossflux.com`. No key.
The REST API has an [OpenAPI file](https://mossflux.com/openapi.json).
The examples on this page are its answers. Its limits are under
[Limits](#limits).

All three return the same answers. Counts are always exact. `limit` caps only
the hit list.

## Search semantics

- Similarity: a coefficient over a 2048-bit ECFP4-style fingerprint
  computed by mossflux from the SMILES. Four coefficients: `tanimoto`
  (default), `dice`, `cosine` and `tversky`. The hit set equals a brute-force
  scan. These bits are mossflux's own and do not match RDKit or other toolkits.
- Substructure: SMARTS subgraph match (a SMILES is a valid SMARTS). The hit
  set equals a brute-force match over every molecule. Hits are in database row
  order.
- Exact structure: the molecules equal to the query. A molecule that only
  contains the query does not match. Spelling does not matter: aromatic or
  Kekule rings, bracket or implicit hydrogens and any atom order find the same
  compound. Isotopes and stereochemistry are ignored.
- Formula: molecular formula with counts, ranges and element classes.
- Deadline: every substructure and exact search has one (default 10 s,
  maximum 60 s). Past it the answer is an error, never a partial list.

## Hit list formats

Every search endpoint takes `format` in the query string.

| `format` | Body | Content type |
| --- | --- | --- |
| `json` (default) | The full reply: hits, exact `count`, timings | `application/json` |
| `tsv` | `id`, `smiles`, and `score` for a similarity search | `text/tab-separated-values` |
| `csv` | The same columns, RFC 4180 | `text/csv` |
| `smi` | `SMILES<TAB>id`, no header: a Daylight SMILES file | `text/plain` |

```sh
curl -sG localhost:8080/v1/substructure --data-urlencode 'smarts=S(=O)(=O)N' \
  -d limit=10000 -d format=smi > hits.smi
```

A text format carries the hits only. The counts and timings stay in the JSON
reply. An error is always JSON. `limit` still caps the list. Raise
`--max-hits` to export more.

## REST

Requests take a JSON body (`POST`) or the same fields as query parameters
(`GET`). Prefer `POST` for a SMILES or SMARTS from a user: it needs no
encoding. In a query string, URL-encode it. `#`, `+`, `;`, `<` and `>` are
common in both, and an unencoded `#` cuts the rest of the query off. Each reply
has the `query` as the server read it.

An unknown field is an error that lists the known ones.

Errors are `{"error": "..."}`, and the text says what to change:

| Status | Meaning |
| --- | --- |
| 400 | Bad input: a SMILES that does not parse, a missing or unknown field, a `limit` that is too high |
| 404 | No such database, molecule or path. A wrong path also gets the list of endpoints |
| 405 | Wrong method. The `Allow` header has the right ones |
| 408 | The search passed its deadline. There are no hits |
| 503 | The databases are still loading |

### `GET /v1/databases`

```json
{"databases":[{"name":"chembl","molecules":2896304,"skipped":1515,
  "fingerprint":{"kind":"ecfp4","bits":2048},"build_ms":33254,
  "memory_bytes":5077756205,"ready":true}]}
```

### `POST /v1/similarity`

| Field | Default | Description |
| --- | --- | --- |
| `smiles` | required | Query molecule |
| `threshold` | 0.7 | Every molecule with score ≥ threshold, above 0 and at most 1 |
| `k` | | The `k` nearest molecules. With `threshold`, only those of them at or above it |
| `metric` | `tanimoto` | `tanimoto`, `dice`, `cosine` or `tversky` |
| `alpha`, `beta` | 1.0 | Tversky weights, 0 to 10, rounded to 0.001 |
| `limit` | 100 | Hits returned |
| `offset` | 0 | Hits skipped, best first |
| `db` | first | Database name |

Tversky weights the bits each side does not share: `alpha` the query's own
bits, `beta` the target's. With `beta` below `alpha` the search leans towards
molecules that contain the query, so a fragment finds the compounds built from
it. `alpha = beta = 1` is Tanimoto and `alpha = beta = 0.5` is Dice.

```sh
curl -s localhost:8080/v1/similarity \
  -H 'content-type: application/json' \
  -d '{"smiles":"CC(=O)Oc1ccccc1C(=O)O","threshold":0.5,"limit":1}'
```

```json
{"query":"CC(=O)Oc1ccccc1C(=O)O","metric":"tanimoto",
 "hits":[{"id":"CHEMBL25","smiles":"CC(=O)Oc1ccccc1C(=O)O","score":1.0}],
 "count":75,"took_us":32029,"scanned":1723729,"total":2896304}
```

`scanned` is the number of rows whose score was computed. BitBound skipped the
rest. `took_us` is server time, fingerprinting included.

### `POST /v1/substructure`

| Field | Default | Description |
| --- | --- | --- |
| `smarts` | required | Pattern |
| `limit` | 100 | Hits returned |
| `offset` | 0 | Hits skipped, for paging |
| `timeout_ms` | 10000 | Deadline, capped by the server |
| `lock_rings` | false | A ring of the query may not be part of a larger ring system |
| `lock_chains` | false | A chain atom of the query may not be a ring atom |
| `db` | first | Database name |

With `lock_rings`, benzene no longer matches naphthalene, and still matches
biphenyl. With `lock_chains`, hexane no longer matches cyclohexane. Both work
by adding a predicate to each query atom, so the answer stays exact.

```sh
curl -sG localhost:8080/v1/substructure --data-urlencode 'smarts=S(=O)(=O)N' -d limit=1
```

```json
{"query":"S(=O)(=O)N",
 "hits":[{"id":"CHEMBL501671",
   "smiles":"COc1cccc(CNC2(CCC(C)(C)C)C(=O)C(C3=NS(=O)(=O)c4cc(NS(C)(=O)=O)ccc4N3)=C(O)c3ccccc32)c1"}],
 "count":278371,"took_us":8718,"screened":278371,"total":2896304}
```

`screened` is the number of candidates left by the screen and census for the
exact matcher. When it equals `count`, the census answered the query exactly.

### `POST /v1/exact`

Returns the molecules equal to the query.

| Field | Default | Description |
| --- | --- | --- |
| `smiles` | required | The molecule |
| `limit` | 100 | Hits returned |
| `offset` | 0 | Hits skipped |
| `timeout_ms` | 10000 | Deadline, capped by the server |
| `db` | first | Database name |

```sh
curl -sG localhost:8080/v1/exact --data-urlencode 'smiles=OC(=O)c1ccccc1OC(C)=O'
```

```json
{"query":"OC(=O)c1ccccc1OC(C)=O",
 "hits":[{"id":"CHEMBL25","smiles":"CC(=O)Oc1ccccc1C(=O)O"}],
 "count":1,"took_us":2077,"total":2896304}
```

A database can hold the same compound more than once, under different ids or
different spellings, so `count` can be above 1.

### `POST /v1/formula`

| Field | Default | Description |
| --- | --- | --- |
| `formula` | required | The pattern |
| `limit` | 100 | Hits returned |
| `offset` | 0 | Hits skipped |
| `db` | first | Database name |

A term is an element symbol and a count: `C9H8O4` is exact. A count can be a
range (`O2-6`), a bound (`O<6`, `O>2`) or any number (`O*`). Four classes stand
for a set of elements: `X` any halogen, `Q` any heteroatom, `M` any metal, `R`
any element the pattern does not name. An element the pattern does not name
must be absent, so add `R*` to allow others.

| Pattern | Finds |
| --- | --- |
| `C9H8O4` | Aspirin and every other compound with that formula |
| `C6H6O2-4` | Two to four oxygens, nothing else but C and H |
| `C6H4X2` | A dihalobenzene, any two halogens |
| `C10-20H*N>0R*` | 10 to 20 carbons, any hydrogens, at least one nitrogen, anything else |

```sh
curl -sG localhost:8080/v1/formula -d formula=C9H8O4 -d limit=3
```

### `POST /v1/molecule`

Returns the formula, weight and counts of one SMILES. With
`"fingerprint": true` it also returns `fingerprint`: the 2048 bits that the
similarity search compares, in hex, as an [FPS file](cli.md#input-files) writes
them.

```json
{"formula":"C9H8O4","weight":180.159,"atoms":13,"heavy_atoms":13,"bonds":13,
 "rings":1,"aromatic_atoms":6,"fingerprint_bits_set":29}
```

### Other

| Path | Returns |
| --- | --- |
| `GET /v1/databases/{db}/molecules/{id}` | One stored molecule |
| `GET /health` | 200 when the process is up |
| `GET /ready` | 200 when every database is loaded, else 503 |

## MCP

Tools: `list_databases`, `similarity_search`, `substructure_search`,
`exact_search`, `formula_search`, `molecule_properties`, `get_molecule`.
Arguments are the REST fields. All tools only read. An unknown argument is an
error that lists the known ones.

Over HTTP, point the client at `http://HOST:8080/mcp` (streamable HTTP, JSON
responses). Claude Code and Codex:

```sh
claude mcp add --transport http mossflux https://api.mossflux.com/mcp
codex mcp add mossflux --url https://api.mossflux.com/mcp
```

The server speaks the stateless protocol 2026-07-28, and the versions with
`initialize` from 2024-11-05 to 2025-11-25. It keeps no session. A client
without an MCP library sends one request:

```sh
curl -s https://api.mossflux.com/mcp -H 'content-type: application/json' \
  -H 'accept: application/json, text/event-stream' \
  -H 'mcp-protocol-version: 2026-07-28' -H 'mcp-method: tools/call' -H 'mcp-name: exact_search' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{
    "name":"exact_search","arguments":{"smiles":"OC(=O)c1ccccc1OC(C)=O"},
    "_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28",
             "io.modelcontextprotocol/clientCapabilities":{}}}}'
```

The headers repeat the version, the method and the tool of the body. For
`tools/list`, leave `mcp-name` out.

Over stdio, the client starts the process:

```json
{"mcpServers": {"mossflux": {
  "command": "mossflux",
  "args": ["mcp", "--db", "chembl=/data/chembl_37_chemreps.txt.gz"]}}}
```

## gRPC

Service `mossflux.v1.Search`: `ListDatabases`, `Similarity`, `Substructure`,
`Exact`, `Formula`, `Molecule`. Zero values mean "default" (`k = 0` is a
threshold search, `threshold = 0` is 0.7, an empty `metric` is Tanimoto).
Status codes: `INVALID_ARGUMENT`, `NOT_FOUND`, `DEADLINE_EXCEEDED`,
`UNAVAILABLE`.

```sh
grpcurl -plaintext -import-path crates/mossflux-server/proto -proto mossflux.proto \
  -d '{"smarts":"c1ccncc1","limit":1}' localhost:50051 mossflux.v1.Search/Substructure
```

## Limits

`GET /` shows the limits of a running server. The public demo returns at most
1,000 hits per request, and its longest deadline is 15 s.

| Flag | Env | Default |
| --- | --- | --- |
| `--max-hits` | `MOSSFLUX_MAX_HITS` | 10,000 per request |
| `--timeout` | `MOSSFLUX_TIMEOUT` | 10 s |
| `--max-timeout` | `MOSSFLUX_MAX_TIMEOUT` | 60 s |
| `--max-concurrent` | `MOSSFLUX_MAX_CONCURRENT` | 4 searches at once; more wait |

Queries are limited to 4,096 bytes and request bodies to 64 KiB. An MCP batch
holds at most 16 messages. The parser limits for SMILES and SMARTS are in
[Design](design.md#limits-and-deadlines).
