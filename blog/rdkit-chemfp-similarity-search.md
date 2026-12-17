---
description: "RDKit vs chemfp similarity search: use RDKit in Python or PostgreSQL, chemfp for large FPS/FPB files. Learn how to diff either tool against a brute-force scan."
faq:
  - answer: "FPB is chemfp's binary fingerprint file, and the FPB copy that is distributed includes a chemfp license key that enables all chemfp functionality for that file. The FPS files you already have still work. chemfp's 4.1 docs say ChEMBL 32 Morgan fingerprints are available in FPS format from ChEMBL."
    question: What does the FPB format add over FPS?
  - answer: "Start with the chemfp version whose licence terms you have read, no-cost or otherwise. The current release, chemfp 5.2b1, installs from chemfp.com's package index. Confirm on chemfp's licensing page what a given version allows before you build a pipeline on it."
    question: "Should I start with chemfp's no-cost version?"
  - answer: "mossflux does not replace RDKit, and an AI agent can call it over MCP. It is a separate engine with no external chemistry library, and its fingerprints are not RDKit's bits. mossflux serve answers the same searches over REST, MCP and gRPC."
    question: Does mossflux replace RDKit, and can an AI agent use it?
image: /blog/rdkit-chemfp-similarity-search/featured-c150b2d47d08.webp
image_alt: "Illustration for RDKit vs chemfp similarity search: Which to pick"
publishDate: "2026-11-30"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/rdkit-chemfp-similarity-search#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q59265935\",\"@type\":\"Thing\",\"name\":\"chemfp - fast and portable fingerprint formats and tools\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q59265935\"]}],\"dateModified\":\"2026-12-17\",\"datePublished\":\"2026-11-30\",\"description\":\"RDKit vs chemfp similarity search: use RDKit in Python or PostgreSQL, chemfp for large FPS/FPB files. Learn how to diff either tool against a brute-force scan.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"FPB is chemfp's binary fingerprint file, and the FPB copy that is distributed includes a chemfp license key that enables all chemfp functionality for that file. The FPS files you already have still work. chemfp's 4.1 docs say ChEMBL 32 Morgan fingerprints are available in FPS format from ChEMBL.\"},\"name\":\"What does the FPB format add over FPS?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Start with the chemfp version whose licence terms you have read, no-cost or otherwise. The current release, chemfp 5.2b1, installs from chemfp.com's package index. Confirm on chemfp's licensing page what a given version allows before you build a pipeline on it.\"},\"name\":\"Should I start with chemfp's no-cost version?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mossflux does not replace RDKit, and an AI agent can call it over MCP. It is a separate engine with no external chemistry library, and its fingerprints are not RDKit's bits. mossflux serve answers the same searches over REST, MCP and gRPC.\"},\"name\":\"Does mossflux replace RDKit, and can an AI agent use it?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\",\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]}],\"name\":\"RDKit vs chemfp similarity search: Which to pick\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/bN1cCdoiGDM12Xqjh1n_BKOfFAOI3JcV.webp\"},\"url\":\"https://mossflux.com/blog/rdkit-chemfp-similarity-search\"},{\"@id\":\"https://mossflux.com/blog/rdkit-chemfp-similarity-search#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"},{\"@id\":\"https://www.wikidata.org/wiki/Q59265935\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"rdkit.Chem.Fingerprints.SimilarityScreener module\",\"url\":\"https://www.rdkit.org/docs/source/rdkit.Chem.Fingerprints.SimilarityScreener.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Similarity search time and thresholds - RDKit blog\",\"url\":\"https://greglandrum.github.io/rdkit-blog/posts/2025-10-10-similarity-search-time-and-thresholds-1.html\"},{\"@type\":\"CreativeWork\",\"name\":\"chemfp\",\"url\":\"https://www.chemfp.com/\"},{\"@type\":\"CreativeWork\",\"name\":\"Getting started with the API — chemfp 4.1 documentation\",\"url\":\"https://chemfp.readthedocs.io/en/latest/getting_started_api.html\"},{\"@type\":\"CreativeWork\",\"name\":\"rdkit2fps — chemfp documentation 5.2b1 documentation\",\"url\":\"https://chemfp.com/docs/rdkit2fps_command.html\"},{\"@type\":\"CreativeWork\",\"name\":\"The RDKit Database Cartridge\",\"url\":\"https://www.rdkit.org/docs/Cartridge.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Correctness · mossflux docs\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"The chemfp project\",\"url\":\"https://jcheminf.biomedcentral.com/articles/10.1186/s13321-019-0398-8\"},{\"@type\":\"CreativeWork\",\"name\":\"Design · mossflux docs\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"CLI · mossflux docs\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"Deploy · mossflux docs\",\"url\":\"https://mossflux.com/docs/deploy\"},{\"@type\":\"CreativeWork\",\"name\":\"API · mossflux docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux demo\",\"url\":\"https://mossflux.com/#demo\"}],\"dateModified\":\"2026-12-17\",\"datePublished\":\"2026-11-30\",\"description\":\"RDKit vs chemfp similarity search: use RDKit in Python or PostgreSQL, chemfp for large FPS/FPB files. Learn how to diff either tool against a brute-force scan.\",\"headline\":\"RDKit vs chemfp similarity search: Which to pick\",\"image\":\"https://api.birchseek.com/m/bN1cCdoiGDM12Xqjh1n_BKOfFAOI3JcV.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/rdkit-chemfp-similarity-search#webpage\"},\"keywords\":[\"rdkit vs chemfp similarity search\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/rdkit-chemfp-similarity-search#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":1817},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"data structure for database query optimization at the expense of write and storage to maintain the index structure\",\"name\":\"Database index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Database_index\",\"https://www.wikidata.org/wiki/Q580427\",\"https://www.google.com/search?kgmid=/m/05q990\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\",\"https://www.google.com/search?kgmid=/m/047gplc\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - rdkit
  - chemfp
  - similarity search
  - tanimoto
  - morgan fingerprints
  - cheminformatics
title: "RDKit vs chemfp similarity search: Which to pick"
updatedDate: "2026-12-17"
---

**For rdkit vs chemfp similarity search, pick [RDKit when you want similarity inside Python](https://www.rdkit.org/docs/source/rdkit.Chem.Fingerprints.SimilarityScreener.html) or PostgreSQL through its cartridge, and [chemfp when you search large fingerprint files](https://www.chemfp.com/) in FPS or FPB format. Whichever you choose, confirm on your own data that it returns the same rows as a brute-force scan before you trust it.**

This rdkit vs chemfp similarity search comparison is for teams searching ChEMBL or an in-house library with millions of rows. A tool that is fast but skips a molecule at the threshold edge costs more than a slow one.

You will be able to choose a tool by use case, read threshold and kNN output correctly, compare scores across tools, and test any tool for exactness.

> **Key Takeaways**
> - Sort threshold hits by score yourself before comparing tools, because a threshold search returns a set, not a ranked list.
> - Read chemfp's licence terms before you build a pipeline on its FPB data.
> - mossflux's [published speed lead](https://mossflux.com/docs/benchmarks) is over FPSim2 only, with no RDKit or chemfp timing under matching conditions.

## RDKit vs chemfp similarity search: which one fits your job?

RDKit fits similarity searches run from Python code or SQL queries, and chemfp fits repeated searches over large fingerprint files.

![Illustration for RDKit vs chemfp similarity search: which one fits your job?](/blog/rdkit-chemfp-similarity-search/image-1-51098b913e45.webp)

| Option | Where the data lives | What it's for | Licence and install |
| --- | --- | --- | --- |
| In-process RDKit (bulk Tanimoto on Morgan fingerprints) | Fingerprints in a Python session | Scripts, notebooks, one-off screens | RDKit in your Python environment |
| RDKit PostgreSQL cartridge (`%`, `rdkit.tanimoto_threshold`, GiST index) | Rows in a PostgreSQL table | Similarity next to your other SQL data | Cartridge installed in the database |
| chemfp FPS/FPB search (arena, FPB) | FPS or FPB files | Searching large fingerprint files | Licence key for FPB data; `pip` from chemfp.com |

The same query takes three forms. Aspirin, `CC(=O)Oc1ccccc1C(=O)O`, in RDKit Python:

```python
gen = rdFingerprintGenerator.GetMorganGenerator(radius=2, fpSize=2048)
q = gen.GetFingerprint(Chem.MolFromSmiles("CC(=O)Oc1ccccc1C(=O)O"))
scores = DataStructs.BulkTanimotoSimilarity(q, library_fps)
```

In the [RDKit PostgreSQL cartridge](https://greglandrum.github.io/rdkit-blog/posts/2025-10-10-similarity-search-time-and-thresholds-1.html):

```sql
SET rdkit.tanimoto_threshold = 0.7;
SELECT molregno FROM rdk.fps
 WHERE mfp2 % morgan_fp('CC(=O)Oc1ccccc1C(=O)O');
```

In chemfp, the documented `rdkit2fps` and `simsearch` commands build an FPB file and run a k=10 search:

```sh
rdkit2fps --RDK chembl_36.sdf.gz -o chembl_36_rdk.fpb
simsearch -k 10 --queries queries.smi chembl_36_rdk.fpb --out csv
```

The [chemfp site](https://www.chemfp.com/) says it is "perhaps best known for its high-performance fingerprint similarity search." Its release 5.2 appeared on 11 Dec 2026 and installs with `python -m pip install chemfp -i https://chemfp.com/packages/`.

[chemfp's 4.1 documentation](https://chemfp.readthedocs.io/en/latest/getting_started_api.html) says the ChEMBL 32 FPB file includes a chemfp licence key covering all chemfp functionality for that file, so licensing is part of the choice.

Each route suits a different starting point:

- In-process RDKit: fingerprints already in Python, and you want the fewest moving parts.
- Cartridge: molecules already in PostgreSQL, and you want similarity inside SQL.
- chemfp: a large fingerprint file you search repeatedly, with the licence terms accepted.

## How do threshold and kNN similarity searches differ in RDKit and chemfp?

A threshold search returns every molecule whose Tanimoto score is at or above a cut-off *t*, while a kNN search returns the *k* molecules nearest the query, however low their scores are.

Pick the query type before you pick the tool. It shapes everything after. A threshold search suits a fixed similarity rule, while a kNN search suits a shortlist for review. The two queries also differ in result size and in order:

| Property | Threshold search (t = 0.8) | kNN search (k = 10) |
| --- | --- | --- |
| Result size | Can be 3 rows or 30,000 | 10 rows whenever the database holds at least 10 molecules |
| No good match | Returns an empty result | Still returns 10 rows, even if the best score is 0.2 |
| Order | A set, so hits may not arrive in score order | Ranked by definition, nearest first |

In the PostgreSQL cartridge, the cut-off lives in a setting. The `%` operator uses the value of [`rdkit.tanimoto_threshold`](https://www.rdkit.org/docs/Cartridge.html).

Ties decide which rows a kNN search keeps when several molecules share the k-th score, so check which tie order each tool uses. Rerun the same kNN query twice and compare the last rows. If they differ, ask how ties are broken before you rely on the output.

## Are Morgan fingerprint scores comparable across tools?

Morgan fingerprint scores are comparable across tools only when both sides generate the bits with the same radius, fingerprint size and chirality setting. A Tanimoto score compares two bit sets, nothing more.

[chemfp's rdkit2fps documentation](https://chemfp.com/docs/rdkit2fps_command.html) says the command "uses the RDKit toolkit to generate binary RDKit fingerprints from structure files," so RDKit and chemfp can share bits when the options match. A command of this shape fixes the Morgan options once and writes an FPS file (check the option names on that page):

```sh
rdkit2fps --morgan2 --fpSize 2048 --includeChirality 0 library.smi -o library_m2.fps
```

Rerun it with radius 3, a 1024-bit width or chirality on, and the same molecule pair gets different bits and a different score. Small changes matter. Write the options down next to every FPS file you keep. A score without its fingerprint settings can't be checked later.

Two different compounds can share every bit. One compound drawn as a salt, a tautomer or a stereoisomer can produce different bits. Standardise structures before you generate fingerprints, because mossflux doesn't strip salts or handle tautomers.

These aren't RDKit-compatible bit for bit, so don't compare its scores with scores from an FPS file. The [mossflux API docs](https://mossflux.com/docs/api) describe the server.

For ChEMBL's own Morgan FPS files, take the settings from the ChEMBL release notes instead of assuming them.

## How do you tell whether a search tool is exact, and its speed claim fair?

A search tool is exact when it returns the same rows as a brute-force scan, and its speed claim is fair when every number carries its conditions. Five checks cover both, and they apply to RDKit, chemfp, mossflux or any other tool.

1. Check how the pruning bound is rounded.  Two popcounts prove that a molecule can't reach the threshold, so a prune on a proven bound can't change a result. The bound must also be rounded so it never drops a true hit, and [mossflux's correctness notes](https://mossflux.com/docs/correctness) say it uses a rational bound rounded down.

2. Ask how equal scores are ordered, and look for a written tie rule.

3. Check what a timeout returns. A timed-out search should return an error, not a partial list. In [mossflux's design](https://mossflux.com/docs/design), a substructure search past its deadline is an error.

4. Run the same queries through the index and through a brute-force scan, then diff the output. mossflux's inverted bitmap index gives the same rows as the linear scan, byte for byte.
5. Ask every speed number for its dataset, fingerprint, width, threshold, threads, hardware and trials. Dalke's 2019 paper, [The chemfp project](https://jcheminf.biomedcentral.com/articles/10.1186/s13321-019-0398-8), is the place to read how chemfp performance is described.

mossflux states its own benchmark with those conditions. mossflux ran 2.64x to 2.77x faster than FPSim2 at 256 bits, on an AMD EPYC 9645 VM with 256-bit Morgan r=2 fingerprints and ChEMBL 37 (2.9M molecules). It used 1 mossflux thread against 1 FPSim2 worker, timed search only, median of 11. The [mossflux benchmarks page](https://mossflux.com/docs/benchmarks) has the full tables.

Read the conditions first. The ratio means little without them.

## How do you run an exact search on ChEMBL 37 with mossflux?

An exact search on ChEMBL 37 with mossflux takes four steps: install the CLI, search an FPS file, start the server, and query it over REST.

1. **Install the CLI.** `target-cpu=native` turns on hardware popcount, so the binary runs only on CPUs like the build machine. Build on the machine that will run it.

   ```sh
   RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli
   ```

2. **Run `mossflux search` on a ChEMBL 37 FPS file.** Take the exact flags from the [CLI documentation](https://mossflux.com/docs/cli), which says the binary "searches files from the shell and runs the server." `--limit` caps only the printed hits. The hit count stays exact.

3. **Start the server.**

   ```sh
   mossflux serve --db chembl=chembl_37_chemreps.txt.gz
   ```

4. **Send the aspirin query.** The fields are `smiles`, `threshold`, `k`, `limit` and `db`, listed on the [API page](https://mossflux.com/docs/api). Use `threshold` for a threshold search or `k` for kNN.

   ```sh
   curl -X POST http://localhost:8080/v1/similarity \
     -H 'Content-Type: application/json' \
     -d '{"smiles":"CC(=O)Oc1ccccc1C(=O)O","threshold":0.7,"limit":10,"db":"chembl"}'
   ```

A successful call returns a JSON list of hits. The server computes its own fingerprints, so the query is just a SMILES.

The same server runs substructure search. `POST /v1/substructure` takes `smarts`, `limit`, `offset`, `timeout_ms` and `db`, for example `S(=O)(=O)N` for sulfonamides.

The [mossflux correctness docs](https://mossflux.com/docs/correctness) report that 114 of 114 queries agree with RDKit on substructure matching. That result says nothing about fingerprint bits.

MCP exposes `similarity_search` and `substructure_search`, and gRPC is the `mossflux.v1.Search` service.

The [deployment guide](https://mossflux.com/docs/deploy) covers Docker and Kubernetes and gives the sizing. The index lives in memory. ChEMBL 37 holds 2,896,304 molecules; it builds in 33 to 41 s, takes 5.1 GB, and needs about 2.5 KB of RAM per molecule. There are no Python bindings and no prebuilt binaries.

To try it without installing anything, [try the demo](https://mossflux.com/#demo) on ChEMBL 37.

## Frequently asked questions

### What does the FPB format add over FPS?

FPB is chemfp's binary fingerprint file, and the FPS files you already have still work. [chemfp's 4.1 docs](https://chemfp.readthedocs.io/en/latest/getting_started_api.html) say ChEMBL 32 Morgan fingerprints are available in FPS format from ChEMBL, while the FPB copy chemfp distributes carries the licence key.

### Should I start with chemfp's no-cost version?

Start with the version whose licence terms you've read. Confirm on chemfp's licensing page what a given version allows before you build a pipeline on it.

### Does mossflux replace RDKit, and can an AI agent use it?

mossflux doesn't replace RDKit. An agent can call it over MCP, because [mossflux serve answers the same searches over REST, MCP and gRPC](https://mossflux.com/docs/api).

## How do you check RDKit vs chemfp similarity search results against a scan?

Take the tool you picked and run the same queries through it and through a brute-force scan of your own library, then diff the two outputs. Any difference is a missed or extra hit, and for rdkit vs chemfp similarity search that diff settles the question.

Before you scale up, put the five exactness checks to the tool's documentation: bound rounding, tie order, timeout behaviour, index against scan, and the conditions behind every speed number. Keep the diff script. It is cheap insurance. Rerun it after every upgrade, index rebuild or change of fingerprint settings, because any of them can change the rows.

[Run mossflux on your library](https://mossflux.com/#get) and diff its hits against your scan.

## Sources

[rdkit.Chem.Fingerprints.SimilarityScreener module](https://www.rdkit.org/docs/source/rdkit.Chem.Fingerprints.SimilarityScreener.html) · [Similarity search time and thresholds - RDKit blog](https://greglandrum.github.io/rdkit-blog/posts/2025-10-10-similarity-search-time-and-thresholds-1.html) · [chemfp](https://www.chemfp.com/) · [Getting started with the API — chemfp 4.1 documentation](https://chemfp.readthedocs.io/en/latest/getting_started_api.html) · [The RDKit Database Cartridge](https://www.rdkit.org/docs/Cartridge.html) · [Correctness · mossflux docs](https://mossflux.com/docs/correctness) · [CLI · mossflux docs](https://mossflux.com/docs/cli) · [Deploy · mossflux docs](https://mossflux.com/docs/deploy). Every other source is linked where the article cites it.
