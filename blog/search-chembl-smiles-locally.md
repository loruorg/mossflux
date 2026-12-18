---
description: How do you search ChEMBL by SMILES locally? Download the chemreps file, install mossflux with cargo, and run Tanimoto or substructure queries. Get the steps.
faq:
  - answer: You can use ChEMBL 37 locally and share the results, because it is distributed under CC BY-SA 3.0. Keep the attribution line from the ChEMBL download page with anything you share. Adaptations of the data should be shared under the same licence.
    question: Can I use ChEMBL data locally and share the results?
  - answer: "You can try a ChEMBL SMILES search without installing anything by using the public demo at mossflux.com/#demo or the address https://api.mossflux.com. Both addresses search ChEMBL 37 on one small 4-thread server. It is only a demo, and it is not a hosted service."
    question: Can I try a ChEMBL SMILES search without installing anything?
  - answer: Similarity scores from mossflux will not match the ones RDKit gives you. mossflux uses its own ECFP4-style fingerprints, so the scores are exact for those bits. They are not comparable bit for bit with the fingerprints produced by other toolkits, RDKit included.
    question: Will similarity scores match RDKit?
image: /blog/search-chembl-smiles-locally/featured-e3e4dea91909.webp
image_alt: Illustration for How to search ChEMBL by SMILES locally for free
publishDate: "2026-12-07"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/search-chembl-smiles-locally#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\",\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\"]}],\"datePublished\":\"2026-12-07\",\"description\":\"How do you search ChEMBL by SMILES locally? Download the chemreps file, install mossflux with cargo, and run Tanimoto or substructure queries. Get the steps.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can use ChEMBL 37 locally and share the results, because it is distributed under CC BY-SA 3.0. Keep the attribution line from the ChEMBL download page with anything you share. Adaptations of the data should be shared under the same licence.\"},\"name\":\"Can I use ChEMBL data locally and share the results?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can try a ChEMBL SMILES search without installing anything by using the public demo at mossflux.com/#demo or the address https://api.mossflux.com. Both addresses search ChEMBL 37 on one small 4-thread server. It is only a demo, and it is not a hosted service.\"},\"name\":\"Can I try a ChEMBL SMILES search without installing anything?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Similarity scores from mossflux will not match the ones RDKit gives you. mossflux uses its own ECFP4-style fingerprints, so the scores are exact for those bits. They are not comparable bit for bit with the fingerprints produced by other toolkits, RDKit included.\"},\"name\":\"Will similarity scores match RDKit?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q8777\",\"@type\":\"Thing\",\"description\":\"application-layer protocol for transferring web resources\",\"name\":\"HTTP\",\"sameAs\":[\"https://en.wikipedia.org/wiki/HTTP\",\"https://www.wikidata.org/wiki/Q8777\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q286306\",\"@type\":\"Thing\",\"description\":\"command line tool and library for transferring data with URL syntax\",\"name\":\"CURL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/CURL\",\"https://www.wikidata.org/wiki/Q286306\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q11354\",\"@type\":\"Thing\",\"description\":\"open-source web server software\",\"name\":\"Apache HTTP Server\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Apache_HTTP_Server\",\"https://www.wikidata.org/wiki/Q11354\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q7544680\",\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\"]}],\"name\":\"How to search ChEMBL by SMILES locally for free\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/d8QfKzBk2hinIP5ukpz1OMGjXqGBznMq.webp\"},\"url\":\"https://mossflux.com/blog/search-chembl-smiles-locally\"},{\"@id\":\"https://mossflux.com/blog/search-chembl-smiles-locally#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"CLI · mossflux docs\",\"url\":\"https://mossflux.com/docs/\"},{\"@type\":\"CreativeWork\",\"name\":\"Deploy · mossflux docs\",\"url\":\"https://mossflux.com/docs/deploy\"},{\"@type\":\"CreativeWork\",\"name\":\"GET and SMILES interference - chembl.github.io\",\"url\":\"https://chembl.github.io/get-and-smiles-interference/\"},{\"@type\":\"CreativeWork\",\"name\":\"CLI · mossflux docs\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"API · mossflux docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"Top Bar SMILES String Searching - RCSB PDB\",\"url\":\"https://www.rcsb.org/news/5764422099cccf72e74ca2f0\"},{\"@type\":\"CreativeWork\",\"name\":\"Correctness · mossflux docs\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com/\"}],\"dateModified\":\"2026-12-07\",\"datePublished\":\"2026-12-07\",\"description\":\"How do you search ChEMBL by SMILES locally? Download the chemreps file, install mossflux with cargo, and run Tanimoto or substructure queries. Get the steps.\",\"headline\":\"How to search ChEMBL by SMILES locally for free\",\"image\":\"https://api.birchseek.com/m/d8QfKzBk2hinIP5ukpz1OMGjXqGBznMq.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/search-chembl-smiles-locally#webpage\"},\"keywords\":[\"search chembl by smiles locally\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/search-chembl-smiles-locally#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q8777\"},{\"@id\":\"https://www.wikidata.org/wiki/Q286306\"},{\"@id\":\"https://www.wikidata.org/wiki/Q11354\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q7544680\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":1227},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"numerical programming package for the Python programming language\",\"name\":\"NumPy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NumPy\",\"https://www.wikidata.org/wiki/Q197520\",\"https://www.google.com/search?kgmid=/m/021plb\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\",\"https://www.google.com/search?kgmid=/m/047gplc\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - chembl
  - smiles
  - substructure search
  - tanimoto similarity
  - cheminformatics
  - mossflux
title: How to search ChEMBL by SMILES locally for free
---

**To search ChEMBL by SMILES locally, download the chemreps file from the ChEMBL download page at EMBL-EBI, install [mossflux](https://mossflux.com/docs/) with `cargo`, load the file, and run a Tanimoto or substructure query. Every result equals a brute-force scan, with no false negatives and no false positives. Sizing figures on the [mossflux deploy page](https://mossflux.com/docs/deploy) and the public demo use ChEMBL 37 (2,896,304 molecules).**

You want every sulfonamide in ChEMBL, or every close analogue of aspirin, and the hosted service wants the SMILES inside a URL. [ChEMBL documents](https://chembl.github.io/get-and-smiles-interference/) that some SMILES can't be sent that way on its old web services.

A local copy takes the SMILES in a command or a JSON body instead. You'll be able to run both query types from a shell or over HTTP, and plan around fixed limits for memory and requests.

> **Key Takeaways**
> - Budget RAM for the whole index and a rebuild at every restart, because nothing is saved to disk.
> - Send SMILES and SMARTS in a JSON POST body, which avoids ChEMBL's documented GET problem.
> - Set a deadline on substructure queries you don't control; a timeout returns an error, never a partial list.
> - Compare similarity scores only with other mossflux scores, since its ECFP4-style bits differ from RDKit's.

## How do you search ChEMBL by SMILES locally?

You can search ChEMBL by SMILES locally in five steps: download the chemreps file, install the mossflux CLI, run a substructure search, serve the file for similarity, and reach the same engine over MCP.

![Illustration for How do you search ChEMBL by SMILES locally?](/blog/search-chembl-smiles-locally/image-1-b8ac16486811.webp)

1. Download the chemreps file from the ChEMBL downloads page at EMBL-EBI. It lists each molecule's ChEMBL ID and canonical SMILES. Keep it gzipped: mossflux reads gzip and detects the columns itself.
2. Install the CLI with Rust 1.95 or later:

   ```sh
   RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli
   ```

 A `target-cpu=native` binary runs only on CPUs like the build machine. There aren't any prebuilt binaries or a Python package; after the build, run `mossflux --help` to check that the subcommands are listed.
3. Run a substructure search with `mossflux substruct`, `S(=O)(=O)N` as the query and the chemreps file as input. Take the exact flags from the [mossflux CLI reference](https://mossflux.com/docs/cli). The output gives an exact count, then the printed hits.
4. Serve the file for similarity.

   ```sh
   mossflux serve --db chembl=chembl_37_chemreps.txt.gz
   curl -s http://localhost:8080/ready
   ```

 Send aspirin and the sulfonamide pattern in JSON bodies:

   ```sh
   curl -s -X POST http://localhost:8080/v1/similarity \
     -H 'Content-Type: application/json' \
     -d '{"smiles":"CC(=O)Oc1ccccc1C(=O)O","threshold":0.7,"limit":10,"db":"chembl"}'

   curl -s -X POST http://localhost:8080/v1/substructure \
     -H 'Content-Type: application/json' \
     -d '{"smarts":"S(=O)(=O)N","limit":10,"db":"chembl"}'
   ```

 A body avoids the URL problem [ChEMBL documents](https://chembl.github.io/get-and-smiles-interference/): a SMILES such as one with `[Na+]` and `[C@@H]` could not be built into a valid GET URL on its old web services, so "you will need to use POST."
5. Call the same engine over MCP with the tools `similarity_search` and `substructure_search`, through `mossflux mcp` (stdio) or the `/mcp` path on the server. The [API reference](https://mossflux.com/docs/api) says the server answers the same searches over REST, MCP and gRPC, so the three transports can't disagree.

To see these queries run before you install anything, [try the demo](https://mossflux.com/#demo).

## Exact, similarity or substructure: which query do you need?

The query you need depends on the question: exact match for identical structure or bits, similarity search for close analogues, and substructure search for every molecule that contains a pattern. [RCSB's top-bar search](https://www.rcsb.org/news/5764422099cccf72e74ca2f0) offers the same three choices for a typed SMILES: substructure, exact structure or similar structure.

Exact match finds molecules with identical structure or identical fingerprint bits. In a fingerprint engine the two differ, and the [mossflux docs](https://mossflux.com/docs/) put it plainly: `score == 1.0` means equal bits, not the same compound.

Similarity search ranks molecules by Tanimoto score. Tanimoto is the number of bits set in both fingerprints divided by the number set in either.

The two similarity modes return different result sets:

| Mode | What it returns |
|---|---|
| Threshold search | every molecule with a score of at least t |
| kNN | the k highest scores |

Substructure search reads the SMILES as a SMARTS pattern. Every SMILES is a valid SMARTS, so `S(=O)(=O)N` works as a pattern: `S` is aliphatic sulfur, `=O` a double-bonded oxygen, and `N` aliphatic nitrogen. It matches any molecule containing a sulfonamide group.

mossflux also takes these SMARTS features:

- recursive `$(...)`
- `v<n>`, `X<n>`, `D` and `H`

Atom maps and chirality parse and are ignored. Its [design notes](https://mossflux.com/docs/design) cover the parser and matcher.

## What are the limits of searching ChEMBL by SMILES locally?

A local search needs a SMILES file, enough RAM to hold the index and molecules you've already cleaned, and it stops at fixed limits that refuse a query without changing its answer.

The [mossflux deploy page](https://mossflux.com/docs/deploy) sizes ChEMBL 37 (2,896,304 molecules) at 33 to 41 s to build, a 5.1 GB index and about 2.5 KB of RAM per molecule. The index is built in memory at start and isn't saved to disk, so every start repeats the build.

The input is a SMILES file:

- Formats: `.smi`, TSV or the ChEMBL chemreps file.
- Compression: plain or gzip.
- Columns: detected automatically or set by flags.

Salts, tautomers and stereochemistry must be canonicalised before ingestion, because mossflux:

- parses chirality and ignores it
- doesn't strip salts
- doesn't handle tautomers

The [API reference](https://mossflux.com/docs/api) sets the input limits, and the deploy page sets the request limits:

- Input size: SMILES up to 65,534 atoms, SMARTS up to 2,048 atoms.
- Request time: a deadline on every substructure search, covered below.

Malformed or oversized input returns an error with a byte position or line number. In the [CLI](https://mossflux.com/docs/cli), `--limit` caps only the printed hits, and counts stay exact.

Subgraph matching is NP-complete, so a substructure search runs under a deadline: 10 s by default on the server, 60 s at most, set per request with `timeout_ms`. Past it the answer is an error, never a partial list.

A prune rejects a molecule only on a proven bound, so pruning never drops a true hit. The [correctness page](https://mossflux.com/docs/correctness) reports 114 of 114 queries agreeing with RDKit in the differential.

## Frequently asked questions

### Can I use ChEMBL data locally and share the results?

Yes. ChEMBL 37 is distributed under CC BY-SA 3.0, as the [mossflux site](https://mossflux.com/) notes, so you can run it locally and share results. Keep the attribution line from the ChEMBL download page and share adaptations under the same licence.

### Can I try a ChEMBL SMILES search without installing anything?

Yes. The public demo at mossflux.com/#demo and https://api.mossflux.com searches ChEMBL 37 on one small 4-thread server. It's a demo, not a hosted service.

### Will similarity scores match RDKit?

No. The [mossflux API reference](https://mossflux.com/docs/api) explains that mossflux uses its own ECFP4-style fingerprints, so scores are exact for those bits but not comparable bit for bit with other toolkits.

## Point mossflux at your own ChEMBL file

Run the aspirin query `CC(=O)Oc1ccccc1C(=O)O` and the sulfonamide query `S(=O)(=O)N` on a downloaded chemreps file, then swap in your in-house SMILES file after canonicalising it.

To start, [install mossflux from source](https://mossflux.com/#get). The [mossflux docs](https://mossflux.com/docs/) list every command and API call, and state that it's open source under MIT OR Apache-2.0 and free, with no paid plan, hosted service or account.

## Sources

[CLI · mossflux docs](https://mossflux.com/docs/) · [Deploy · mossflux docs](https://mossflux.com/docs/deploy) · [GET and SMILES interference - chembl.github.io](https://chembl.github.io/get-and-smiles-interference/) · [CLI · mossflux docs](https://mossflux.com/docs/cli) · [API · mossflux docs](https://mossflux.com/docs/api) · [Top Bar SMILES String Searching - RCSB PDB](https://www.rcsb.org/news/5764422099cccf72e74ca2f0) · [Correctness · mossflux docs](https://mossflux.com/docs/correctness) · [mossflux · exact similarity search at billions of molecules…](https://mossflux.com/)
