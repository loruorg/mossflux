---
title: "mossflux vs the RDKit PostgreSQL cartridge"
h1: mossflux vs the RDKit PostgreSQL cartridge
label: RDKit cartridge
order: 4
article: true
description: "The RDKit cartridge searches molecules inside PostgreSQL. mossflux is a separate search server. Compare setup, joins, updates, stereo and result limits."
faq:
  - question: When do I need the cartridge?
    answer: "When a chemical search has to join with other tables, such as assays, users or stock, or when rows change all day and each change must show at once."
  - question: Can mossflux work next to PostgreSQL?
    answer: "Yes. Export the ID and SMILES columns to a file, start mossflux on it, and send the IDs that it returns back to PostgreSQL in a normal query."
  - question: How do I update a mossflux library?
    answer: "Write a new SMILES file and restart the server. It reads the whole file into memory at each start and answers 503 on `/ready` until it is done. The server has no insert or delete request."
  - question: Which operators match the mossflux endpoints?
    answer: "`m @> 'c1ccccc1'` is `/v1/substructure`, `%` and `<%>` are `/v1/similarity`, and `@=` is `/v1/exact`. The cartridge has no search by formula range. It has a function that returns the formula of a molecule."
  - question: Does either one use chirality?
    answer: "The cartridge ignores it by default and matches it after `set rdkit.do_chiral_sss=true`. mossflux always ignores it."
related: [/compare/rdkit, /docs/api, /blog/build-molecular-search-service]
---

The cartridge adds molecule types, operators and indexes to PostgreSQL, so a chemical search is one more condition in a SQL query. mossflux keeps a library in memory and answers over REST, gRPC and MCP. If your compounds already live in PostgreSQL and change often, start with the cartridge.

| | mossflux | RDKit cartridge |
| --- | --- | --- |
| Runs as | Its own server or command line | {{competitors.rdkitCartridge.form}} |
| Query language | JSON or URL parameters | SQL |
| Joins with other data | No | Yes |
| Insert, update, delete | Restart with a new file | Normal SQL statements |
| Survives a restart | Reads the SMILES file again | Tables and indexes stay on disk |
| Similarity | Tanimoto, Dice, cosine, Tversky | Tanimoto and Dice |
| Fingerprints | One, ECFP4-style | Morgan, feature Morgan, RDKit, atom pair, torsion, layered, MACCS |
| Substructure | SMARTS or SMILES | SMARTS as `qmol`, or a molecule |
| Chirality in a pattern | Ignored | Optional |
| Formula search with ranges | Yes | No |
| For AI agents | MCP server included | Through a database tool |
| License | MIT or Apache-2.0 | {{competitors.rdkitCartridge.license}} |

## Setup

For the cartridge you install PostgreSQL with the extension, load a table, convert the SMILES to molecules, and build an index for molecules and one for each fingerprint column:

```sql
create extension rdkit;
select * into mols from (select id, mol_from_smiles(smiles::cstring) m from raw_data) tmp where m is not null;
create index molidx on mols using gist(m);
select count(*) from mols where m @> 'c1[o,s]ncn1'::qmol;
```

For mossflux you point one container at the file:

```sh
docker run -p 8080:8080 -v "$PWD/data:/data:ro" loruorg/mossflux serve --db lib=/data/library.smi.gz
curl -sG localhost:8080/v1/substructure --data-urlencode 'smarts=c1[o,s]ncn1' -d limit=10
```

## Two differences in the answers

The `%` operator of the cartridge uses a cutoff from the setting `rdkit.tanimoto_threshold`, which is 0.5 until you change it for the session. In mossflux the threshold is part of each request, and the default is 0.7.

A long search also ends differently. PostgreSQL stops a query at `statement_timeout`, if you set one. On the mossflux server each substructure search has a deadline from the start: 10 seconds, or a value in the request up to 60.

## How we compared

The cartridge facts come from the [RDKit documentation](https://www.rdkit.org/docs/Cartridge.html), read in December 2026. Its timings are from an older desktop computer and smaller databases, and we have not run the two side by side, so this page has no speed numbers.
