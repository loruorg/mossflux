---
title: "Molecular formula search in ChEMBL"
h1: Molecular formula search
order: 4
description: Find the ChEMBL 37 compounds with a molecular formula. Ranges such as O2-6 and element classes such as X for any halogen work. Download hits as CSV.
script: tools/formula-search.js
faq:
  - question: Why does C9H8O4 find more than aspirin?
    answer: "A formula says how many atoms of each element there are, and not how they are connected. ChEMBL 37 has 41 compounds with the formula C9H8O4. To find aspirin only, search for its [exact structure](/?q=CC(%3DO)Oc1ccccc1C(%3DO)O&mode=exact#demo)."
  - question: How do I allow other elements?
    answer: "Add `R*`. An element that the formula does not name must be absent, and `R` stands for all of those. `C10H*N2R*` finds compounds with 10 carbons, 2 nitrogens and anything else."
  - question: Can I search my own compounds?
    answer: "Yes. Run `mossflux formula --smiles my.smi --query C6H4X2` on your own file. The [command line docs](/docs/cli#formula-formula) have the options."
  - question: How many hits can I download?
    answer: "Up to 1,000 from the public server. The count above the table is always the full number. Your own server returns up to 10,000 hits in one request, and you can raise that limit."
related: [/tools/molecular-weight-calculator, /docs/cli, /smarts-patterns]
---

Type a formula. The search runs over the 2,896,304 compounds of ChEMBL 37 on the public mossflux server.

<form class="tool" id="tool">
<label for="formula">Molecular formula</label>
<input id="formula" type="text" spellcheck="false" autocapitalize="off" autocomplete="off" value="C9H8O4">
<div class="row"><button class="hi">Search</button><button type="button" data-example='{"formula":"C8H10N4O2"}'>C8H10N4O2</button><button type="button" data-example='{"formula":"C6H4X2"}'>Dihalobenzenes</button><button type="button" data-example='{"formula":"C10-20H*N&gt;0F3R*"}'>10 to 20 C, some N, 3 F</button></div>
<p role="alert" hidden></p>
</form>

<div id="result" data-md="skip" hidden><p id="count" role="status"></p><div class="table" id="table" role="region" aria-label="Hits table"><table><thead><tr><th>ChEMBL ID</th><th>SMILES</th></tr></thead><tbody id="out"></tbody></table></div><div class="row"><button type="button" id="csv">Download CSV</button></div></div>

## How to write a formula

| Write | Finds |
| --- | --- |
| `C9H8O4` | Exactly these atoms and no other element |
| `C6H6O2-4` | 2 to 4 oxygens |
| `C6H*O>2` | Any number of hydrogens, more than 2 oxygens |
| `C6H4X2` | `X` is any halogen |
| `C5H*Q3` | `Q` is any element except carbon and hydrogen |
| `C20H*MR*` | `M` is any metal, `R*` allows every element that is not named |

Order does not matter: `O4C9H8` is the same search.
