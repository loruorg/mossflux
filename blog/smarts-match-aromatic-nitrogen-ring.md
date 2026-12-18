---
description: Use [n] to run a SMARTS match on an aromatic nitrogen ring; [nX2;r6] finds pyridine-type N. Learn 7 patterns, check them by hand, then run them on a library.
faq:
  - answer: "Use [n] to match any aromatic nitrogen, or [#7;a] for the same atoms spelled with atomic number. Narrow it with [nX2] for pyridine-type nitrogen, [nH] for pyrrole-type, and r5 or r6 for ring size, as in [nX2;r6]. Capital [N] matches only aliphatic nitrogen."
    question: What is the SMARTS for an aromatic nitrogen?
  - answer: "Use [#7;R] to match a nitrogen in any ring, aromatic or not. It takes any nitrogen by atomic number and requires ring membership, so it hits piperidine and pyridine alike. For aromatic ring nitrogen alone, use [n]. For aliphatic ring nitrogen alone, use [N;R]."
    question: How do I match a nitrogen in any ring, aromatic or not?
  - answer: mossflux treats the two imidazole tautomers as two separate compounds, because it does no tautomer or salt handling. Canonicalise tautomers and salts with your own toolkit before ingestion. Then the [nH] and [nX2] atoms sit where you expect in every stored SMILES.
    question: Does mossflux treat the two imidazole tautomers as one compound?
  - answer: You can page through results by sending offset and limit in the POST /v1/substructure body, then raising offset by limit for each page. A limit refuses extra hits and never changes which molecules match. A search that passes timeout_ms returns an error, not a partial page.
    question: Can I page through a large result set?
image: /blog/smarts-match-aromatic-nitrogen-ring/featured-16c716a6cf9f.webp
image_alt: Illustration for How to match an aromatic nitrogen ring in SMARTS
publishDate: "2026-12-11"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/smarts-match-aromatic-nitrogen-ring#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q7544680\",\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q627\",\"@type\":\"Thing\",\"description\":\"chemical element, symbol N and atomic number 7; most abundant element in Earth atmosphere\",\"name\":\"Nitrogen\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nitrogen\",\"https://www.wikidata.org/wiki/Q627\",\"https://www.google.com/search?kgmid=/m/025s4ld\"]}],\"datePublished\":\"2026-12-11\",\"description\":\"Use [n] to run a SMARTS match on an aromatic nitrogen ring; [nX2;r6] finds pyridine-type N. Learn 7 patterns, check them by hand, then run them on a library.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Use [n] to match any aromatic nitrogen, or [#7;a] for the same atoms spelled with atomic number. Narrow it with [nX2] for pyridine-type nitrogen, [nH] for pyrrole-type, and r5 or r6 for ring size, as in [nX2;r6]. Capital [N] matches only aliphatic nitrogen.\"},\"name\":\"What is the SMARTS for an aromatic nitrogen?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Use [#7;R] to match a nitrogen in any ring, aromatic or not. It takes any nitrogen by atomic number and requires ring membership, so it hits piperidine and pyridine alike. For aromatic ring nitrogen alone, use [n]. For aliphatic ring nitrogen alone, use [N;R].\"},\"name\":\"How do I match a nitrogen in any ring, aromatic or not?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mossflux treats the two imidazole tautomers as two separate compounds, because it does no tautomer or salt handling. Canonicalise tautomers and salts with your own toolkit before ingestion. Then the [nH] and [nX2] atoms sit where you expect in every stored SMILES.\"},\"name\":\"Does mossflux treat the two imidazole tautomers as one compound?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can page through results by sending offset and limit in the POST /v1/substructure body, then raising offset by limit for each page. A limit refuses extra hits and never changes which molecules match. A search that passes timeout_ms returns an error, not a partial page.\"},\"name\":\"Can I page through a large result set?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2270\",\"@type\":\"Thing\",\"description\":\"hydrocarbon compound consisting of a 6-sided ring\",\"name\":\"Benzene\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Benzene\",\"https://www.wikidata.org/wiki/Q2270\",\"https://www.google.com/search?kgmid=/m/01c36\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q210390\",\"@type\":\"Thing\",\"description\":\"phenomenon providing chemical stability in resonating hybrids of cyclic organic compounds\",\"name\":\"Aromaticity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Aromaticity\",\"https://www.wikidata.org/wiki/Q210390\",\"https://www.google.com/search?kgmid=/m/01jsm7\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q408384\",\"@type\":\"Thing\",\"description\":\"chemical compound\",\"name\":\"Quinoline\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Quinoline\",\"https://www.wikidata.org/wiki/Q408384\",\"https://www.google.com/search?kgmid=/m/01t9z6\"]}],\"name\":\"How to match an aromatic nitrogen ring in SMARTS\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/3-ar7Wll6weVQAYkZE40XyDLapYtdrPs.webp\"},\"url\":\"https://mossflux.com/blog/smarts-match-aromatic-nitrogen-ring\"},{\"@id\":\"https://mossflux.com/blog/smarts-match-aromatic-nitrogen-ring#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q7544680\"},{\"@id\":\"https://www.wikidata.org/wiki/Q627\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"4. SMARTS - A Language for Describing Molecular Patterns - Daylight\",\"url\":\"https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html\"},{\"@type\":\"CreativeWork\",\"name\":\"The RDKit Book — The RDKit 2026.09.1 documentation\",\"url\":\"https://www.rdkit.org/docs/RDKit_Book.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Design · mossflux docs\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"Correctness · mossflux docs\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"CLI · mossflux docs\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"API · mossflux docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux docs\",\"url\":\"https://mossflux.com/docs/\"}],\"dateModified\":\"2026-12-11\",\"datePublished\":\"2026-12-11\",\"description\":\"Use [n] to run a SMARTS match on an aromatic nitrogen ring; [nX2;r6] finds pyridine-type N. Learn 7 patterns, check them by hand, then run them on a library.\",\"headline\":\"How to match an aromatic nitrogen ring in SMARTS\",\"image\":\"https://api.birchseek.com/m/3-ar7Wll6weVQAYkZE40XyDLapYtdrPs.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/smarts-match-aromatic-nitrogen-ring#webpage\"},\"keywords\":[\"smarts match aromatic nitrogen ring\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/smarts-match-aromatic-nitrogen-ring#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2270\"},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"},{\"@id\":\"https://www.wikidata.org/wiki/Q210390\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q408384\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":2628},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"numerical programming package for the Python programming language\",\"name\":\"NumPy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NumPy\",\"https://www.wikidata.org/wiki/Q197520\",\"https://www.google.com/search?kgmid=/m/021plb\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\",\"https://www.google.com/search?kgmid=/m/047gplc\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - smarts
  - cheminformatics
  - aromatic nitrogen
  - substructure search
  - pyridine
  - rdkit
title: How to match an aromatic nitrogen ring in SMARTS
---

**Every SMARTS match aromatic nitrogen ring query starts from `[n]` or `[#7;a]`, which match any aromatic nitrogen. Narrow it with `[nX2]` for pyridine-type nitrogen, `[nH]` for pyrrole-type, and `r5` or `r6` for ring size, as in `[nX2;r6]`. Capital `[N]` matches aliphatic nitrogen only, so it never hits an aromatic ring nitrogen.** The [Daylight SMARTS theory manual](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) defines these primitives.

Writing `N` to find pyridines or azoles in a compound library returns zero hits. Writing `c1ccncc1` returns hits that are hard to explain, such as quinolines and other fused rings when you wanted lone pyridines. Both results come from how SMARTS treats an aromatic ring nitrogen, and both have a fix.

After reading, you can pick the right pattern for pyridine-type, pyrrole-type or charged nitrogen, predict its hits by hand on any SMILES you hold, and run it exactly over a whole SMILES file.

> **Key Takeaways**
> - `[#7;a]` behaves like `[n]`; plain `[#7]` also matches aliphatic nitrogen, such as the nitrogen in methylamine.
> - Kekulé input such as `C1=CC=NC=C1` matches `[n]` after perception, but as a query it asks for aliphatic atoms.
> - `cn` matches the single bond between the rings of N-phenylpyrrole; `c:n` requires an aromatic bond.
> - Canonicalise salts and tautomers before ingestion, because mossflux stores each imidazole tautomer as a separate compound.

## Which SMARTS patterns match an aromatic nitrogen in a ring?

Seven SMARTS patterns cover an aromatic nitrogen in a ring, from the bare `[n]` to the ring-fusion test `[nR2]`. The [Daylight SMARTS manual](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) defines the primitives they use: `X<n>` counts total connections, `H<n>` the total hydrogen count, `R<n>` ring membership and `r<n>` ring size.

![Illustration for Which SMARTS patterns match an aromatic nitrogen in a ring?](/blog/smarts-match-aromatic-nitrogen-ring/image-1-e75f8a96af83.webp)

`X` includes implicit hydrogens. The nitrogen in pyrrole `c1cc[nH]c1` has two ring bonds plus one hydrogen, so it matches `[nX3]` as well as `[nH]`.

Here's how the seven compare, with one molecule each pattern hits and one it misses:

| Pattern | What it matches | Hits | Misses |
|---|---|---|---|
| `[n]` or `[#7;a]` | any aromatic nitrogen | pyridine `c1ccncc1` | piperidine `C1CCNCC1` |
| `[nX2]` | pyridine-type nitrogen, two connections and no hydrogen | pyridine | pyrrole `c1cc[nH]c1` |
| `[nX3]` and `[nH]` | pyrrole-type nitrogen | pyrrole | pyridine |
| `[n+]` | a positively charged aromatic nitrogen | N-methylpyridinium `C[n+]1ccccc1` | pyridine |
| `[n+][O-]` | the N-oxide form | pyridine N-oxide `[O-][n+]1ccccc1` | N-methylpyridinium |
| `[n;r5]` and `[n;r6]` | an aromatic nitrogen whose smallest ring has five or six members | `[n;r5]`: pyrrole, `[n;r6]`: pyridine | `[n;r5]`: pyridine, `[n;r6]`: pyrrole |
| `[nR2]` | an aromatic nitrogen in two rings, at the junction of a fused system | indolizine `c1ccn2cccc2c1` | quinoline `c1ccc2ncccc2c1` |

`[nH]` and `[nX3]` look alike but aren't the same: `[nH]` requires one hydrogen, while `[nX3]` requires three connections, so it also accepts a substituted nitrogen. In indolizine, `n2` opens one ring and closes into the other. In quinoline, the nitrogen sits in one ring only.

Combine primitives with `;` for a logical AND. It's the glue in almost every SMARTS match aromatic nitrogen ring query. `[nX2;r6]` means a pyridine-type nitrogen in a six-membered ring.

Applied to pyridine and pyrrole, `[nX2;r6]` hits pyridine and misses pyrrole on two tests at once: pyrrole's nitrogen carries a hydrogen, and it sits in a five-membered ring.

That's the pattern to reach for first in a SMARTS match aromatic nitrogen ring query aimed at pyridines. It's strict on purpose. If you'd rather catch every aromatic nitrogen, fall back to `[n]`, and if you only care about six-membered rings, keep `r6` and drop `X2`.

## Why does [N] miss pyridine while [#7] matches it?

`[N]` misses pyridine because capital letters in SMARTS mean aliphatic, and the ring nitrogen in pyridine is aromatic. In the terms of the [Daylight SMARTS manual](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html), `[#7]` tests atomic number only, so it matches aromatic and aliphatic nitrogen; `[n]` matches aromatic nitrogen alone.

Lower-case `a` is any aromatic atom, `A` any aliphatic atom, `c` aromatic carbon and `n` aromatic nitrogen.

Testing each primitive against pyridine (`c1ccncc1`) and methylamine (`CN`) gives a yes when the pattern matches at least one atom:

| SMARTS | Meaning | Pyridine | Methylamine |
|---|---|---|---|
| `[N]` | aliphatic nitrogen | no | yes |
| `[n]` | aromatic nitrogen | yes | no |
| `[#7]` | atomic number 7, any aromaticity | yes | yes |
| `[#7;a]` | atomic number 7 and aromatic | yes | no |
| `[#7;A]` | atomic number 7 and aliphatic | no | yes |
| `a` | any aromatic atom | yes | no |
| `A` | any aliphatic atom | no | yes |
| `c` | aromatic carbon | yes | no |
| `n` | aromatic nitrogen | yes | no |

`[#7]` says nothing about aromaticity, so it can't separate the two molecules. Adding `;a` or `;A` with the low-precedence AND restores that test, and `[#7;a]` then behaves like `[n]`.

The same case rule applies to carbon. `C` never matches a pyridine ring carbon, while `c` matches each of them. Check the case of every atom symbol first when a SMARTS match aromatic nitrogen ring query comes back empty. It's a quick check, and it rules out the cause behind the zero-hit `N` query.

A SMILES string is also a valid SMARTS, so the case rule applies to it as well. Used as a query, `c1ccncc1` requires six aromatic atoms in a ring.

The Kekulé form `C1=CC=NC=C1` requires six aliphatic atoms joined by alternating double bonds. As a query it asks for something different, even though the two strings describe the same molecule when read as SMILES.

## How do toolkits decide which atoms are aromatic?

Toolkits decide that a nitrogen is aromatic in a perception step that runs on the molecule before any SMARTS pattern is tested, so the result depends on the rules each toolkit applies. [The RDKit Book](https://www.rdkit.org/docs/RDKit_Book.html) says its perception code "uses a set of rules" instead of matching patterns of known aromatic systems.

The core rule is Hückel's 4N+2. The RDKit Book states: "A ring, or fused ring system, is considered to be aromatic if it obeys the 4N+2 rule." Each ring atom adds electrons to the count, and the number depends on its atom type and environment.

Pyridine-type nitrogen (`[nX2]`) sits in a ring double bond, carries no hydrogen and gives one electron. Its lone pair lies in the plane of the ring and stays out of the count.

Pyrrole-type nitrogen (`[nH]`) has three connections and gives two electrons from its lone pair.

Pyridine has six ring atoms at one electron each, which makes 6. Pyrrole has four carbons at one electron each plus 2 from nitrogen, which also makes 6. Both fit 4N+2 with N = 1.

The Kekulé form of pyridine, `C1=CC=NC=C1`, has no lower-case atoms, yet perception counts six electrons and marks the ring aromatic. [mossflux's design page](https://mossflux.com/docs/design) lists perception as a pipeline step before the path screen, so `[n]` matches that nitrogen and `[N]` does not.

Toolkits don't share one definition. The RDKit Book describes RDKit, Simple and MDL aromaticity models, and they can disagree, most visibly on fused ring systems. One SMARTS can therefore return different hits in different tools.

mossflux uses its own Hückel model, written in its own perception code. Its [correctness page](https://mossflux.com/docs/correctness) reports the comparison with RDKit: 114 of 114 queries agree in the RDKit differential.

When you compare SMARTS match aromatic nitrogen ring results across tools, run them on the same perceived input. If the hits differ, check the aromaticity model first and treat the difference as a model difference before suspecting the search.

Don't assume a SMARTS match aromatic nitrogen ring result from one toolkit carries over unchanged to another. A short test set of known molecules, like the table further down, makes those differences easy to spot.

## How do you combine nitrogen with ring size and fusion?

You combine an aromatic nitrogen with ring size and fusion in two ways: add `r<n>` or `R<n>` to the atom, or write the ring itself with ring-closure digits.

For six-membered rings, `a1aaaaa1` is any aromatic six-ring, so benzene `c1ccccc1` and pyridine `c1ccncc1` both match. `n1ccccc1` needs one nitrogen and five aromatic carbons: pyridine matches and benzene does not.

The pyridine ring inside quinoline `c1ccc2ncccc2c1` matches `n1ccccc1` too. Ring closure checks only the six ring atoms and ignores what's fused to them, which is why a pyridine query returns quinolines. That's the surprise from the opening. A ring-closure query doesn't mean this ring and nothing else; it means this ring, whatever's fused to it.

For five-membered azoles, `a1aaaa1` is any aromatic five-ring and `[n;r5]` is an aromatic nitrogen in a five-ring. Pyrrole `c1cc[nH]c1` and imidazole `c1c[nH]cn1` match both. Pyridine matches neither.

For fused systems, `R<n>` tests how many rings an atom belongs to. In indole `c1ccc2[nH]ccc2c1`, the nitrogen is in the five-membered ring only, so `[n;r5]` matches and `[nR2]` does not. Quinoline also misses `[nR2]`, because its two fusion atoms are carbons.

Ring-size and ring-count primitives depend on the ring set a toolkit perceives. Test `r` and `R` queries on a molecule whose answer you know before you trust them on a library.

Bonds between ring atoms need the same care. The [Daylight SMARTS manual](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) says that an omitted bond symbol between two atoms means "single or aromatic". So `cn` and `c:n` differ whenever a single bond joins an aromatic carbon to an aromatic nitrogen.

In N-phenylpyrrole `c1ccccc1-n1cccc1`, the bond between the rings is single: `cn` matches it and `c:n` does not. In pyrrole both queries match, because every bond between its carbons and its nitrogen is aromatic.

## Which molecules does each nitrogen pattern hit?

Each pattern hits a molecule when at least one ring nitrogen has the required aromaticity, charge, connection count, hydrogen count and ring size, worked out by hand from the SMILES of seven common heterocycles:

| Molecule | SMILES | `[N]` | `[n]` | `[nX2]` | `[nH]` | `[n+]` | `[n;r5]` | `[n;r6]` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Pyridine | `c1ccncc1` | no hit | hit | hit | no hit | no hit | no hit | hit |
| Pyrrole | `c1cc[nH]c1` | no hit | hit | no hit | hit | no hit | hit | no hit |
| Imidazole | `c1c[nH]cn1` | no hit | hit | hit | hit | no hit | hit | no hit |
| Pyrimidine | `c1cncnc1` | no hit | hit | hit | no hit | no hit | no hit | hit |
| Indole | `c1ccc2[nH]ccc2c1` | no hit | hit | no hit | hit | no hit | hit | no hit |
| Quinoline | `c1ccc2ncccc2c1` | no hit | hit | hit | no hit | no hit | no hit | hit |
| Pyridine N-oxide | `[O-][n+]1ccccc1` | no hit | hit | no hit | no hit | hit | no hit | hit |

Read the table one column at a time. `[N]` hits none of these molecules because every nitrogen in them is aromatic. That column's worth remembering: it's the zero-hit result from the opening. In pyridine N-oxide, the ring nitrogen carries the oxygen as a third connection, so `[nX2]` misses it while `[n+]` hits.

Imidazole as written has one `[nH]` nitrogen and one `[nX2]` nitrogen. The other N-H tautomer, `c1cnc[nH]1`, swaps them.

The yes or no for each pattern stays the same across the two imidazole forms. The ring atom a pattern anchors to changes, though, so a query that pins a position can answer differently for each form. That's why it's worth canonicalising tautomers before you rely on a SMARTS match aromatic nitrogen ring query that depends on position.

## How do you run a SMARTS match aromatic nitrogen ring query exactly in mossflux?

mossflux answers an aromatic-nitrogen SMARTS by running the pattern through a fixed pipeline and returning exactly the rows a brute-force scan returns. You can reach it from the shell or over HTTP.

To use the CLI, install from source with Rust 1.95 or later: `RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli`. There are no prebuilt binaries and no Python bindings.

Then run `mossflux substruct` on your SMILES file with the pattern `[nX2;r6]`, which selects pyridine-type nitrogen in six-membered rings. Take the argument order and flags from the [mossflux CLI docs](https://mossflux.com/docs/cli).

`--limit` caps only the printed hits, and the reported count stays exact. A successful run prints at most that many hit lines and a count that can be larger.

To send the same query to the server, start `mossflux serve` with `--db NAME=PATH`, then post to `/v1/substructure`:

```sh
curl -s http://localhost:8080/v1/substructure \
  -H 'content-type: application/json' \
  -d '{"smarts":"[nX2;r6]","limit":10,"offset":0,"timeout_ms":5000,"db":"mydb"}'
```

The fields are `smarts`, `limit`, `offset`, `timeout_ms` and `db`, as listed in the [API docs](https://mossflux.com/docs/api). `mydb` is whatever name you gave the database. A JSON body with a hit list means the query ran.

[mossflux's design page](https://mossflux.com/docs/design) gives the pipeline behind both calls: parse, perceive (rings and aromaticity), path screen, census and VF2 verify.

The [correctness page](https://mossflux.com/docs/correctness) describes the tests against a brute-force oracle, so there are no false negatives and no false positives.

Chirality is parsed and ignored. Salts and tautomers, such as imidazole N-H, must be handled before ingestion.

Subgraph matching is NP-complete, so a wildcard pattern such as `a~a~a~a` on large rings can be costly. The server's default deadline is 10 s and the maximum is 60 s. Past the deadline the answer is an error, never a partial list.

Set `timeout_ms` (or `--timeout` in the CLI) for any query you don't control. That includes a SMARTS match aromatic nitrogen ring query that someone else wrote.

[Try the demo](https://mossflux.com/#demo) to run `[nX2;r6]` against ChEMBL 37.

## Frequently asked questions

### What is the SMARTS for an aromatic nitrogen?

Use [n], or [#7;a] if you prefer to spell it with atomic number. Both match every aromatic nitrogen and no aliphatic one, and [nX2;r6] narrows the match to pyridine-type nitrogen in six-membered rings.

### How do I match a nitrogen in any ring, aromatic or not?

Use [#7;R], which takes any nitrogen by atomic number and requires ring membership. It hits piperidine and pyridine alike. For aromatic ring nitrogen alone, use [n]. For aliphatic ring nitrogen alone, use [N;R].

### Does mossflux treat the two imidazole tautomers as one compound?

As the [mossflux docs](https://mossflux.com/docs/) advise, canonicalise tautomers and salts with your own toolkit before ingestion. Then the [nH] and [nX2] atoms sit where you expect in every stored SMILES.

### Can I page through a large result set?

Send offset and limit in the POST /v1/substructure body, and raise offset by limit for each page, as the [API docs](https://mossflux.com/docs/api) describe. A limit refuses extra hits and never changes which molecules match. A search that passes timeout_ms returns an error, not a partial page.

## Run these patterns over your own compound library

Start with `[nX2;r6]` on your own SMILES file and check its hits by hand against the pyridine, pyrimidine and quinoline rows. Then widen to `[n]` or `[nR2]` and check again. If a hit surprises you, don't guess. Check, in order:

- the case of each atom symbol
- the ring size
- whether a fused ring is involved

Before you load the library, canonicalise salts and N-H tautomers such as imidazole, and set a timeout for any pattern you didn't write.

Install from source with `cargo install --git`. The code is free and open source under MIT OR Apache-2.0.

[Run it on your library](https://mossflux.com/#get), and read the [mossflux docs](https://mossflux.com/docs/) for the CLI, the API and the design.

## Sources

[4. SMARTS - A Language for Describing Molecular Patterns…](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) · [The RDKit Book — The RDKit 2026.09.1 documentation](https://www.rdkit.org/docs/RDKit_Book.html) · [Design · mossflux docs](https://mossflux.com/docs/design) · [Correctness · mossflux docs](https://mossflux.com/docs/correctness) · [CLI · mossflux docs](https://mossflux.com/docs/cli) · [API · mossflux docs](https://mossflux.com/docs/api) · [mossflux docs](https://mossflux.com/docs/)
