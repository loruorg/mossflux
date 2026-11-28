---
description: The SMARTS pattern for carboxylic acid is [CX3](=O)[OX2H1]. It rejects esters; a charge-aware variant adds carboxylates. Learn to run it over a library.
faq:
  - answer: "In SMARTS, @ and @@ do not mean R and S. They give the anticlockwise or clockwise order of an atom's neighbours as written, and they are not CIP R or S labels. A carboxylic acid has no stereocentre, and mossflux parses chirality and ignores it."
    question: Do @ and @@ in SMARTS mean R and S?
  - answer: "R2 does not mean the same ring query in every toolkit. Daylight's R<n> is based on the SSSR, while OpenEye's R<n> counts ring bonds. Check the definition in each toolkit before porting a ring-attached acid query from one to the other."
    question: Does R2 mean the same ring query in every toolkit?
  - answer: Mossflux does not handle tautomers of acids, so they need to be canonicalised before ingestion. An acid written as a different tautomer should be converted to its canonical form before the structures go in, because mossflux applies no tautomer handling of its own.
    question: Does mossflux handle tautomers of acids?
image: /blog/smarts-carboxylic-acid/featured-a05a7e959588.webp
image_alt: Illustration for Write a SMARTS pattern for carboxylic acid
publishDate: "2026-11-28"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/smarts-carboxylic-acid#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q134856\",\"@type\":\"Thing\",\"description\":\"oxoacid having the structure RC(=O)OH, used as a suffix in systematic name formation to denote the –C(=O)OH group including its carbon atom\",\"name\":\"Carboxylic acid\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Carboxylic_acid\",\"https://www.wikidata.org/wiki/Q134856\",\"https://www.google.com/search?kgmid=/m/01ts1\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q170409\",\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]}],\"datePublished\":\"2026-11-28\",\"description\":\"The SMARTS pattern for carboxylic acid is [CX3](=O)[OX2H1]. It rejects esters; a charge-aware variant adds carboxylates. Learn to run it over a library.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"In SMARTS, @ and @@ do not mean R and S. They give the anticlockwise or clockwise order of an atom's neighbours as written, and they are not CIP R or S labels. A carboxylic acid has no stereocentre, and mossflux parses chirality and ignores it.\"},\"name\":\"Do @ and @@ in SMARTS mean R and S?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"R2 does not mean the same ring query in every toolkit. Daylight's R\\u003cn\\u003e is based on the SSSR, while OpenEye's R\\u003cn\\u003e counts ring bonds. Check the definition in each toolkit before porting a ring-attached acid query from one to the other.\"},\"name\":\"Does R2 mean the same ring query in every toolkit?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Mossflux does not handle tautomers of acids, so they need to be canonicalised before ingestion. An acid written as a different tautomer should be converted to its canonical form before the structures go in, because mossflux applies no tautomer handling of its own.\"},\"name\":\"Does mossflux handle tautomers of acids?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q556\",\"@type\":\"Thing\",\"description\":\"chemical element with symbol H and atomic number 1\",\"name\":\"Hydrogen\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hydrogen\",\"https://www.wikidata.org/wiki/Q556\",\"https://www.google.com/search?kgmid=/m/02h9byz\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q101487\",\"@type\":\"Thing\",\"description\":\"Compound derived from an acid\",\"name\":\"Ester\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Ester\",\"https://www.wikidata.org/wiki/Q101487\",\"https://www.google.com/search?kgmid=/m/02mwl\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q104334\",\"@type\":\"Thing\",\"description\":\"chemical compound\",\"name\":\"Carbonic acid\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Carbonic_acid\",\"https://www.wikidata.org/wiki/Q104334\",\"https://www.google.com/search?kgmid=/m/0dkkj\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q170744\",\"@type\":\"Thing\",\"description\":\"class of organic compounds having structure RCOR´\",\"name\":\"Ketone\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Ketone\",\"https://www.wikidata.org/wiki/Q170744\",\"https://www.google.com/search?kgmid=/m/048zd\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q422899\",\"@type\":\"Thing\",\"description\":\"salt or ester of carbamic acid or N-substituted carbamic acid\",\"name\":\"Carbamate\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Carbamate\",\"https://www.wikidata.org/wiki/Q422899\",\"https://www.google.com/search?kgmid=/g/1q6hxq40_\"]}],\"name\":\"Write a SMARTS pattern for carboxylic acid\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/BE-RGtPJXmZOM0KzYd9Eku_vhm8iY8vE.webp\"},\"url\":\"https://mossflux.com/blog/smarts-carboxylic-acid\"},{\"@id\":\"https://mossflux.com/blog/smarts-carboxylic-acid#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q134856\"},{\"@id\":\"https://www.wikidata.org/wiki/Q170409\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mossflux docs\",\"url\":\"https://mossflux.com/docs/\"},{\"@type\":\"CreativeWork\",\"name\":\"CLI · mossflux docs\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"Design · mossflux docs\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"SMARTS Tutorial - Daylight\",\"url\":\"https://www.daylight.com/dayhtml_tutorials/languages/smarts/\"},{\"@type\":\"CreativeWork\",\"name\":\"Correctness · mossflux docs\",\"url\":\"https://mossflux.com/docs/correctness\"}],\"dateModified\":\"2026-11-28\",\"datePublished\":\"2026-11-28\",\"description\":\"The SMARTS pattern for carboxylic acid is [CX3](=O)[OX2H1]. It rejects esters; a charge-aware variant adds carboxylates. Learn to run it over a library.\",\"headline\":\"Write a SMARTS pattern for carboxylic acid\",\"image\":\"https://api.birchseek.com/m/BE-RGtPJXmZOM0KzYd9Eku_vhm8iY8vE.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/smarts-carboxylic-acid#webpage\"},\"keywords\":[\"smarts pattern for carboxylic acid\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/smarts-carboxylic-acid#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q556\"},{\"@id\":\"https://www.wikidata.org/wiki/Q101487\"},{\"@id\":\"https://www.wikidata.org/wiki/Q104334\"},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"},{\"@id\":\"https://www.wikidata.org/wiki/Q170744\"},{\"@id\":\"https://www.wikidata.org/wiki/Q422899\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":1048},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"data structure for database query optimization at the expense of write and storage to maintain the index structure\",\"name\":\"Database index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Database_index\",\"https://www.wikidata.org/wiki/Q580427\",\"https://www.google.com/search?kgmid=/m/05q990\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"numerical programming package for the Python programming language\",\"name\":\"NumPy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NumPy\",\"https://www.wikidata.org/wiki/Q197520\",\"https://www.google.com/search?kgmid=/m/021plb\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]},{\"@type\":\"Thing\",\"description\":\"ultra fast and sensitive sequence search and clustering suite\",\"name\":\"MMSeqs2\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q114840759\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"name\":\"chemfp - fast and portable fingerprint formats and tools\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q59265935\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - smarts
  - carboxylic acid
  - substructure search
  - cheminformatics
  - smiles
title: Write a SMARTS pattern for carboxylic acid
---

**The SMARTS pattern for carboxylic acid is `[CX3](=O)[OX2H1]`, which matches the neutral group only: a carbon with three connections, a double-bonded oxygen and a hydroxyl oxygen carrying one hydrogen. To catch carboxylates too, use `[CX3](=O)[OX1H0-,OX2H1]`. A bare `C(=O)O` isn't enough because nothing constrains the hydrogen on the single-bonded oxygen, so it also matches esters.**

A loose acid filter on a compound library pulls in carbamates along with the real hits. A strict one drops carboxylate salts.

After reading, you'll be able to build the acid pattern from its primitives, test it on single molecules and run it exactly over a whole library.

> **Key Takeaways**
> - Sodium acetate fails the protonated pattern, and only the charge-aware pattern finds its acetate oxygen.
> - Carbamic and carbonic acids pass `[CX3](=O)[OX2H1]`, but a recursive `$(...)` exclusion removes them.
> - The [mossflux docs](https://mossflux.com/docs/) state that mossflux returns the same rows as a brute-force scan, so its counts have no false negatives or false positives.
> - [mossflux's CLI reference](https://mossflux.com/docs/cli) says: "A timed-out search returns an error, never a partial list."

## What is the SMARTS pattern for carboxylic acid?

The SMARTS pattern for a protonated carboxylic acid is `[CX3](=O)[OX2H1]`, and each primitive does one job:

- `C` is an aliphatic carbon. The acid carbon is aliphatic even in benzoic acid, where only the ring carbons are aromatic.
- `X3` fixes the total connections at three, implicit hydrogens included: the two oxygens and one substituent. In formic acid that substituent is a hydrogen, so the carbon still counts three.
- `=O` is a double-bonded oxygen.
- `[OX2H1]` is an oxygen with two connections and one hydrogen: the carbon and the hydroxyl hydrogen.

The pattern matches `CC(=O)O` and `OC(=O)c1ccccc1`. It rejects the methyl ester `CC(=O)OC` and acetic anhydride `CC(=O)OC(=O)C`, because their single-bonded oxygens carry no hydrogen.

In the carboxylate pattern, implicit AND binds tighter than the comma. `OX1H0-,OX2H1` therefore reads as two whole alternatives: a one-connection anion with no hydrogen, or the neutral hydroxyl.

### Hydrogen and connectivity semantics

In a bare SMILES such as `C(=O)O`, organic-subset atoms get implicit hydrogens from their default valence. That gives the hydroxyl oxygen one hydrogen. SMARTS `H` counts those implicit hydrogens as well. `D` counts only explicit connections, so that hydroxyl oxygen is `D1` but `X2`.

`[OH]` fixes only the hydrogen count, while `[OX2H1]` also fixes the connections. Hydroxide, `[OH-]`, has one hydrogen and one connection, so `[OH]` matches it and `[OX2H1]` doesn't.

The [Daylight SMARTS tutorial](https://www.daylight.com/dayhtml_tutorials/languages/smarts/) explains why the bare pattern fails: a plain `C(=O)O` used as SMARTS puts no hydrogen constraint on the oxygen, because a SMILES is a valid SMARTS. In aspirin, `CC(=O)Oc1ccccc1C(=O)O`, it matches both the acetyl ester and the acid.

`[CX3](=O)[OX2H1]` matches only the acid in aspirin, since the ester oxygen has two heavy-atom neighbours and no hydrogen.

## How do you separate acids from carboxylates, esters and carbamic acids?

Three queries separate acids from their look-alikes. Each one returns a subset of the one before:

- `[CX3]=O` matches any carbonyl carbon: acids, esters, amides and ketones.
- `[CX3](=O)[OX2H1]` adds a hydroxyl oxygen. Esters and anhydrides fail it, because their single-bonded oxygen carries no hydrogen.
- `[CX3;!$(C(=O)([OX2H1])[N,O])](=O)[OX2H1]` also drops carbamic acid `NC(=O)O` and carbonic acid `OC(=O)O`, which both pass the second query.

The third query relies on a recursive `$(...)` exclusion. [Daylight's SMARTS tutorial](https://www.daylight.com/dayhtml_tutorials/languages/smarts/) covers the syntax in its Recursive SMARTS section.

Formic acid `OC=O` matches the second query, but a rule that demands a carbon neighbour, such as `C(C)`, drops it. Benzoic acid `OC(=O)c1ccccc1` matches too, and `[CX3](=O)([OX2H1])c` keeps only acids on aromatic carbon.

Carboxylate `CC(=O)[O-]` fails `[OX2H1]`, and the combined pattern `[CX3](=O)[OX1H0-,OX2H1]` matches both the neutral acid and the anion.

Sodium acetate, `CC(=O)[O-].[Na+]`, behaves the same way. The protonated pattern misses it, and the combined pattern finds the acetate oxygen.

Check the [mossflux API docs](https://mossflux.com/docs/api) before you send any of these patterns in a request.

## How do you run a SMARTS pattern for carboxylic acid over a whole library?

mossflux runs the acid pattern as an exact search over a SMILES file on the command line, a served database over REST, or its MCP tool. The options for each are in [mossflux's CLI reference](https://mossflux.com/docs/cli) and [API reference](https://mossflux.com/docs/api).

To scan a SMILES file, pass the pattern to `mossflux substruct`. Quote it so the shell leaves the brackets alone.

```sh
mossflux substruct library.smi '[CX3](=O)[OX2H1]' --limit 10
```

The count is always exact. `--limit` caps only the printed hits.

To query a served database, start `mossflux serve`, then post the query to `POST /v1/substructure`.

```sh
curl -X POST http://localhost:8080/v1/substructure \
  -H 'Content-Type: application/json' \
  -d '{"smarts":"[CX3](=O)[OX2H1]","limit":100,"timeout_ms":10000,"db":"chembl"}'
```

`offset` pages through results. A request returns at most 10,000 hits.

Over MCP, send `substructure_search` the same pattern.

The [mossflux design page](https://mossflux.com/docs/design) lists the pipeline: parse, perceive, path screen (a superset filter that never drops a match), census, then VF2 verify.

The [correctness page](https://mossflux.com/docs/correctness) documents the brute-force oracle and an RDKit differential in which 114 of 114 queries agree.

mossflux doesn't strip salts, handle tautomers or match stereochemistry, and it parses chirality and ignores it. Canonicalise carboxylate salts before ingestion, or add the charge-aware pattern `[CX3](=O)[OX1H0-,OX2H1]`.

To test the query before you load a library, [try the demo](https://mossflux.com/#demo).

## Frequently asked questions

### Do `@` and `@@` in SMARTS mean R and S?

No. The acid patterns in this article don't use chirality marks, and mossflux parses chirality but ignores it.

### Does `R2` mean the same ring query in every toolkit?

No. [Daylight's SMARTS theory manual](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) bases `R<n>` on the SSSR, while [OpenEye's SMARTS documentation](https://docs.eyesopen.com/toolkits/python/oechemtk/SMARTS.html) says its `R<n>` counts ring bonds. Check the definition before porting a ring-attached acid query.

### Does mossflux handle tautomers of acids?

No. mossflux doesn't handle tautomers or strip salts, so prepare your SMILES file before you load it.

## Run the acid query over your SMILES file

Run the smarts pattern for carboxylic acid against your own SMILES file. Canonicalise salts first, then run `[CX3]=O`, `[CX3](=O)[OX2H1]` and the acid query with the carbamic exclusion, and compare the exact count each one returns. Add `[CX3](=O)[OX1H0-,OX2H1]` if carboxylates belong in your count.

mossflux is free and open source, and it installs from source with `cargo install --git`. The [mossflux docs](https://mossflux.com/docs/) list the `substruct` options. [Run it on your library](https://mossflux.com/#get).

## Sources

[mossflux docs](https://mossflux.com/docs/) · [CLI · mossflux docs](https://mossflux.com/docs/cli) · [SMARTS Tutorial - Daylight](https://www.daylight.com/dayhtml_tutorials/languages/smarts/) · [Design · mossflux docs](https://mossflux.com/docs/design) · [Correctness · mossflux docs](https://mossflux.com/docs/correctness)
