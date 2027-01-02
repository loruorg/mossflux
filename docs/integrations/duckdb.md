# Search molecules in DuckDB with SQL

The mossflux extension for DuckDB adds SQL functions for SMARTS substructure, Tanimoto similarity, exact structure and formula.

```sql
INSTALL mossflux FROM community;
LOAD mossflux;

SELECT name, smiles
FROM 'compounds.parquet'
WHERE mossflux_substructure(smiles, 'C(=O)[OH]');
```

- `mossflux_substructure(smiles, smarts)`: true when the molecule contains the pattern.
- `mossflux_similarity(smiles, query)`: the Tanimoto similarity, from 0 to 1, over 2048-bit ECFP4-style fingerprints.
- `mossflux_same(smiles, query)`: true when both SMILES are the same molecule, without isotopes and stereochemistry.
- `mossflux_formula_matches(smiles, pattern)`: true when the formula matches, for example `C9H8O4` or `C6H4X2` ([patterns](../cli.md#formula-formula)).
- `mossflux_formula(smiles)`: the molecular formula.
- `mossflux_weight(smiles)`: the average molecular weight in g/mol.

A SMILES that does not parse gives NULL, so one bad row does not stop a query. A pattern or a query that does not parse
stops the statement with an error. So does a pattern that takes more than 10 seconds on one molecule.

## Examples

The 10 nearest molecules:

```sql
SELECT name, mossflux_similarity(smiles, 'CC(=O)Oc1ccccc1C(=O)O') AS score
FROM 'compounds.parquet'
ORDER BY score DESC
LIMIT 10;
```

Compounds that two tables share, however their SMILES are written. DuckDB joins on the formula first, and compares the
structures only when the formulas are equal:

```sql
SELECT a.name, b.name
FROM ours a
JOIN vendor b
  ON mossflux_formula(a.smiles) = mossflux_formula(b.smiles)
 AND mossflux_same(a.smiles, b.smiles);
```

## When to use the server

The functions read each molecule in each query and keep no index. For many searches over the same large library, the
[mossflux server](../deploy.md) or the [Python package](python.md) answers faster, because they index the library once.

The scores come from mossflux's own fingerprint and differ from RDKit's. The source is
[loruorg/mossflux-duckdb](https://github.com/loruorg/mossflux-duckdb), under MIT or Apache-2.0.
