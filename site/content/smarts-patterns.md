---
title: "SMARTS patterns for 74 functional groups and rings"
h1: SMARTS patterns for functional groups
label: SMARTS patterns
description: 74 tested SMARTS patterns for functional groups and rings, each with a match, a near miss and its number of ChEMBL 37 compounds. Text and CSV files.
faq:
  - question: Do these patterns work in RDKit?
    answer: "Yes. All 74 ran in RDKit 2026.03.2 and in mossflux on the same 96 test molecules, and both programs matched the same molecules. Other toolkits can differ on what counts as aromatic, so check the ring patterns there."
  - question: Why is my amine missing from the amine patterns?
    answer: "The patterns read the molecule as it is drawn. A protonated amine such as `C[NH3+]` has four connections, so `[NX3]` does not match it. Neutralize the molecules first, or write `[NX3,NX4+]`."
  - question: Why do two patterns find the same compound?
    answer: "A compound can hold several groups, and some patterns contain others. Each primary amide is also an amide, and each acrylamide is also an enone in this list."
  - question: Can I use the list in my own work?
    answer: "Yes. The counts come from ChEMBL 37, which is under CC BY-SA 3.0, so credit ChEMBL when you publish them."
schema:
  - "@type": Dataset
    "@id": https://mossflux.com/smarts-patterns#dataset
    name: SMARTS patterns for functional groups with ChEMBL 37 counts
    description: 74 SMARTS patterns for functional groups and rings. Each row has a molecule that matches, a molecule that does not, and the number of ChEMBL 37 compounds with a match.
    url: https://mossflux.com/smarts-patterns
    license: https://creativecommons.org/licenses/by-sa/3.0/
    creator: { "@id": https://mossflux.com/#organization }
    isBasedOn: https://www.ebi.ac.uk/chembl/
    distribution:
      - { "@type": DataDownload, encodingFormat: text/csv, contentUrl: https://mossflux.com/smarts-patterns.csv }
      - { "@type": DataDownload, encodingFormat: text/plain, contentUrl: https://mossflux.com/smarts-patterns.txt }
related: [/blog/smarts-query-writing-guide, /blog/smarts-pattern-amide-bond, /blog/smarts-carboxylic-acid, /blog/substructure-search-sulfonamide-smarts, /blog/smarts-match-aromatic-nitrogen-ring]
---

Copy a pattern, or download the whole list as a [text file](/smarts-patterns.txt) for `--smarts-file` or as [CSV](/smarts-patterns.csv). Each row has the number of ChEMBL 37 compounds with at least one match, out of 2,896,304, a molecule that the pattern matches and a similar one that it does not. The number links to that search in the demo.

To count all the groups in your own file:

```sh
curl -O https://mossflux.com/smarts-patterns.txt
mossflux substruct --smiles library.smi --smarts-file smarts-patterns.txt --count
```

{{> smarts-tables}}

## How the patterns were checked

Each pattern ran against its two example molecules and against the examples of all the other patterns, 96 molecules in total, in mossflux and in RDKit. Both programs gave the same result for every pair. The counts are exact: mossflux checks every compound that its index cannot rule out.

The patterns use only common SMARTS: element, connections (`X`), hydrogen count (`H`), charge, ring bonds (`@`) and recursion (`$(...)`). If a pattern finds too much or too little for your set, the [SMARTS writing guide](/blog/smarts-query-writing-guide) shows how to change it.
