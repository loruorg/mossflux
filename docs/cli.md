# CLI

The `mossflux` binary searches files from the shell and runs the server. Results go to stdout, diagnostics to stderr.

| Subcommand | Does |
| --- | --- |
| `similarity` | Similarity search of a SMILES file |
| `search` | Similarity search of an FPS file, with fingerprints from another tool |
| `substruct` | SMARTS search of a SMILES file |
| `exact` | Find a molecule itself in a SMILES file |
| `formula` | Molecular formula search of a SMILES file |
| `serve` | REST, gRPC and MCP server ([Deploy](deploy.md)) |
| `mcp` | MCP server over stdio ([API](api.md#mcp)) |
| `ready` | Exit 0 when a running server has loaded its databases, else 1 |
| `info` | Statistics of an FPS file |
| `tanimoto` | Similarity of two hex fingerprints |
| `bench` | Similarity throughput ([Benchmarks](benchmarks.md#reproduce)) |
| `substruct-bench` | Substructure build time, memory and latency |
| `instructions` | The [guide for coding agents](../crates/mossflux-cli/src/instructions.md), as Markdown |

Exit code 0 is success (also on a closed pipe), 1 is an error, 2 is a usage
error. `mossflux <subcommand> --help` shows every flag. No command asks a
question.

## JSON output

Every search takes `--json`, short for `--format json`. Each query prints one
object on one line:

```sh
printf 'CCO ethanol\nCC(=O)O acetic_acid\n' > my.smi
mossflux substruct --smiles my.smi --smarts '[OH]' --json
```

```json
{"query":"[OH]","count":2,"hits":[{"id":"ethanol","smiles":"CCO"},{"id":"acetic_acid","smiles":"CC(=O)O"}]}
```

`count` is exact and `--limit` caps `hits`. With `--count` there is no `hits`.
The hits of `similarity` also have a `score`. `search` prints no `query`, and its
hits have `id` and `score`.

## Similarity over SMILES: `similarity`

```sh
mossflux similarity --smiles my.smi --query 'CCCO' --knn 2
mossflux similarity --smiles my.smi -q 'CCCO' -q 'CC(=O)OC' --threshold 0.5 --format tsv
```

The scores are those of the server: 2048-bit ECFP4-style fingerprints that
mossflux computes from the SMILES. Each run computes them again, so give one run
all its queries.

| Flag | Default | Description |
| --- | --- | --- |
| `-q`, `--query` | required | Query SMILES. Repeat the flag for more queries |
| `-t`, `--threshold` | 0.7, or none with `--knn` | Return every row with score ≥ t |
| `-k`, `--knn` | | Return the k nearest rows. With `--threshold`, only those of them at or above it |
| `--metric` | `tanimoto` | `tanimoto`, `dice`, `cosine` or `tversky` |
| `--alpha`, `--beta` | 1.0 | Tversky weights, 0 to 10 |
| `--count` | | Print only the count of each query |

The file and output flags are those of `substruct`.

## Similarity over fingerprints: `search`

```sh
mossflux search --fps data/chembl_37.fps.gz --query-id CHEMBL153534 --threshold 0.9 --limit 5
```

```text
loaded 2,897,819 fingerprints × 2048 bits in 4.42s (656239 mol/s)
1 hits in 13.012 ms (showing 1)
  1.0000  CHEMBL153534
```

| Flag | Default | Description |
| --- | --- | --- |
| `-f`, `--fps` | required | FPS file, plain or gzip |
| `--query-id` | | Query by id: the first record with that id |
| `--query-index` | | Query by record number: the 0-based position in the file |
| `--query` | | Query by hex fingerprint, at the file's width |
| `-t`, `--threshold` | 0.7 | Return every row with score ≥ t |
| `-k`, `--knn` | | Return the k nearest rows instead. Ties go to the lower popcount, then the earlier record |
| `--metric` | `tanimoto` | `tanimoto`, `dice`, `cosine` or `tversky` |
| `--alpha`, `--beta` | 1.0 | Tversky weights, 0 to 10 |
| `-l`, `--limit` | 20 | Hits printed. The count is always exact |
| `--format` | `text` | `text`, `tsv` or `json` |

Give one query flag. The file is loaded into memory on each run.

`--metric tversky --alpha 1 --beta 0.1` leans towards rows that contain the
query: the bits only the target has barely count. `--alpha 1 --beta 1` is
Tanimoto, `--alpha 0.5 --beta 0.5` is Dice.

## Substructure: `substruct`

```sh
mossflux substruct --smiles data/chembl_37_chemreps.txt.gz \
  --smarts 'c1ccc2ccccc2c1' --smarts '[NX3;!$(NC=O)]' --count --timeout 30
mossflux substruct --smiles my.smi --smarts 'C(=O)[OH]' --format tsv > hits.tsv
```

Each run builds the index in memory, so give one run all its queries.

| Flag | Default | Description |
| --- | --- | --- |
| `-s`, `--smiles` | required | SMILES file, plain or gzip |
| `-q`, `--smarts` | | Query. Repeat the flag for more queries |
| `--smarts-file` | | One query per line. Blank lines and lines that start with `#` are skipped |
| `-l`, `--limit` | 20 | Hits printed per query. The count is always exact |
| `--count` | | Print only the count of each query |
| `--timeout` | none | Seconds per query. Past it: an error and no hits |
| `--strict` | | Fail on a row that does not parse. Default: skip the row and report it |
| `--max-mols` | all | Rows read from the file |
| `--threads` | 0 (all cores) | Threads for the build and the verify stage |
| `--smiles-col`, `--id-col` | auto | 1-based columns. `--id-col 0` uses the line number as the id |
| `--lock-rings` | | A ring of the query may not be part of a larger ring system: benzene stops matching naphthalene |
| `--lock-chains` | | A chain atom of the query may not be a ring atom: hexane stops matching cyclohexane |
| `--format` | `text` | `text`, `tsv` or `json` |

Subgraph matching is NP-complete: a short query can take exponential time. Set
`--timeout` for queries that you do not control.

## Exact structure: `exact`

Finds the molecules equal to the query. A molecule that only contains the query
does not match.

```sh
mossflux exact --smiles data/chembl_37_chemreps.txt.gz --query 'OC(=O)c1ccccc1OC(C)=O'
```

```text
1 hits for OC(=O)c1ccccc1OC(C)=O in 0.412 ms (showing 1)
  CHEMBL25  CC(=O)Oc1ccccc1C(=O)O
```

This query is aspirin written backwards, and it finds the stored spelling.
Aromatic or Kekule rings, bracket or implicit hydrogens and the order of salt
components make no difference. Isotopes and stereochemistry are ignored, so
`[13C]` and `[C@H]` match their plain forms.

The file and output flags are those of `substruct`, `--count` too. `exact` also
takes `-q`, `--query` (repeatable) and `--timeout`.

## Formula: `formula`

```sh
mossflux formula --smiles data/chembl_37_chemreps.txt.gz --query C9H8O4 --count
mossflux formula --smiles my.smi -q 'C6H4X2' -q 'C10-20H*N>0R*'
```

A term is an element symbol and a count. `C9H8O4` is exact: an element the
pattern does not name must be absent.

| Count form | Means |
| --- | --- |
| `O3` | exactly 3 |
| `O` | exactly 1 |
| `O2-6` | 2 to 6 |
| `O<6`, `O>2` | fewer than 6, more than 2 |
| `O*` | any number, 0 included |

| Class | Stands for |
| --- | --- |
| `X` | any halogen |
| `Q` | any heteroatom (not C, not H) |
| `M` | any metal |
| `R` | any element the pattern does not name |

`H*` allows any number of hydrogens and `R*` allows elements the pattern does
not name. This command builds no substructure index: it reads the file and
counts elements.

## Input files

A SMILES file is split on tabs, or on spaces if a line has no tab. Without
`--smiles-col`, the columns are found in this order:

1. A `.smi`, `.smiles`, `.ism` or `.can` file (also `.gz`): SMILES, then name.
2. A first line with a `smiles` or `canonical_smiles` column is a header. The
   first other column is the id. ChEMBL chemreps files use this layout.
3. One column is a bare SMILES. Two or more columns are `ID SMILES`.

A row with no id uses its line number. A comma is not a separator: a CSV file is
an error, so change its commas to tabs first.

An FPS file is the [chemfp FPS format](https://chemfp.com/fps_format/): an
optional `#num_bits=` header, then `<hex>\t<id>` per line. Widths up to 65,472
bits are accepted.

## Other subcommands

`info` loads an FPS file and prints its statistics:

```sh
mossflux info --fps data/chembl_37.fps.gz
```

```text
loaded 2,897,819 fingerprints × 2048 bits in 4.40s (659071 mol/s)
fingerprints : 2,897,819
width        : 2048 bits (32 u64 lanes)
memory        : 707.5 MiB (fingerprints)
popcount      : min 1, median 51, mean 52.5, max 249
```

`tanimoto` compares two hex fingerprints, under `--metric` if you give one:

```sh
mossflux tanimoto 0f0f 0ff0
```

```text
0.333333
```

`serve` and `mcp` take the flags in [Deploy](deploy.md#configuration).
`bench` and `substruct-bench` are in [Benchmarks](benchmarks.md#reproduce).
