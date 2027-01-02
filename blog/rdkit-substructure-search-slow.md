---
description: Why is RDKit substructure search slow on a large library? Subgraph matching runs on each molecule that survives a cheap screen. Learn 6 fixes and verify hits.
faq:
  - answer: RDKit can search large libraries with SubstructLibrary, which is built for library searches, and how fast it runs depends on which options you enable. It accepts a pattern-fingerprint holder, and AddPatterns takes numThreads. Report machine, dataset, query, threads and trials with any timing you quote.
    question: Can RDKit search millions of molecules quickly?
  - answer: ChEMBL 37 holds 2,896,304 molecules in total. For that set, mossflux builds its index in memory at start, and the index takes 5.1 GB. That comes to about 2.5 KB of RAM per molecule. The index itself is not saved to disk.
    question: How many molecules are in ChEMBL 37?
  - answer: You can call mossflux from Python over HTTP, because mossflux ships no Python package or bindings. Send POST /v1/substructure with smarts, limit, offset, timeout_ms and db from any HTTP client. Our guide to the exact substructure search API shows the call.
    question: Can I call mossflux from Python?
  - answer: mossflux parses recursive SMARTS $(...) to depth 10, plus v<n>, X<n>, D and H. Chirality parses and is ignored. It expects clean input, so canonicalise salts, tautomers and stereo yourself before ingestion, because mossflux strips no salts and handles no tautomers.
    question: Which SMARTS features and input does mossflux expect?
image: /blog/rdkit-substructure-search-slow/featured-0d02eb0ee30d.webp
image_alt: Illustration for Slow RDKit substructure search on a large library
publishDate: "2027-01-02"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/rdkit-substructure-search-slow#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q130850909\",\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q910164\",\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]}],\"datePublished\":\"2027-01-02\",\"description\":\"Why is RDKit substructure search slow on a large library? Subgraph matching runs on each molecule that survives a cheap screen. Learn 6 fixes and verify hits.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"RDKit's SubstructLibrary is built for library searches: it accepts a pattern-fingerprint holder, and AddPatterns takes numThreads. Speed depends on which of those you enable. Report machine, dataset, query, threads and trials with any timing you quote.\"},\"name\":\"Can RDKit search millions of molecules quickly?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"ChEMBL 37 holds 2,896,304 molecules, according to the mossflux deploy documentation. To search it on your own machine, see how to search ChEMBL by SMILES locally.\"},\"name\":\"How many molecules are in ChEMBL 37?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Send POST /v1/substructure with smarts, limit, offset, timeout_ms and db from any HTTP client; the guide to the exact substructure search API shows the call.\"},\"name\":\"Can I call mossflux from Python?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"It parses recursive SMARTS $(...) to depth 10, plus v\\u003cn\\u003e, X\\u003cn\\u003e, D and H, per the mossflux design documentation. Chirality parses and is ignored.\"},\"name\":\"Which SMARTS features and input does mossflux expect?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\",\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q334640\",\"@type\":\"Thing\",\"description\":\"structural isomers that readily interconvert\",\"name\":\"Tautomer\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Tautomer\",\"https://www.wikidata.org/wiki/Q334640\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2407\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"C++\",\"sameAs\":[\"https://en.wikipedia.org/wiki/C%2B%2B\",\"https://www.wikidata.org/wiki/Q2407\",\"https://www.google.com/search?kgmid=/m/0jgqg\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q5300\",\"@type\":\"Thing\",\"description\":\"central computer component that executes instructions\",\"name\":\"Central processing unit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Central_processing_unit\",\"https://www.wikidata.org/wiki/Q5300\",\"https://www.google.com/search?kgmid=/m/01lr2\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q5295\",\"@type\":\"Thing\",\"description\":\"form of computer data storage\",\"name\":\"Random-access memory\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Random-access_memory\",\"https://www.wikidata.org/wiki/Q5295\",\"https://www.google.com/search?kgmid=/g/11gbxcrvbg\"]}],\"name\":\"Slow RDKit substructure search on a large library\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/bFsURRFNtoRELmMkob-MkGB9SCnUdCiE.webp\"},\"url\":\"https://mossflux.com/blog/rdkit-substructure-search-slow\"},{\"@id\":\"https://mossflux.com/blog/rdkit-substructure-search-slow#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"},{\"@id\":\"https://www.wikidata.org/wiki/Q130850909\"},{\"@id\":\"https://www.wikidata.org/wiki/Q910164\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Is substructure search NP-complete in practice?\",\"url\":\"https://mossflux.com/blog/substructure-search-np-complete\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux deploy documentation\",\"url\":\"https://mossflux.com/docs/deploy\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux design\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"rdkit.Chem.rdSubstructLibrary module — The RDKit documentation\",\"url\":\"https://www.rdkit.org/docs/source/rdkit.Chem.rdSubstructLibrary.html\"},{\"@type\":\"CreativeWork\",\"name\":\"RDKit Performance on Substructure Search - Herong's Tutorial Examples\",\"url\":\"https://www.herongyang.com/Cheminformatics/RDKit-Performance-Substructure-Search.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Generalized substructure search - RDKit blog\",\"url\":\"https://greglandrum.github.io/rdkit-blog/posts/2021-08-03-generalized-substructure-search.html\"},{\"@type\":\"CreativeWork\",\"name\":\"More on generalized substructure search - RDKit blog\",\"url\":\"https://greglandrum.github.io/rdkit-blog/posts/2025-02-08-more-on-generalized-substructure-search.html\"},{\"@type\":\"CreativeWork\",\"name\":\"RDKit::SubstructLibrary Class Reference\",\"url\":\"https://www.rdkit.org/docs/cppapi/classRDKit_1_1SubstructLibrary.html\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux benchmarks\",\"url\":\"https://mossflux.com/docs/benchmarks\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux API docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux CLI docs\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux API docs\",\"url\":\"https://mossflux.com/blog/exact-substructure-search-api\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux correctness\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mossflux repository\",\"url\":\"https://github.com/loruorg/mossflux\"}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2027-01-02\",\"description\":\"Why is RDKit substructure search slow on a large library? Subgraph matching runs on each molecule that survives a cheap screen. Learn 6 fixes and verify hits.\",\"headline\":\"Slow RDKit substructure search on a large library\",\"image\":\"https://api.birchseek.com/m/bFsURRFNtoRELmMkob-MkGB9SCnUdCiE.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/rdkit-substructure-search-slow#webpage\"},\"keywords\":[\"rdkit substructure search slow large library\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/rdkit-substructure-search-slow#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\"},{\"@id\":\"https://www.wikidata.org/wiki/Q334640\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2407\"},{\"@id\":\"https://www.wikidata.org/wiki/Q5300\"},{\"@id\":\"https://www.wikidata.org/wiki/Q5295\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":2410},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"type of molecular fingerprint\",\"name\":\"extended-connectivity fingerprint\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q126094665\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"academic discipline in cheminformatics\",\"name\":\"Virtual screening\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Virtual_screening\",\"https://www.wikidata.org/wiki/Q4112105\",\"https://www.google.com/search?kgmid=/m/025tl5f\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - rdkit
  - substructure search
  - smarts
  - cheminformatics
  - chembl
  - performance
title: Slow RDKit substructure search on a large library
---

**An rdkit substructure search over a large library is slow because [NP-complete subgraph matching](https://mossflux.com/blog/substructure-search-np-complete) runs on each molecule, so the cost depends on how many molecules survive a cheap screen. Add pattern fingerprints with [`AddPatterns`](https://www.rdkit.org/docs/source/rdkit.Chem.rdSubstructLibrary.html), pick the holder type, raise `numThreads`, cap `maxResults`, and tune `setSearchOrder`. Then confirm the sped-up search returns the same hits as an unscreened one.**

The problem shows up as a SMARTS query against a ChEMBL 37 SubstructLibrary in RDKit (2,896,304 molecules, per the [mossflux deploy documentation](https://mossflux.com/docs/deploy)) that takes far too long, or as one query that hangs while the others finish. Both have the same cause. That's the rdkit substructure search slow large library problem this guide works through, one lever at a time.

> **Key Takeaways**
> - A pre-filter may reject only on a proven bound; [mossflux's path screen](https://mossflux.com/docs/design) never drops a match.
> - A limit caps a list; a timeout returns an error, never a partial list.
> - Queries built from atoms nearly every molecule contains leave the screen little to reject, so their match cost dominates.

## Why is RDKit substructure search slow on a large library?

RDKit substructure search over a large library is slow because [subgraph matching is NP-complete](https://mossflux.com/blog/substructure-search-np-complete) and runs once per molecule. A cheap superset screen, the pattern fingerprint, decides how many molecules reach that expensive step. Without it, the full matcher runs on every molecule in the library.

![Illustration for Why is RDKit substructure search slow on a large library?](/blog/rdkit-substructure-search-slow/image-1-6c1efd2557fa.webp)

Total time is roughly the screen cost times N, plus the match cost times the survivors, where N is the number of molecules in the library. The matcher has to find a mapping of the query's atoms and bonds onto the molecule's. It runs only on molecules the screen couldn't rule out, and that's where most of the time goes on a large library.

Take the sulfonamide query `S(=O)(=O)N` and aspirin, `CC(=O)Oc1ccccc1C(=O)O`. Aspirin holds carbon and oxygen atoms and no sulfur, and every sulfonamide match needs a sulfur atom. A screen can discard aspirin without starting the matcher, so aspirin costs one screen check.

A screen may reject a molecule only when a match is provably impossible. If it rejects a molecule that does match, that hit is lost for good.

The opposite error costs only time. A molecule that passes the screen but doesn't match wastes one matcher run, and then it's dropped.

The survivor count is the number to watch. A query made of atoms nearly every molecule contains gives the screen little to reject, so the match term grows until it dominates the total. A tighter screen shrinks that term, while the screen term still touches all N molecules.

In RDKit, the screen is the library's pattern fingerprints. They are built once per library and paid for before any query runs.

## How do you speed up a slow RDKit substructure search on a large library?

Speed up a slow RDKit library search by working down this list in order: each lever lowers the screen cost, lowers the survivor count, or divides the work across threads.

1. **Pattern fingerprints (lowers the survivor count).** Check whether the library has a fingerprint holder at all. If not, add one: the [rdSubstructLibrary reference](https://www.rdkit.org/docs/source/rdkit.Chem.rdSubstructLibrary.html) says AddPatterns will "Add pattern fingerprints to the given library, use numThreads=-1 to use all available cores".

 For tautomer-aware queries, use `TautomerPatternHolder`; the cost is memory per molecule and a one-time build.

2. **Holder type (trades memory for parse time).** Check which holder you load: binary (`CachedMolHolder`) or `CachedSmilesMolHolder`. [Herong Yang's RDKit performance chapter](https://www.herongyang.com/Cheminformatics/RDKit-Performance-Substructure-Search.html) says a molecule-object library takes a large memory and that reading a SMILES library performs the best.

 The cost is parsing on access, so before you switch, compare the new holder's hit set with your current one on a sample of queries.

3. **`numThreads` (divides the work).** Check whether your match calls run on one thread. The C++ reference gives the match calls threading parameters, so pass a thread count. The total work and the hits stay the same; the cost is cores that other jobs on a shared machine lose.

4. **`maxResults` (stops early).** Check whether you need every hit or only a page of them. A search capped with `maxResults` stops at that many hits, which suits a preview. When exactness matters, compare it with a full count from `countMatches` before you trust it.

5. **`setSearchOrder` (reorders the visit).** If the search stops early, through `maxResults` or a yes-or-no `hasMatch` call, put the rows most likely to match first with `setSearchOrder`. A full search visits every row, so the order doesn't change anything. The cost is knowing where your hits live.

6. **Advanced queries (the current route).** If you hand-assemble `rdMolEnumerator`, `MolBundle` and `TautomerQuery` objects for variable attachment points, link nodes or tautomers, pass `rdGeneralizedSubstruct.CreateExtendedQueryMol` output to `SubstructLibrary.GetMatches` instead.

 [Greg Landrum's 2021 post](https://greglandrum.github.io/rdkit-blog/posts/2021-08-03-generalized-substructure-search.html) says RDKit added "more advanced substructure query features and more control over the results returned by substructure searches", and [his 2025 post](https://greglandrum.github.io/rdkit-blog/posts/2025-02-08-more-on-generalized-substructure-search.html) shows generalized search "with both a SubstructLibrary and the RDKit PostgreSQL cartridge". The cost is a query that expands into more patterns to verify.

For a query that runs far longer than the rest, the guide to [setting a hard deadline](https://mossflux.com/blog/substructure-search-hard-deadline) shows how to bound it.

## Which fast holder options change the answer a search returns?

A fast option changes the answer a search returns when it rejects a molecule that would have matched, or when it changes how a molecule is read before matching starts.

RDKit keeps those two decisions in separate objects. The [documented `SubstructLibrary` constructor](https://www.rdkit.org/docs/cppapi/classRDKit_1_1SubstructLibrary.html) takes a molecule holder and, as a second argument, a fingerprint holder: "SubstructLibrary (boost::shared_ptr< MolHolderBase > molecules, boost::shared_ptr< FPHolderBase > fingerprints)".

The fingerprint holder decides which molecules are screened out. The molecule holder decides what form each surviving molecule takes when the matcher sees it.

How a molecule is read shows up in the query itself. Take two sulfonamide patterns, `S(=O)(=O)N` and `[SX4](=O)(=O)[NX3]`. The second adds a connection-count condition to both the sulfur and the nitrogen, so the two ask different questions.

To test this yourself, search a small library containing `CS(=O)(=O)N` and `CS(=O)(=O)[N+](C)(C)C` with each pattern. The plain form can return both rows. The `[NX3]` form can return only the first, because the quaternary nitrogen has four connections.

Then change one setting, such as the holder type, and run the same two queries again. The row sets must stay identical. A row that appears or disappears means the setting changed the answer.

These settings are worth testing this way, one at a time:

- the molecule holder type
- adding or removing pattern fingerprints
- a tautomer-aware fingerprint holder
- the thread count
- a `maxResults` cap

mossflux applies this test to its own changes. The [Rust SMARTS engine guide](https://mossflux.com/blog/rust-smarts-engine) describes how its screen-then-verify pipeline works.

## What does a screen-then-verify pipeline look like in practice?

A screen-then-verify pipeline runs a cheap test that can only over-accept, then runs the expensive matcher on the survivors. mossflux's substructure search has five stages: parse, perceive, path screen, census and VF2 verify.

The [path screen](https://mossflux.com/docs/design) is a superset filter that never drops a match. The census sorts atoms and bonds into 32 count classes, and exact classes answer without the matcher.

For aspirin, perception marks the six ring atoms aromatic. The path screen then rejects it before any matching, because a molecule with no sulfur cannot contain the S=O or S-N paths of `S(=O)(=O)N`.

A molecule that does carry a sulfonamide survives the screen and the census checks, then reaches VF2, which confirms the match atom by atom. The query language includes recursive `$(...)` to depth 10, plus `v<n>`, `X<n>`, `D` and `H`.

The [published rate](https://mossflux.com/docs/benchmarks) is 5.2 to 160 million molecules a second per thread. Conditions: a 17-query battery, 2M ChEMBL rows, 8 threads, an AMD EPYC 9645 VM, median of 3 trials.

| Condition | Value |
|---|---|
| Machine | EPYC 9645 VM |
| Dataset | 2M ChEMBL rows |
| Queries | 17-query battery |
| Threads | 8 |
| Trials | median of 3 |
| Rate | 5.2 to 160 million molecules a second per thread |

The timings were taken before the 2026-10-03 hardening pass and were not re-measured on the new code. The exactness gates pass on it. No billion-scale substructure claim is made.

A substructure timing, including your own, can be reproduced only when it states all five of these items:

1. Machine: CPU model, and whether it's a VM.

2. Dataset: name, version and row count.

3. Query: the exact SMARTS, or the whole battery.

4. Threads: how many, and whether the rate is per thread or total.

5. Trials: how many runs, and which statistic (median, mean, best).

## What should you do when one query runs far longer than the rest?

When one query runs far longer than the rest, bound it with a deadline, decide what your caller does when the deadline fires, and use a limit only to cap output. The [mossflux CLI docs](https://mossflux.com/docs/cli) explain why: subgraph matching is NP-complete, so a short SMARTS can take exponential time on the wrong molecules. Set a deadline for queries you don't control.

1. Find the query. Time each query on its own and sort by wall-clock time, because a batch total hides which query stalled.

2. Bound it with a deadline. In the CLI, add `--timeout` to `mossflux substruct`. The CLI installs from source with Rust 1.95 or later:

   ```sh
   RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli
   ```

3. Decide what the caller receives. Past the deadline the answer is an error, never a partial list. Treat that error as a failed search: an empty result or a short list would be wrong, because a stopped search has not seen every molecule. Then retry with a narrower SMARTS or a longer deadline.

4. Choose limit or timeout. `--limit` caps only the printed hits, and counts stay exact. A limit doesn't bound runtime, so a slow query stays slow under one.

Over REST, the same bound is a field on the request: `POST /v1/substructure` with `smarts`, `limit`, `offset`, `timeout_ms` and `db`, as the [mossflux API docs](https://mossflux.com/docs/api) list. This call searches a database named `chembl` (your `--db` name) for sulfonamides, with a 5-second deadline and at most 100 hits:

```json
POST /v1/substructure
{
  "smarts": "S(=O)(=O)N",
  "db": "chembl",
  "limit": 100,
  "offset": 0,
  "timeout_ms": 5000
}
```

The server's default deadline is 10 s and the maximum is 60 s. Each request is capped at 10,000 hits, and 4 searches run at once by default, with more waiting.

The [exact substructure search API guide](https://mossflux.com/blog/exact-substructure-search-api) notes that REST, gRPC and MCP run over one engine, so the three transports cannot disagree about a deadline or a hit list. The [hard deadline guide](https://mossflux.com/blog/substructure-search-hard-deadline) covers both calls in more detail.

To see a deadline and a limit side by side on real data, [try the demo](https://mossflux.com/#demo).

## How do you check that a faster RDKit substructure search on a large library kept every hit?

A faster search is accepted only if its hits equal those of an unscreened reference. [mossflux checks this two ways](https://mossflux.com/docs/correctness): a brute-force oracle (`brute.rs`) that tests every molecule with no screen, and a differential against RDKit, where 114 of 114 queries agree.

The same method works with any toolkit:

1. Run your query set with the fast path off (no pattern fingerprints, no limit, one thread) and save the row ids of every hit.
2. Run the same queries with the fast path on.
3. Diff the two id lists query by query. An id in one list and not the other means the option changed the answer.

Repeat the diff after each change to a holder, a fingerprint or a thread count. It's the same check whether you're fixing an rdkit substructure search slow large library setup or a small test set. Include queries that match nothing and queries that match thousands of rows, since an over-eager filter shows up at both ends.

Keep the reference run's id lists next to the query set, so every later change is diffed against the same baseline. When a diff isn't empty, don't average it away. Take the missing molecule, run the unscreened matcher on it alone, and work out which setting rejected it.

mossflux's limits decide whether its results fit your data. The [mossflux design documentation](https://mossflux.com/docs/design) states that chirality is parsed and ignored, so two enantiomers match the same SMARTS.

The index lives in memory at about 2.5 KB of RAM per molecule, and it is rebuilt at every start because nothing is saved to disk. For ChEMBL 37 (2,896,304 molecules), the index is 5.1 GB and the build takes 33 to 41 s, according to the [deploy documentation](https://mossflux.com/docs/deploy).

## Frequently asked questions

### Can RDKit search millions of molecules quickly?

[RDKit's `SubstructLibrary`](https://www.rdkit.org/docs/source/rdkit.Chem.rdSubstructLibrary.html) is built for library searches: it accepts a pattern-fingerprint holder, and `AddPatterns` takes `numThreads`. Speed depends on which of those you enable. Report machine, dataset, query, threads and trials with any timing you quote.

### How many molecules are in ChEMBL 37?

ChEMBL 37 holds 2,896,304 molecules, according to the [mossflux deploy documentation](https://mossflux.com/docs/deploy). To search it on your own machine, see [how to search ChEMBL by SMILES locally](https://mossflux.com/blog/search-chembl-smiles-locally).

### Can I call mossflux from Python?

Send `POST /v1/substructure` with `smarts`, `limit`, `offset`, `timeout_ms` and `db` from any HTTP client; the [guide to the exact substructure search API](https://mossflux.com/blog/exact-substructure-search-api) shows the call.

### Which SMARTS features and input does mossflux expect?

It parses recursive SMARTS `$(...)` to depth 10, plus `v<n>`, `X<n>`, `D` and `H`, per the [mossflux design documentation](https://mossflux.com/docs/design). Chirality parses and is ignored.

## Run your slowest SMARTS query against your own library

When the rdkit substructure search slow large library problem traces back to one query, take the query that runs longest. Give it a deadline, so a bad run ends in an error instead of a hang. Then run the same SMARTS against an unscreened pass and diff the two hit lists; any difference means your fast setup changed the answer.

For a quick check with nothing to install, paste the query into the [demo over ChEMBL 37](https://mossflux.com/#demo).

To run it on your own SMILES file, install the CLI (Rust 1.95 or later):

```sh
RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli
```

Then call `mossflux substruct` with `--timeout` on your slowest SMARTS. [Run it on your library](https://mossflux.com/#get).

[mossflux is free and open source](https://github.com/loruorg/mossflux) under MIT OR Apache-2.0, with no paid plan.

## Sources

[Is substructure search NP-complete in practice?](https://mossflux.com/blog/substructure-search-np-complete) · [mossflux deploy documentation](https://mossflux.com/docs/deploy) · [mossflux design](https://mossflux.com/docs/design) · [rdkit.Chem.rdSubstructLibrary module — The RDKit…](https://www.rdkit.org/docs/source/rdkit.Chem.rdSubstructLibrary.html) · [mossflux benchmarks](https://mossflux.com/docs/benchmarks) · [mossflux CLI docs](https://mossflux.com/docs/cli) · [mossflux API docs](https://mossflux.com/docs/api) · [mossflux API docs](https://mossflux.com/blog/exact-substructure-search-api). Every other source is linked where the article cites it.

Facts checked on 26 December 2026 against 14 sources.
