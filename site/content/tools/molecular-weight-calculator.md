---
title: "Molecular weight and formula from SMILES"
label: Molecular weight
order: 2
description: Paste up to 100 SMILES and get the formula, average molecular weight, heavy atoms and rings of each. Download the table as CSV. Free, no account.
script: tools/molecular-weight.js
faq:
  - question: Is this the average or the exact mass?
    answer: "The average molecular weight, from standard atomic weights. It is the number for weighing a sample. The monoisotopic mass that a mass spectrometer measures is different: 180.042 for aspirin, against an average of 180.159."
  - question: Does it count hydrogens that are not in the SMILES?
    answer: "Yes. `CCO` gives C2H6O. The hydrogens follow from the normal valence of each atom, and from the count inside brackets, as in `[NH3+]`."
  - question: What happens with salts?
    answer: "Every part of the SMILES counts. Sodium acetate, `CC(=O)[O-].[Na+]`, gives C2H3NaO2 and 82.034. For the free acid, remove the part after the dot and the charge."
  - question: Are isotope labels included?
    answer: "No. `[13CH4]` gives the same 16.043 as methane."
  - question: Can I call it from a script?
    answer: "Yes. Send a GET request to `https://api.mossflux.com/v1/molecule?smiles=CCO`. It needs no key. The fields are in the [API docs](/docs/api#post-v1molecule)."
related: [/tools/smiles-to-structure, /tools/molecular-formula-search, /docs/api]
---

Type one SMILES on each line. A name after a space is optional. The SMILES go to the public mossflux server at `api.mossflux.com`.

<form class="tool" id="tool">
<label for="smiles">SMILES, one on each line</label>
<textarea id="smiles" rows="4" spellcheck="false" autocapitalize="off">CC(=O)Oc1ccccc1C(=O)O aspirin
CN1C=NC2=C1C(=O)N(C(=O)N2C)C caffeine</textarea>
<div class="row"><button class="hi">Calculate</button><button type="button" data-example='{"smiles":"OC[C@H]1OC(O)[C@H](O)[C@@H](O)[C@@H]1O glucose"}'>Glucose</button><button type="button" data-example='{"smiles":"CC(=O)[O-].[Na+] sodium acetate"}'>Sodium acetate</button></div>
<p role="alert" hidden></p>
</form>

<div id="result" data-md="skip" hidden><div class="table" role="region" aria-label="Weights table"><table><thead><tr><th>Molecule</th><th>Formula</th><th>Weight, g/mol</th><th>Heavy atoms</th><th>Rings</th><th>Aromatic atoms</th></tr></thead><tbody id="out"></tbody></table></div><div class="row"><button type="button" id="csv">Download CSV</button></div></div>

## How it is calculated

mossflux reads the SMILES, adds the hydrogens that the notation leaves out, and counts each element. The formula is in Hill order: carbon, hydrogen, then the other elements by name, with the charge at the end. The weight is the sum of the standard atomic weights, in grams per mole.

Rings is the number of independent rings, so naphthalene has 2. Heavy atoms are all atoms except hydrogen.

## On your own computer

Your own server gives the same numbers. Start mossflux on any SMILES file and call `/v1/molecule`:

```sh
curl -sG localhost:8080/v1/molecule --data-urlencode 'smiles=CC(=O)Oc1ccccc1C(=O)O'
```

```json
{"formula":"C9H8O4","weight":180.159,"atoms":13,"heavy_atoms":13,"bonds":13,
 "rings":1,"aromatic_atoms":6,"fingerprint_bits_set":29}
```
