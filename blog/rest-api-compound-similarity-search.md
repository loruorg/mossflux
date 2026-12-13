---
description: "Call a REST API for compound similarity search with one JSON POST to /v1/similarity: SMILES, Tanimoto threshold or k, and db name. Get exact hits. Start now."
faq:
  - answer: A REST API for compound similarity search accepts a query structure, usually a SMILES, plus a Tanimoto threshold or k, and returns the matching molecules as JSON. mossflux exposes this as POST /v1/similarity, and every returned row matches a brute-force scan of the database.
    question: What does a REST API for compound similarity search do?
  - answer: "You can search your own compounds, since the database is a SMILES file that you canonicalise yourself before loading it into mossflux. SDF/MOL, InChI and 3D input aren't accepted, so those formats cannot be sent as queries or loaded as the database."
    question: Can I search my own compounds, or send SDF or InChI?
  - answer: An AI agent can call the same searches, because mossflux provides them as MCP tools. Agents use these tools over HTTP at /mcp, or over stdio by running the command mossflux mcp. Both routes give the agent the same searches that other clients get through the REST API.
    question: Can an AI agent call the same searches?
  - answer: The speed figures are reported in the mossflux benchmarks, which give each figure with its machine, dataset, width, threads and trials. Every number comes with those five details, so a result can be read against the machine and settings that produced it.
    question: How fast is it?
image: /blog/rest-api-compound-similarity-search/featured-3c769bff2230.webp
image_alt: Illustration for Call a REST API for compound similarity search
publishDate: "2026-12-13"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/rest-api-compound-similarity-search#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q749568\",\"@type\":\"Thing\",\"description\":\"architectural style for distributed hypermedia systems\",\"name\":\"REST\",\"sameAs\":[\"https://en.wikipedia.org/wiki/REST\",\"https://www.wikidata.org/wiki/Q749568\",\"https://www.google.com/search?kgmid=/m/03nsxd\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q278487\",\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]}],\"datePublished\":\"2026-12-13\",\"description\":\"Call a REST API for compound similarity search with one JSON POST to /v1/similarity: SMILES, Tanimoto threshold or k, and db name. Get exact hits. Start now.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A REST API for compound similarity search accepts a query structure, usually a SMILES, plus a Tanimoto threshold or k, and returns the matching molecules as JSON. mossflux exposes this as POST /v1/similarity, and every returned row matches a brute-force scan of the database.\"},\"name\":\"What does a REST API for compound similarity search do?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can search your own compounds, since the database is a SMILES file that you canonicalise yourself before loading it into mossflux. SDF/MOL, InChI and 3D input aren't accepted, so those formats cannot be sent as queries or loaded as the database.\"},\"name\":\"Can I search my own compounds, or send SDF or InChI?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"An AI agent can call the same searches, because mossflux provides them as MCP tools. Agents use these tools over HTTP at /mcp, or over stdio by running the command mossflux mcp. Both routes give the agent the same searches that other clients get through the REST API.\"},\"name\":\"Can an AI agent call the same searches?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The speed figures are reported in the mossflux benchmarks, which give each figure with its machine, dataset, width, threads and trials. Every number comes with those five details, so a result can be read against the machine and settings that produced it.\"},\"name\":\"How fast is it?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q136205517\",\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"pubchempy\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q136205517\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q44484\",\"@type\":\"Thing\",\"description\":\"HTTP over Transport Layer Security (TLS)\",\"name\":\"HTTPS\",\"sameAs\":[\"https://en.wikipedia.org/wiki/HTTPS\",\"https://www.wikidata.org/wiki/Q44484\",\"https://www.google.com/search?kgmid=/m/03jkw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\",\"@type\":\"Thing\",\"description\":\"text-based open standard designed for human-readable data interchange\",\"name\":\"JSON\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JSON\",\"https://www.wikidata.org/wiki/Q2063\",\"https://www.google.com/search?kgmid=/m/05cntt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q18216\",\"@type\":\"Thing\",\"description\":\"medication used to treat pain and decrease the risk of heart disease\",\"name\":\"Aspirin\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Aspirin\",\"https://www.wikidata.org/wiki/Q18216\",\"https://www.google.com/search?kgmid=/m/0qkc\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\",\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]}],\"name\":\"Call a REST API for compound similarity search\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/CcUMguYmU8yeNQtZ_Om8G7rg53Y1OkzD.webp\"},\"url\":\"https://mossflux.com/blog/rest-api-compound-similarity-search\"},{\"@id\":\"https://mossflux.com/blog/rest-api-compound-similarity-search#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"},{\"@id\":\"https://www.wikidata.org/wiki/Q749568\"},{\"@id\":\"https://www.wikidata.org/wiki/Q278487\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"API · mossflux docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com\"},{\"@type\":\"CreativeWork\",\"name\":\"GitHub - mcs07/PubChemPy: Python wrapper for the PubChem PUG REST API.\",\"url\":\"https://github.com/mcs07/PubChemPy\"},{\"@type\":\"CreativeWork\",\"name\":\"Deploy · mossflux docs\",\"url\":\"https://mossflux.com/docs/deploy\"},{\"@type\":\"CreativeWork\",\"name\":\"PUG REST - PubChemPy 1.0.5 documentation\",\"url\":\"https://docs.pubchempy.org/en/latest/guide/pugrest.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Benchmarks · mossflux docs\",\"url\":\"https://mossflux.com/docs/benchmarks\"},{\"@type\":\"CreativeWork\",\"name\":\"GitHub - loruorg/mossflux\",\"url\":\"https://mossflux.com/docs/\"}],\"dateModified\":\"2026-12-13\",\"datePublished\":\"2026-12-13\",\"description\":\"Call a REST API for compound similarity search with one JSON POST to /v1/similarity: SMILES, Tanimoto threshold or k, and db name. Get exact hits. Start now.\",\"headline\":\"Call a REST API for compound similarity search\",\"image\":\"https://api.birchseek.com/m/CcUMguYmU8yeNQtZ_Om8G7rg53Y1OkzD.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/rest-api-compound-similarity-search#webpage\"},\"keywords\":[\"rest api for compound similarity search\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/rest-api-compound-similarity-search#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q136205517\"},{\"@id\":\"https://www.wikidata.org/wiki/Q44484\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q18216\"},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":1164},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\",\"https://www.google.com/search?kgmid=/m/047gplc\"]},{\"@type\":\"Thing\",\"description\":\"numerical programming package for the Python programming language\",\"name\":\"NumPy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NumPy\",\"https://www.wikidata.org/wiki/Q197520\",\"https://www.google.com/search?kgmid=/m/021plb\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]},{\"@type\":\"Thing\",\"description\":\"oxoacid having the structure RC(=O)OH, used as a suffix in systematic name formation to denote the –C(=O)OH group including its carbon atom\",\"name\":\"Carboxylic acid\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Carboxylic_acid\",\"https://www.wikidata.org/wiki/Q134856\",\"https://www.google.com/search?kgmid=/m/01ts1\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - similarity search
  - rest api
  - tanimoto
  - cheminformatics
  - smiles
  - self-hosting
title: Call a REST API for compound similarity search
---

**A rest api for compound similarity search is one JSON POST to `/v1/similarity` with a `smiles`, a Tanimoto `threshold` or `k`, a `limit` and a `db` name, as the [mossflux API docs](https://mossflux.com/docs/api) define it. [mossflux](https://mossflux.com) returns exactly the rows a brute-force scan returns, with no false negatives and no false positives. The public demo at `https://api.mossflux.com` searches ChEMBL 37.**

Public chemistry wrappers such as [PubChemPy](https://github.com/mcs07/PubChemPy) name similarity as a search type. Putting search behind a tool or an agent also needs a full request, a score definition and the server's limits.

With those in hand, you can send a working request, read the score as a number you can check, and choose between a public API and your own server.

> **Key Takeaways**
> - Poll `/ready` and read the `db` name from `GET /v1/databases` before the first query.
> - Compare scores only between mossflux runs, because its fingerprint bits are its own.
> - Size RAM for the whole library, since the index is rebuilt in memory on every start.
> - Use the public demo for public structures, and your own server for private, bulk or offline work.

## How do you call a REST API for compound similarity search?

Calling the mossflux REST API takes four steps: get an endpoint, find the database name, post a similarity query, then post a substructure query. The full field list is on the [mossflux API reference](https://mossflux.com/docs/api).

![A scientist at a computer sends a search for a chemical molecule into a massive digital library.](/blog/rest-api-compound-similarity-search/image-1-119d9db1eb02.webp)

1. Get an endpoint. To run your own, start the `loruorg/mossflux` image (x86-64, REST on port 8080) with the `docker run` command printed on the [deploy page](https://mossflux.com/docs/deploy). `GET /ready` returns 503 until every database is loaded, so poll it before sending queries. It then returns 200.

2. Find the database name. Send `GET /v1/databases`. The names in the response are the values you pass as `db`.

3. Post a similarity query. Send aspirin as `smiles` with a `threshold`, or use `k` in place of `threshold` for the k nearest molecules.

```json
{
  "smiles": "CC(=O)Oc1ccccc1C(=O)O",
  "threshold": 0.7,
  "limit": 10,
  "db": "chembl"
}
```

```sh
curl -X POST https://api.mossflux.com/v1/similarity \
  -H 'Content-Type: application/json' -d @query.json
```

Replace `chembl` with the name from step 2. The response is HTTP 200 and a JSON list of molecules with their Tanimoto scores. If the database holds aspirin, aspirin comes back with `score` 1.0.

4. Post a substructure query. Send the sulfonamide SMARTS `S(=O)(=O)N` to `POST /v1/substructure`. A plain SMILES also works as the `smarts` value.

```json
{
  "smarts": "S(=O)(=O)N",
  "limit": 10,
  "offset": 0,
  "timeout_ms": 5000,
  "db": "chembl"
}
```

The response holds up to 10 matching molecules. Raise `offset` to read the next page. `timeout_ms` sets the deadline for this search.

To run both calls against live data, [try the demo](https://mossflux.com/#demo).

## What does the Tanimoto score mean, and are the hits exact?

There are two query modes:

- A threshold search with `t` returns every molecule with Tanimoto >= `t`.
- A kNN search returns the `k` nearest.

kNN ranks by the exact fraction. Ties go to the lower popcount, then to the earlier row. The order is the same on every run.

The [mossflux API docs](https://mossflux.com/docs/api) state that the server computes its own 2048-bit ECFP4-style fingerprints, which don't match RDKit or other toolkits. It builds them from each SMILES in the database.

`score == 1.0` means equal bits. It doesn't mean the same compound. Several things are out of scope:

- Stereochemistry isn't handled.
- Salts aren't handled.
- Tautomers aren't handled.
- Chirality is parsed and ignored.

Canonicalise your SMILES before loading them.

Nothing in the search is approximate:

- There's no LSH and no ANN stage.
- BitBound pruning uses a rational bound rounded down, so a prune rejects only on a proven bound.
- A `limit` refuses a request instead of changing its answer.

Substructure search runs under a deadline, because subgraph matching is NP-complete. The default is 10 s. The maximum is 60 s.

The [design page](https://mossflux.com/docs/design) describes the engines behind these rules.

## When do you need your own compound similarity search API?

A shared public service is enough while your queries are public, your volume is small and you're online. Run your own engine when:

- The library is private.
- The structures can't leave your network.
- The work is bulk or offline.

[PubChemPy's documentation](https://docs.pubchempy.org/en/latest/guide/pugrest.html) describes PUG REST as "a web service that PubChem provides for programmatic access to its data". Every PUG REST query goes to a shared server and searches only PubChem's records. Read the throttling policy in the PUG REST specification before you plan any bulk run.

With a SMILES file named `inhouse.smi` in the current directory, one command starts the server and a second checks readiness:

```sh
docker run -p 8080:8080 -p 50051:50051 -v "$PWD:/data" loruorg/mossflux serve --db inhouse=/data/inhouse.smi
curl -i http://localhost:8080/ready
```

`--db NAME=PATH` serves a SMILES file as a database, and you can repeat it.

The image is x86-64, so on arm64 you build it from the Dockerfile. The [deploy docs](https://mossflux.com/docs/deploy) cover Compose and Kubernetes manifests, and the [CLI docs](https://mossflux.com/docs/cli) cover `cargo install --git`.

The CLI docs also set the per-request limits:

- Request bodies are capped at 64 KiB.
- Queries are capped at 4,096 bytes.
- Malformed or oversized input is an error with a position.

The deploy docs give the sizing. The index is built in memory at start and isn't saved to disk, so plan for about 2.5 KB of RAM per molecule. ChEMBL 37 (2,896,304 molecules) needs about 5.1 GB of index.

Here's what each side can call:

| Caller | Endpoints or tools |
|---|---|
| REST | `POST /v1/similarity`, `POST /v1/substructure`, `POST /v1/molecule`, `GET /v1/databases`, `/health`, `/ready` |
| Agents | `list_databases`, `similarity_search`, `substructure_search`, `molecule_properties`, `get_molecule` |

## Frequently asked questions

### What does a REST API for compound similarity search do?

A similarity API takes a query structure, usually a SMILES, plus a Tanimoto threshold or k, and returns the matching molecules as JSON. In mossflux that call is `POST /v1/similarity`.

### Can I search my own compounds?

Yes. Your database is a SMILES file that you canonicalise before loading and serve under a name you choose.

### Can an AI agent call the same searches?

Yes. Agents use the same searches as [mossflux MCP tools](https://mossflux.com/docs/api), over HTTP at `/mcp` or over stdio with `mossflux mcp`.

### How fast is it?

The [mossflux benchmarks](https://mossflux.com/docs/benchmarks) give each figure with its machine, dataset, width, threads and trials.

## Start the server on your own library

To run a rest api for compound similarity search on your own library, start the Docker image or install the CLI, point `mossflux serve` at a canonicalised SMILES file, and check `/ready`. Then send the aspirin request (`CC(=O)Oc1ccccc1C(=O)O`) from the first section against your own `db` name.

[Run it on your library](https://mossflux.com/#get). The project is free and open source under MIT OR Apache-2.0, with no paid plan or account, and the [mossflux docs](https://mossflux.com/docs/) hold the full reference.

## Sources

[API · mossflux docs](https://mossflux.com/docs/api) · [mossflux · exact similarity search at billions of molecules…](https://mossflux.com) · [GitHub - mcs07/PubChemPy: Python wrapper for the PubChem…](https://github.com/mcs07/PubChemPy) · [Deploy · mossflux docs](https://mossflux.com/docs/deploy) · [PUG REST - PubChemPy 1.0.5 documentation](https://docs.pubchempy.org/en/latest/guide/pugrest.html) · [Benchmarks · mossflux docs](https://mossflux.com/docs/benchmarks) · [GitHub - loruorg/mossflux](https://mossflux.com/docs/)
