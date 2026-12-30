# Search molecules in Python with RDKit and pandas

The mossflux Python package searches SMILES, RDKit molecules and pandas columns inside your process, with every match in the answer.

```sh
pip install mossflux
```

Wheels are for Python 3.10 and later on Linux, macOS and Windows, for x86-64 and arm64. The package needs no other
package. RDKit, pandas and NumPy are used only when you pass their objects.

## Search a DataFrame

```python
import mossflux
import pandas as pd

df = pd.read_csv("compounds.csv")
library = mossflux.Library(df["smiles"], ids=df["name"])

acids = library.substructure("C(=O)[OH]")
df.iloc[acids.rows]
```

`Library` takes any list of SMILES strings or RDKit `Mol` objects. A row that does not parse is skipped, and
`library.skipped` lists its position. Plan about 2.5 KB of RAM for each molecule.

- `library.substructure(smarts)`: every molecule that contains the pattern, in input order.
- `library.similar(smiles, 0.7)`: every molecule with a score of 0.7 or more, best first.
- `library.similar(smiles, k=10)`: the 10 nearest molecules.
- `library.exact(smiles)`: the molecule itself, in any spelling.
- `library.formula("C6H4X2")`: every molecule that matches a [formula pattern](../cli.md#formula-formula).

An answer is a list of hits with `id`, `smiles`, `score` and `row`. `hits.to_pandas()` makes a DataFrame, and
`hits.count` is the exact number of matches.

`substructure` takes `lock_rings`, `lock_chains` and `timeout` in seconds. Past the timeout it raises `TimeoutError` and
gives no partial list. `similar` takes `metric` (`tanimoto`, `dice`, `cosine` or `tversky`) and the Tversky weights
`alpha` and `beta`.

`mossflux.Library.from_file("chembl_37_chemreps.txt.gz")` reads a SMILES file, plain or gzip.

## Search RDKit fingerprints

`Library.similar` uses mossflux's own 2048-bit ECFP4-style fingerprint, so its scores differ from RDKit's. To keep
RDKit's scores, index RDKit's fingerprints:

```python
from rdkit import Chem
from rdkit.Chem import rdFingerprintGenerator

morgan = rdFingerprintGenerator.GetMorganGenerator(radius=2, fpSize=2048)
fingerprints = [morgan.GetFingerprint(Chem.MolFromSmiles(s)) for s in df["smiles"]]
index = mossflux.Fingerprints.from_rdkit(fingerprints, ids=df["name"])

index.similar(fingerprints[0], 0.7)
index.similar(fingerprints[0], k=20, metric="dice")
```

The package tests compare these scores with RDKit's `BulkTanimotoSimilarity`: they are equal, bit for bit.
`mossflux.Fingerprints` also takes a packed `uint8` array from NumPy, and `Fingerprints.from_fps` reads chemfp FPS files.

## Search a server

`Server` has the same searches over the [REST API](../api.md). Without an address it uses the public demo with ChEMBL 37:

```python
chembl = mossflux.Server()
hits = chembl.substructure("c1ccc2[nH]ccc2c1", limit=20)
hits.count   # all matches in ChEMBL
hits.ids     # the first 20
```

For your own compounds, [start a server](../deploy.md) and pass its address: `mossflux.Server("http://localhost:8080")`.

The source is [loruorg/mossflux-python](https://github.com/loruorg/mossflux-python), under MIT or Apache-2.0.
