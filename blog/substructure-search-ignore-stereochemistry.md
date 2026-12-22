---
description: Does substructure search ignore stereochemistry? Queries without stereo marks match both enantiomers, and tools differ on marked ones. Learn how to check hits.
faq:
  - answer: Your search returns both enantiomers because a query without stereo marks matches both enantiomers and both E/Z isomers. Stereo marks in a query count only if the tool honours them. The KNIME CDK node matches defined stereo, and ProteinIQ has a stereochemistry option.
    question: Why does my substructure search return both enantiomers?
  - answer: An exact substructure search does not necessarily respect stereochemistry, because exact describes the matching rule and says nothing about stereo. In mossflux that rule is topology only, so a search using the query C[C@H](N)C(=O)O, which carries a stereo mark, returns both alanine enantiomers.
    question: Does an exact substructure search respect stereochemistry?
  - answer: A hit limit or timeout cannot hide matches from the results you receive. A limit refuses a request instead of trimming its answer. A search that runs past its deadline returns an error and never a partial list, so a list that comes back is never cut short.
    question: Can a hit limit or timeout hide matches?
publishDate: "2026-12-22"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/substructure-search-ignore-stereochemistry#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q130850909\",\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q186011\",\"@type\":\"Thing\",\"description\":\"subdiscipline of chemistry about stereoisomers and the relative spatial arrangement of atoms\",\"name\":\"Stereochemistry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Stereochemistry\",\"https://www.wikidata.org/wiki/Q186011\",\"https://www.google.com/search?kgmid=/m/073vq\"]}],\"datePublished\":\"2026-12-22\",\"description\":\"Does substructure search ignore stereochemistry? Queries without stereo marks match both enantiomers, and tools differ on marked ones. Learn how to check hits.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Your search returns both enantiomers because a query without stereo marks matches both enantiomers and both E/Z isomers. Stereo marks in a query count only if the tool honours them. The KNIME CDK node matches defined stereo, and ProteinIQ has a stereochemistry option.\"},\"name\":\"Why does my substructure search return both enantiomers?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"An exact substructure search does not necessarily respect stereochemistry, because exact describes the matching rule and says nothing about stereo. In mossflux that rule is topology only, so a search using the query C[C@H](N)C(=O)O, which carries a stereo mark, returns both alanine enantiomers.\"},\"name\":\"Does an exact substructure search respect stereochemistry?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A hit limit or timeout cannot hide matches from the results you receive. A limit refuses a request instead of trimming its answer. A search that runs past its deadline returns an error and never a partial list, so a list that comes back is never cut short.\"},\"name\":\"Can a hit limit or timeout hide matches?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q7544680\",\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]}],\"name\":\"Does substructure search ignore stereochemistry?\",\"url\":\"https://mossflux.com/blog/substructure-search-ignore-stereochemistry\"},{\"@id\":\"https://mossflux.com/blog/substructure-search-ignore-stereochemistry#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q130850909\"},{\"@id\":\"https://www.wikidata.org/wiki/Q186011\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mossflux README\",\"url\":\"https://github.com/loruorg/mossflux\"},{\"@type\":\"CreativeWork\",\"name\":\"Substructure Search - KNIME Community Hub\",\"url\":\"https://hub.knime.com/egonw/extensions/org.openscience.cdk.knime.feature/latest/org.openscience.cdk.knime.nodes.sssearch.SSSearchNodeFactory\"},{\"@type\":\"CreativeWork\",\"name\":\"Getting Started with the RDKit in Python\",\"url\":\"https://www.rdkit.org/docs/GettingStartedInPython.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Chemical substructure search Online | ProteinIQ\",\"url\":\"https://proteiniq.io/app/chemical-substructure-search\"},{\"@type\":\"CreativeWork\",\"name\":\"Structure Search Types\",\"url\":\"https://www.stn.org/help/stnext/Building_the_Query/Using_Structures/Structure_Search_Types.htm\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux API docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux CLI docs\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux design\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com/#demo\"}],\"dateModified\":\"2026-12-22\",\"datePublished\":\"2026-12-22\",\"description\":\"Does substructure search ignore stereochemistry? Queries without stereo marks match both enantiomers, and tools differ on marked ones. Learn how to check hits.\",\"headline\":\"Does substructure search ignore stereochemistry?\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/substructure-search-ignore-stereochemistry#webpage\"},\"keywords\":[\"does substructure search ignore stereochemistry\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/substructure-search-ignore-stereochemistry#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q7544680\"},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":990},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"data structure for database query optimization at the expense of write and storage to maintain the index structure\",\"name\":\"Database index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Database_index\",\"https://www.wikidata.org/wiki/Q580427\",\"https://www.google.com/search?kgmid=/m/05q990\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\",\"https://www.google.com/search?kgmid=/m/047gplc\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - substructure search
  - stereochemistry
  - smiles
  - smarts
  - rdkit
  - cheminformatics
title: Does substructure search ignore stereochemistry?
---

Does substructure search ignore stereochemistry? Sometimes, and it depends on the tool.

A search of a compound library for an alanine-type fragment can return both enantiomers, or only one with no obvious reason. The outcome comes from two things: the stereo marks in your query and the options in your toolkit.

After reading, you'll be able to predict which hits a query returns for (S)- and (R)-alanine, and you'll know where to check stereo before you trust the list.

> **Key Takeaways**
> - In mossflux, exact means the same rows as a topology-only brute-force scan, not stereo-correct.
> - Stereo marks narrow the hits only in a tool that honours them; RDKit takes `useChirality=True` as an explicit argument.

## Does substructure search ignore stereochemistry in RDKit, CDK and STN?

Substructure search ignores stereochemistry in some tools and settings and honours it in others, and RDKit, CDK and STN each document their own rule.

[RDKit's Getting Started guide](https://www.rdkit.org/docs/GettingStartedInPython.html) shows chirality-aware matching as an explicit argument, `useChirality=True`, to `HasSubstructMatch`.

For the CDK node in KNIME, [the node's description](https://hub.knime.com/egonw/extensions/org.openscience.cdk.knime.feature/latest/org.openscience.cdk.knime.nodes.sssearch.SSSearchNodeFactory) says "The substructure search matches stereochemistry if defined."

ProteinIQ's [substructure search page](https://proteiniq.io/app/chemical-substructure-search) offers a "Match stereochemistry" setting, described as "optional stereochemistry matching."

The [STNext help table](https://www.stn.org/help/stnext/Building_the_Query/Using_Structures/Structure_Search_Types.htm) lists "Stereoisomers, charged, and isotopically labeled structures" as retrieved by the exact search type, and the family, closed substructure and substructure rows repeat the phrase.

Query L-alanine, `C[C@H](N)C(=O)O`, with the opposite-hand pattern `C[C@@H](N)C(=O)O`, and RDKit's two call forms differ:

```python
mol.HasSubstructMatch(query)                      # chirality not used
mol.HasSubstructMatch(query, useChirality=True)   # chirality compared
```

A stereo-free query such as `C(N)C(=O)O` doesn't carry any stereo for these options to compare.

## Does substructure search ignore stereochemistry marks like @, @@, / and \?

In a SMILES or SMARTS query, `@` and `@@` describe a tetrahedral atom, and `/` and `\` describe the direction of the single bonds beside a double bond. They're two separate kinds of stereo, and a matcher can honour one, both or neither.

The two alanine enantiomers differ only in `@` versus `@@`. Take `C[C@H](N)C(=O)O` as (S)-alanine and `C[C@@H](N)C(=O)O` as (R)-alanine. Against a library holding both, each query returns these hits:

| Query | Stereo-ignoring matcher | Stereo-honouring matcher |
|---|---|---|
| `C(N)C(=O)O` | (S) and (R) | (S) and (R) |
| `C[C@H](N)C(=O)O` | (S) and (R) | (S) only |
| `C[C@@H](N)C(=O)O` | (S) and (R) | (R) only |

A query with no marks doesn't constrain handedness, so it hits both enantiomers under any matcher. A marked query narrows the result only when the tool honours chirality.

For double-bond (E/Z) stereo, the marks sit on the single bonds next to `C=C`. Each `/` or `\` says on which side of the double bond the neighbouring atom lies. Take `F/C=C/F` as trans (E) and `F/C=C\F` as cis (Z).

Against a library holding both isomers, each query returns these hits:

| Query | Stereo-ignoring matcher | Stereo-honouring matcher |
|---|---|---|
| `FC=CF` | trans and cis | trans and cis |
| `F/C=C/F` | trans and cis | trans only |
| `F/C=C\F` | trans and cis | cis only |

## What should you do when stereochemistry matters in substructure search?

When stereochemistry matters, run the topology search in mossflux, then check chirality on the hits in a stereo-aware toolkit.

The path screen is a superset filter that never drops a match, so ignoring stereo keeps the screen valid, and the matcher confirms only graph topology.

The workflow has three steps:

1. Decide whether chirality, E/Z geometry or both matter for your query, and write the stereo marks into it.
2. Call `POST /v1/substructure` with `smarts`, `limit`, `offset` and `timeout_ms`, as the [mossflux API docs](https://mossflux.com/docs/api) list them. 
3. Check chirality on the returned rows in a toolkit that supports it. In RDKit, pass `useChirality=True` when you match the stereo-marked query against each hit.

With `C[C@H](N)C(=O)O` against a library holding both alanine enantiomers, step 2 returns both rows. Step 3 keeps the one whose chirality matches the query.

The [mossflux CLI docs](https://mossflux.com/docs/cli) say `--limit` caps only the printed hits, and the counts stay exact. The server caps hits at 10,000 per request.

Subgraph matching is NP-complete, which is why a deadline exists. The guide to setting a [substructure search hard deadline](https://mossflux.com/blog/substructure-search-hard-deadline) covers the values.

The guide to the [exact substructure search API](https://mossflux.com/blog/exact-substructure-search-api) covers the call in full, and you can [try the demo](https://mossflux.com/#demo) first.

## Frequently asked questions

### Why does my substructure search return both enantiomers?

A query without stereo marks matches both enantiomers and both E/Z isomers. Marks count only if the tool honours them: the [KNIME CDK node](https://hub.knime.com/egonw/extensions/org.openscience.cdk.knime.feature/latest/org.openscience.cdk.knime.nodes.sssearch.SSSearchNodeFactory) matches defined stereo, and [ProteinIQ](https://proteiniq.io/app/chemical-substructure-search) has a stereochemistry option.

### Does substructure search ignore stereochemistry in an exact search?

An exact substructure search respects stereochemistry only if its matching rule includes stereo. In [mossflux's design](https://mossflux.com/docs/design) that rule is topology only, so `C[C@H](N)C(=O)O` returns both alanine enantiomers.

### Can a hit limit or timeout hide matches?

No. In mossflux, `--limit` caps only the printed hits while the counts stay exact, and a search past its deadline returns an error, never a partial list.

## Run the topology search, then check stereo downstream

Install mossflux from source with `cargo install --git https://github.com/loruorg/mossflux mossflux-cli`, as given on [mossflux.com](https://mossflux.com/#demo), load your own SMILES file, and run your SMARTS to get the exact topology hits.

Pass that hit list through a stereo-aware filter in the toolkit you already use, and keep only the molecules whose chirality or E/Z geometry matches. Before you trust the list, check these points:

- Your query carries the stereo marks you meant: `@` or `@@` for chirality, `/` or `\` for E/Z.
- Your toolkit's stereo option is switched on, such as `useChirality=True` in RDKit.
- A few molecules you know by hand land on the right side of the filter.

For a first try on a real library, the public demo searches ChEMBL 37. [Run it on your library](https://mossflux.com/#get).

## Sources

[mossflux README](https://github.com/loruorg/mossflux) · [Getting Started with the RDKit in Python](https://www.rdkit.org/docs/GettingStartedInPython.html) · [Substructure Search - KNIME Community Hub](https://hub.knime.com/egonw/extensions/org.openscience.cdk.knime.feature/latest/org.openscience.cdk.knime.nodes.sssearch.SSSearchNodeFactory) · [Chemical substructure search Online | ProteinIQ](https://proteiniq.io/app/chemical-substructure-search) · [Structure Search Types](https://www.stn.org/help/stnext/Building_the_Query/Using_Structures/Structure_Search_Types.htm) · [mossflux API docs](https://mossflux.com/docs/api) · [mossflux design](https://mossflux.com/docs/design) · [mossflux · exact similarity search at billions of molecules…](https://mossflux.com/#demo). Every other source is linked where the article cites it.

Facts checked on 19 December 2026 against 9 sources.
