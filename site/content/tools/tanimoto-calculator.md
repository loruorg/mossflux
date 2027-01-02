---
title: "Tanimoto similarity calculator for two SMILES"
h1: Tanimoto similarity calculator
label: Tanimoto calculator
order: 3
description: Paste two SMILES and get their Tanimoto, Dice and cosine similarity over ECFP4-style fingerprints, with the bit counts behind each score.
script: tools/tanimoto.js
faq:
  - question: What is a good Tanimoto score?
    answer: "It depends on the fingerprint. With this one, a random pair of ChEMBL 37 compounds reaches 0.3 about 7 times in 10,000, so a score of 0.5 already says that two molecules share a lot. [How to pick a cutoff](/blog/tanimoto-cutoff-similar-compounds) shows how to test one."
  - question: Why does RDKit give another score for the same pair?
    answer: "The bits differ. mossflux makes its own ECFP4-style fingerprint, and RDKit's Morgan fingerprint sets other bits. To score RDKit fingerprints, choose hex as the input and paste them from RDKit or from an FPS file."
  - question: Does a score of 1 mean the same molecule?
    answer: "No. It means that the two fingerprints have the same bits. Stereoisomers score 1 here, and so can long chains that differ only in length. [The article on Tanimoto 1.0](/blog/tanimoto-same-compound) has examples."
  - question: Can I score one molecule against many?
    answer: "Yes, with a similarity search. It compares your molecule with a whole library and returns every hit above a score, or the nearest ones. Try it in the [demo](/#demo) on ChEMBL 37."
related: [/blog/tanimoto-threshold-selection, /blog/tanimoto-vs-dice-coefficient, /blog/jaccard-tanimoto-coefficient]
---

Paste two SMILES. The public mossflux server makes a 2048-bit ECFP4-style fingerprint of each, and this page computes the scores from the bits.

<form class="tool" id="tool">
<label for="kind">Input</label>
<select id="kind"><option value="smiles">SMILES</option><option value="hex">Fingerprints in hex</option></select>
<label for="a">First molecule</label>
<input id="a" type="text" spellcheck="false" autocapitalize="off" autocomplete="off" value="CC(=O)Oc1ccccc1C(=O)O">
<label for="b">Second molecule</label>
<input id="b" type="text" spellcheck="false" autocapitalize="off" autocomplete="off" value="OC(=O)c1ccccc1O">
<div class="row"><button class="hi">Compare</button><button type="button" data-example='{"kind":"smiles","a":"CN1C=NC2=C1C(=O)N(C(=O)N2C)C","b":"Cn1cnc2c1c(=O)[nH]c(=O)n2C"}'>Caffeine and theobromine</button><button type="button" data-example='{"kind":"hex","a":"0f0f","b":"0ff0"}'>Two short fingerprints</button></div>
<p role="alert" hidden></p>
</form>

<div id="result" data-md="skip" hidden><dl class="scores"><div><dt>Tanimoto</dt><dd id="tanimoto"></dd></div><div><dt>Dice</dt><dd id="dice"></dd></div><div><dt>Cosine</dt><dd id="cosine"></dd></div></dl><p role="status"><span id="bits"></span> Tanimoto is <code id="sum"></code>.</p><div class="drawings" id="drawings"></div></div>

## How to calculate Tanimoto similarity

A fingerprint is a row of bits. Each bit says whether a small piece of structure is present. With `a` bits set in the first molecule, `b` in the second and `c` in both:

| Score | Formula |
| --- | --- |
| Tanimoto (Jaccard) | c / (a + b - c) |
| Dice | 2c / (a + b) |
| Cosine | c / √(a × b) |

All three run from 0 to 1. For the same pair, Dice is never below Tanimoto, so a cutoff for one does not work for the other. Dice = 2T / (1 + T) converts between them.

## Example by hand

Take the 16-bit fingerprints `0f0f` and `0ff0`. Each has 8 bits set, and 4 are set in both. Tanimoto is 4 / (8 + 8 - 4) = 0.3333. The command line gives the same answer:

```sh
mossflux tanimoto 0f0f 0ff0
```

```text
0.333333
```
