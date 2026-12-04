---
description: "Substructure search sulfonamide SMARTS: use S(=O)(=O)N or [SX4](=O)(=O)[NX3]. Learn what each form misses, then run it on ChEMBL 37 with exact row counts."
faq:
  - answer: "Require carbon on sulfur and ban a carbonyl on nitrogen with the SMARTS [#6][SX4](=O)(=O)[NX3;!$(N-C=O)]. The carbon requirement drops sulfamides and the recursive $(N-C=O) clause drops sulfonylureas. It also drops acylsulfonamides, so check hits against your definition. The Daylight SMARTS manual defines recursive SMARTS."
    question: How do I leave out sulfamides, sulfonylureas and acylsulfonamides?
  - answer: "Use the SMARTS [#6][SX4](=O)(=O)[NX3;H2], which requires two hydrogens on nitrogen. The H2 primitive is a total hydrogen count, so it separates NH2 from NHR and NR2. The rest of the pattern is the sulfonamide core: carbon on a four-connected sulfur with two double-bonded oxygens, bonded to a three-connected nitrogen."
    question: How do I find only primary sulfonamides?
  - answer: "Agreement with RDKit is stated only for the RDKit differential, where 114 of 114 queries agree. Don't generalise it beyond that. RDKit documents its own SMARTS parsing and aromaticity model separately. mossflux's fingerprints are its own and not RDKit-compatible, which doesn't affect substructure matching."
    question: Does a match in mossflux mean RDKit would agree?
image: /blog/substructure-search-sulfonamide-smarts/featured-1d8388f06198.webp
image_alt: "Illustration for Substructure search: Write a sulfonamide SMARTS"
publishDate: "2026-12-04"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/substructure-search-sulfonamide-smarts#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q130850909\",\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q7544680\",\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q3208529\",\"@type\":\"Thing\",\"description\":\"class of chemical compounds: amides of sulfonic acids\",\"name\":\"Sulfonamide\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Sulfonamide\",\"https://www.wikidata.org/wiki/Q3208529\",\"https://www.google.com/search?kgmid=/m/0117wz5l\"]}],\"datePublished\":\"2026-12-04\",\"description\":\"Substructure search sulfonamide SMARTS: use S(=O)(=O)N or [SX4](=O)(=O)[NX3]. Learn what each form misses, then run it on ChEMBL 37 with exact row counts.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Require carbon on sulfur and ban a carbonyl on nitrogen with the SMARTS [#6][SX4](=O)(=O)[NX3;!$(N-C=O)]. The carbon requirement drops sulfamides and the recursive $(N-C=O) clause drops sulfonylureas. It also drops acylsulfonamides, so check hits against your definition. The Daylight SMARTS manual defines recursive SMARTS.\"},\"name\":\"How do I leave out sulfamides, sulfonylureas and acylsulfonamides?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Use the SMARTS [#6][SX4](=O)(=O)[NX3;H2], which requires two hydrogens on nitrogen. The H2 primitive is a total hydrogen count, so it separates NH2 from NHR and NR2. The rest of the pattern is the sulfonamide core: carbon on a four-connected sulfur with two double-bonded oxygens, bonded to a three-connected nitrogen.\"},\"name\":\"How do I find only primary sulfonamides?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Agreement with RDKit is stated only for the RDKit differential, where 114 of 114 queries agree. Don't generalise it beyond that. RDKit documents its own SMARTS parsing and aromaticity model separately. mossflux's fingerprints are its own and not RDKit-compatible, which doesn't affect substructure matching.\"},\"name\":\"Does a match in mossflux mean RDKit would agree?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2270\",\"@type\":\"Thing\",\"description\":\"hydrocarbon compound consisting of a 6-sided ring\",\"name\":\"Benzene\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Benzene\",\"https://www.wikidata.org/wiki/Q2270\",\"https://www.google.com/search?kgmid=/m/01c36\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q170409\",\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q210390\",\"@type\":\"Thing\",\"description\":\"phenomenon providing chemical stability in resonating hybrids of cyclic organic compounds\",\"name\":\"Aromaticity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Aromaticity\",\"https://www.wikidata.org/wiki/Q210390\",\"https://www.google.com/search?kgmid=/m/01jsm7\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q415843\",\"@type\":\"Thing\",\"description\":\"chemical compound\",\"name\":\"Sulfamethoxazole\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Sulfamethoxazole\",\"https://www.wikidata.org/wiki/Q415843\",\"https://www.google.com/search?kgmid=/m/04hd1t\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q188777\",\"@type\":\"Thing\",\"description\":\"any derivative of an oxoacid in which a (possibly substituted) amino group replaces an acidic hydroxy group\",\"name\":\"Amide\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Amide\",\"https://www.wikidata.org/wiki/Q188777\",\"https://www.google.com/search?kgmid=/m/0psh\"]}],\"name\":\"Substructure search: Write a sulfonamide SMARTS\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/vbmvx4NKY5zKAJx3_-qqBEk0sxvXoEIU.webp\"},\"url\":\"https://mossflux.com/blog/substructure-search-sulfonamide-smarts\"},{\"@id\":\"https://mossflux.com/blog/substructure-search-sulfonamide-smarts#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q130850909\"},{\"@id\":\"https://www.wikidata.org/wiki/Q7544680\"},{\"@id\":\"https://www.wikidata.org/wiki/Q3208529\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"API · mossflux docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux docs\",\"url\":\"https://mossflux.com/docs/\"},{\"@type\":\"CreativeWork\",\"name\":\"Design · mossflux docs\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"Daylight Theory Manual: SMARTS\",\"url\":\"https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html\"},{\"@type\":\"CreativeWork\",\"name\":\"CLI · mossflux docs\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"The RDKit Book\",\"url\":\"https://www.rdkit.org/docs/RDKit_Book.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Correctness · mossflux docs\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"ChEBI: sulfonamide (CHEBI:35358)\",\"url\":\"https://www.ebi.ac.uk/chebi/searchId.do?chebiId=CHEBI:35358\"},{\"@type\":\"CreativeWork\",\"name\":\"Benchmarks · mossflux docs\",\"url\":\"https://mossflux.com/docs/benchmarks\"},{\"@type\":\"CreativeWork\",\"name\":\"Deploy · mossflux docs\",\"url\":\"https://mossflux.com/docs/deploy\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux repository\",\"url\":\"https://github.com/loruorg/mossflux\"}],\"dateModified\":\"2026-12-04\",\"datePublished\":\"2026-12-04\",\"description\":\"Substructure search sulfonamide SMARTS: use S(=O)(=O)N or [SX4](=O)(=O)[NX3]. Learn what each form misses, then run it on ChEMBL 37 with exact row counts.\",\"headline\":\"Substructure search: Write a sulfonamide SMARTS\",\"image\":\"https://api.birchseek.com/m/vbmvx4NKY5zKAJx3_-qqBEk0sxvXoEIU.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/substructure-search-sulfonamide-smarts#webpage\"},\"keywords\":[\"substructure search sulfonamide smarts\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/substructure-search-sulfonamide-smarts#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2270\"},{\"@id\":\"https://www.wikidata.org/wiki/Q170409\"},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"},{\"@id\":\"https://www.wikidata.org/wiki/Q210390\"},{\"@id\":\"https://www.wikidata.org/wiki/Q415843\"},{\"@id\":\"https://www.wikidata.org/wiki/Q188777\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":1569},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"numerical programming package for the Python programming language\",\"name\":\"NumPy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NumPy\",\"https://www.wikidata.org/wiki/Q197520\",\"https://www.google.com/search?kgmid=/m/021plb\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"name\":\"chemfp - fast and portable fingerprint formats and tools\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q59265935\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\",\"https://www.google.com/search?kgmid=/m/047gplc\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - smarts
  - substructure search
  - sulfonamide
  - cheminformatics
  - chembl
  - mossflux
title: "Substructure search: Write a sulfonamide SMARTS"
---

**The substructure search sulfonamide SMARTS is `S(=O)(=O)N` (any sulfur with two double-bonded oxygens and a bonded nitrogen) or the constrained `[SX4](=O)(=O)[NX3]` (sulfur with four connections, nitrogen with three). Both also match sulfonylureas and sulfamides, which contain the same unit. mossflux runs the query over [REST, gRPC and MCP](https://mossflux.com/docs/api) and returns [the same rows as a brute-force scan](https://mossflux.com/docs/).**

Your sulfonamide filter over a compound library returns fewer rows than expected, or more, and you can't tell whether the query or the engine is wrong.

The examples use [mossflux, a Rust engine](https://mossflux.com/docs/design) for exact SMARTS substructure search, and [ChEMBL 37 (2,896,304 molecules)](https://mossflux.com/docs/deploy) as the target library. You'll be able to write, test and run the query, and to know when to trust the count.

> **Key Takeaways**
> - In [Daylight SMARTS](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html), a bare `N` means aliphatic nitrogen, so an N-sulfonyl azole (aromatic `n`) is missed unless the query allows `[N,n]`.
> - A [timed-out search](https://mossflux.com/docs/design) returns an error, never a partial list.
> - [`limit`](https://mossflux.com/docs/cli) caps only the printed hits; counts stay exact.
> - [RDKit](https://www.rdkit.org/docs/RDKit_Book.html) documents its own SMARTS parsing and aromaticity model separately. The [differential](https://mossflux.com/docs/correctness) agrees on 114 of 114 queries, covering that query set only.

## What is the sulfonamide SMARTS for a substructure search?

A sulfonamide SMARTS describes a sulfur atom with two double-bonded oxygens and a single bond to nitrogen. The constrained form adds a connection count to sulfur (four) and to nitrogen (three), which rules out a deprotonated nitrogen with only two connections.

![Illustration for What is the sulfonamide SMARTS for a substructure search?](/blog/substructure-search-sulfonamide-smarts/image-1-b9683236be4f.webp)

[ChEBI's sulfonamide entry](https://www.ebi.ac.uk/chebi/searchId.do?chebiId=CHEBI:35358) defines a sulfonamide as "An amide of a sulfonic acid RS(=O)2NR'2." The two R' positions on nitrogen give the primary, secondary and tertiary classes.

In the bare form, unbracketed `S`, `N` and `O` mean aliphatic atoms, and `=` is a double bond. The [Daylight SMARTS manual](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) treats an unspecified bond as "single or aromatic".

The constrained form swaps `S` and `N` for `[SX4]` and `[NX3]`.

`D<n>` counts only explicit connections, and `H<n>` counts hydrogens. `X` is the primitive that sees the hydrogen on a secondary sulfonamide nitrogen, because it's total connectivity.

Sulfamethoxazole, `Cc1cc(NS(=O)(=O)c2ccc(N)cc2)no1`, shows both primitives at work. Its sulfur has four neighbours: two oxygens, the nitrogen and an aromatic carbon, so `[SX4]` matches.

The sulfonamide nitrogen has three neighbours: sulfur, the isoxazole carbon and one implicit hydrogen, so `[NX3]` matches. The para-amino nitrogen on the benzene ring isn't bonded to sulfur and plays no part.

Both forms match this molecule. They part ways on a deprotonated sulfonamide nitrogen (`[N-]`), which has two connections: the bare form accepts it and `[NX3]` rejects it.

## Substructure search sulfonamide SMARTS: which molecules match?

The sulfonamide pattern accepts any molecule with a sulfur that carries two double-bonded oxygens and a single-bonded nitrogen, so three of these six controls match and three are rejected.

| Control | SMILES | Bare pattern | Constrained pattern | Reason |
| --- | --- | --- | --- | --- |
| Sulfamethoxazole | `Cc1cc(NS(=O)(=O)c2ccc(N)cc2)no1` | match | match | Aryl sulfonyl on an NH nitrogen |
| Dimethyl sulfone | `CS(=O)(=O)C` | reject | reject | No nitrogen on sulfur |
| Methanesulfonic acid | `CS(=O)(=O)O` | reject | reject | Oxygen, not nitrogen, on sulfur |
| Methyl methanesulfonate | `CS(=O)(=O)OC` | reject | reject | Sulfonate ester: the single-bonded neighbour is oxygen |
| Tolbutamide | `CCCCNC(=O)NS(=O)(=O)c1ccc(C)cc1` | match | match | Nitrogen on sulfur has three connections (S, C, H), so it is NX3 |
| Sulfamide | `NS(=O)(=O)N` | match | match | Nothing requires a carbon on sulfur |

Each verdict follows from the primitive definitions rather than from a run. The three rejects fail on the same primitive: the atom single-bonded to sulfur is carbon or oxygen, never nitrogen. The three matches each have a nitrogen there.

The constrained form changes no verdict on these six. Sulfur has four connections in every row (two oxygens plus two other neighbours), and each matching nitrogen has three.

The pattern's loose in one place: it doesn't ask for more than a sulfonyl group bonded to nitrogen. Whether sulfonylureas such as tolbutamide and sulfamides count as sulfonamides is your call.

If they don't, add a carbon requirement on sulfur to drop the sulfamides, and a carbonyl exclusion on the nitrogen to drop the sulfonylureas.

## How does a SMARTS match run, and why does it need a deadline?

1. Parse: the query and the molecule become atom-and-bond graphs.
2. Perceive: rings and aromatic atoms are found with the project's own Hückel model.
3. Path screen: a superset filter that may reject a molecule but never drops a true match.
4. VF2 verify: a molecule is a hit only if this step finds the pattern in it.

The [design notes](https://mossflux.com/docs/design) say the parsers, perception, screen and matcher are all in the repository, with no external chemistry library.

The [correctness page](https://mossflux.com/docs/correctness) defines exactness: a search returns the same rows as the brute-force oracle (`brute.rs`), with no false negatives and no false positives. A prune rejects only on a proven bound.

A short query can therefore take [exponential time on a hard molecule](https://mossflux.com/docs/cli), and no setting removes that cost.

Past the deadline the answer is an error, never a partial list. The [server default](https://mossflux.com/docs/api) is 10 s and the maximum is 60 s. Set a timeout for any query you don't control.

## Why does a substructure search sulfonamide SMARTS query miss molecules?

A correct-looking sulfonamide query misses molecules when its atom primitives describe a different representation from the one stored, and four causes cover most misses.

1. Aromatic nitrogen: in `CS(=O)(=O)n1ccnc1` the nitrogen is a lowercase, aromatic `n`, so a bare `N` in the query skips it. Write `[#7]` or `[N,n]`.

 The [RDKit Book](https://www.rdkit.org/docs/RDKit_Book.html) documents its aromaticity model on its own, apart from its SMARTS parsing, and [mossflux perceives rings and aromaticity](https://mossflux.com/docs/design) in its own code. Check borderline rings against your toolkit instead of assuming the models agree.

2. Hydrogen counts: in sulfanilamide, `NS(=O)(=O)c1ccc(N)cc1`, the sulfonamide nitrogen has one explicit neighbour, so a query with `D3` on it fails. [Daylight defines `D`](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) as explicit connections and `X` as total connectivity, so `[NX3]` matches. `[NH2]` counts hydrogens including implicit ones.

3. Charge-separated S=O: `C[S+2]([O-])([O-])N` has no double bonds, so any `=O` in the query misses it. Use the any-bond primitive: `[SX4](~[OX1])(~[OX1])[NX3]`. Daylight lists `~` as matching any bond.

4. Salts: a deprotonated sulfonamide nitrogen in a salt has two connections, so it's NX2 and `[NX3]` misses it, while a bare `N` matches.

 Without salt stripping, one parent can return several rows, free base and salt.

## How do you run a sulfonamide SMARTS search on ChEMBL 37?

The [API docs](https://mossflux.com/docs/api) list the endpoints, fields and limits.

1. Send the request. Get a database name from `GET /v1/databases`, then post `smarts`, `limit`, `offset`, `timeout_ms` and `db`.

```sh
curl -s https://api.mossflux.com/v1/substructure \
  -H 'content-type: application/json' \
  -d "{\"smarts\":\"[#16X4](=O)(=O)[#7]\",\"limit\":50,\"offset\":0,\"timeout_ms\":10000,\"db\":\"$DB\"}"
```

2. Read the reply. The response carries the exact total for the whole library beside the page of hits you asked for. Compare that total with your own expectation, not with the page length.

3. Page through hits: raise `offset` by `limit` each call. A request returns at most 10,000 hits, and 4 searches run at once by default, so extra ones wait. A limit refuses; it never changes an answer.

4. Run the CLI form. `mossflux substruct` searches a SMILES file, and the [CLI docs](https://mossflux.com/docs/cli) give its arguments, including `--limit` and `--timeout`.

5. Call it from an agent. REST, gRPC (`mossflux.v1.Search`) and the `substructure_search` MCP tool run one engine and return the same rows. In Claude Code, add it with `claude mcp add --transport http mossflux https://api.mossflux.com/mcp`.

The [benchmarks page](https://mossflux.com/docs/benchmarks) reports 5.2 to 160 million molecules a second per thread over a 17-query battery (2M ChEMBL rows, 8 threads, EPYC 9645 VM, median of 3). The timings predate the 2026-10-03 hardening pass and weren't re-measured.

Those timings aren't a sulfonamide figure, and no billion-scale substructure claim is made.

[Chirality is parsed and ignored](https://mossflux.com/docs/design).

The [index lives in memory](https://mossflux.com/docs/deploy): 5.1 GB for ChEMBL 37, about 2.5 KB per molecule, built in 33 to 41 s.

[Try the demo](https://mossflux.com/#demo) to run step 1 without installing anything.

## Frequently asked questions

### How do I leave out sulfamides, sulfonylureas and acylsulfonamides?

Require carbon on sulfur and ban a carbonyl on nitrogen: `[#6][SX4](=O)(=O)[NX3;!$(N-C=O)]`. The carbon drops sulfamides and the recursive `$(...)` drops sulfonylureas and acylsulfonamides, so check hits against your definition. The [Daylight SMARTS manual](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) defines recursive SMARTS.

### How do I find only primary sulfonamides?

Require two hydrogens on nitrogen: `[#6][SX4](=O)(=O)[NX3;H2]`. The `H2` primitive is a total hydrogen count, so it separates NH2 from NHR and NR2.

### Does a match in mossflux mean RDKit would agree?

Not always. Check borderline aromatic rings in both tools rather than assuming the models agree.

[mossflux's fingerprints](https://mossflux.com/docs/api) are its own, not RDKit-compatible, which doesn't affect substructure matching.

## Run a substructure search sulfonamide SMARTS on your library

Pick the pattern that matches your definition of a sulfonamide, check it against the six controls, then run it on your SMILES file with a timeout set. The controls show in seconds whether sulfamides or N-sulfonyl azoles slip through your substructure search sulfonamide SMARTS query.

mossflux installs [from source](https://github.com/loruorg/mossflux) with `cargo install --git https://github.com/loruorg/mossflux mossflux-cli`.

It's free and open source under MIT OR Apache-2.0, and the [mossflux docs](https://mossflux.com/docs/) list the flags and endpoint fields. [Run it on your library](https://mossflux.com/#get).

## Sources

[API · mossflux docs](https://mossflux.com/docs/api) · [mossflux docs](https://mossflux.com/docs/) · [Design · mossflux docs](https://mossflux.com/docs/design) · [Daylight Theory Manual: SMARTS](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) · [CLI · mossflux docs](https://mossflux.com/docs/cli) · [The RDKit Book](https://www.rdkit.org/docs/RDKit_Book.html) · [Correctness · mossflux docs](https://mossflux.com/docs/correctness) · [Benchmarks · mossflux docs](https://mossflux.com/docs/benchmarks). Every other source is linked where the article cites it.
