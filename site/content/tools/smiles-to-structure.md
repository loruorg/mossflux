---
title: "SMILES to structure converter: SVG and PNG"
h1: SMILES to structure
order: 1
description: Paste up to 50 SMILES and get their 2D structures. Download each drawing as SVG or PNG. The drawing runs in your browser and nothing is uploaded.
script: tools/smiles-to-structure.js
faq:
  - question: Are my molecules sent to a server?
    answer: "No. The page draws them in your browser, and no request contains your SMILES."
  - question: Can I draw many SMILES at once?
    answer: "Yes, up to 50, one on each line. Text after the first space is the name. It goes under the drawing and into the file name."
  - question: Why does my SMILES not draw?
    answer: "The usual reasons are a ring number that opens and never closes (`c1ccccc`), a bracket that is not closed, a chemical name in place of a SMILES, or a two-letter element outside brackets, such as `Na` in place of `[Na+]`."
  - question: Can I get a structure from a name?
    answer: "Not here. Find the compound in ChEMBL or PubChem, copy its SMILES, and paste it here."
  - question: Does it draw SMARTS patterns?
    answer: "No. A SMARTS is a query, and many of its atoms have no single element. To see what a SMARTS matches, run it in the [demo](/?q=S(%3DO)(%3DO)N&mode=sub#demo), which draws matching compounds."
related: [/tools/molecular-weight-calculator, /blog/smiles-vs-smarts-difference, /glossary]
---

Type one SMILES on each line. A name after a space is optional.

<form class="tool" id="tool">
<label for="smiles">SMILES, one on each line</label>
<textarea id="smiles" rows="4" spellcheck="false" autocapitalize="off">CC(=O)Oc1ccccc1C(=O)O aspirin
CN1C=NC2=C1C(=O)N(C(=O)N2C)C caffeine</textarea>
<div class="row"><button class="hi">Draw</button><button type="button" data-example='{"smiles":"Cc1ccc(NC(=O)c2ccc(CN3CCN(C)CC3)cc2)cc1Nc1nccc(-c2cccnc2)n1 imatinib"}'>Imatinib</button><button type="button" data-example='{"smiles":"OC[C@H]1OC(O)[C@H](O)[C@@H](O)[C@@H]1O glucose"}'>Glucose, with stereo</button></div>
<p role="alert" hidden></p>
</form>

<div class="drawings" id="out" data-md="skip" aria-live="polite"></div>

## What the drawing shows

Carbon atoms are the corners and ends of the lines, and hydrogens on carbon are left out. Other atoms show their symbol, with their hydrogens and charge. `@` and `@@` marks in the SMILES become wedge and dashed bonds.

SVG files stay sharp at any size, so use them for papers and slides. PNG files are 1280 by 880 pixels with a white background.

## How to read a SMILES string

A SMILES writes a molecule as text. Letters are atoms, `=` and `#` are double and triple bonds, parentheses hold branches, and a pair of equal digits closes a ring. Lowercase letters are aromatic atoms. Aspirin is `CC(=O)Oc1ccccc1C(=O)O`.

One molecule has many valid SMILES: `OCC` and `CCO` are both ethanol. To find a compound in a file however its SMILES is written, use [exact structure search](/docs/cli#exact-structure-exact).
