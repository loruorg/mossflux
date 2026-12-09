---
description: An MCP server for chemistry agents exposes searches as tools over stdio or Streamable HTTP. Learn how exact Tanimoto and SMARTS search run on your SMILES file.
faq:
  - answer: An agent can search your own SMILES file once you serve it as a database. Run mossflux serve --db NAME=PATH with a .smi, .smiles, .ism, .can, TSV or ChEMBL chemreps file, gzip included. The index is built in memory at start, and the agent then calls similarity_search and substructure_search. Canonicalise salts, tautomers and stereo first.
    question: Can an agent search my own SMILES file over MCP?
  - answer: The server works with any client that speaks stdio or Streamable HTTP, the two transports the MCP specification defines. Use mossflux mcp to connect over stdio, or point an HTTP client at the /mcp endpoint of mossflux serve to connect over Streamable HTTP.
    question: Does the server work with agent clients other than Claude Code?
  - answer: You can reuse the data behind the public demo, provided you follow its licence. The demo searches ChEMBL 37, which is CC BY-SA 3.0, and the ChEMBL release notes give the licence terms. Your own SMILES file keeps whatever licence it already has.
    question: Can I reuse the data behind the public demo?
  - answer: "An error means the call failed, and an empty list means it ran and no molecule matched. The MCP specification reports tool failures in the result with isError: true. A timed-out substructure search is therefore an error, never a short list."
    question: How does a tool error differ from an empty result?
image: /blog/mcp-server-chemistry-agents/featured-21f016af1f7e.webp
image_alt: Illustration for How to connect an MCP server for chemistry agents
publishDate: "2026-12-09"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/mcp-server-chemistry-agents#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\",\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2329\",\"@type\":\"Thing\",\"description\":\"branch of physical science concerned with the composition, structure and properties of matter\",\"name\":\"Chemistry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemistry\",\"https://www.wikidata.org/wiki/Q2329\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q278487\",\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\"]}],\"datePublished\":\"2026-12-09\",\"description\":\"An MCP server for chemistry agents exposes searches as tools over stdio or Streamable HTTP. Learn how exact Tanimoto and SMARTS search run on your SMILES file.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"An agent can search your own SMILES file once you serve it as a database. Run mossflux serve --db NAME=PATH with a .smi, .smiles, .ism, .can, TSV or ChEMBL chemreps file, gzip included. The index is built in memory at start, and the agent then calls similarity_search and substructure_search. Canonicalise salts, tautomers and stereo first.\"},\"name\":\"Can an agent search my own SMILES file over MCP?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The server works with any client that speaks stdio or Streamable HTTP, the two transports the MCP specification defines. Use mossflux mcp to connect over stdio, or point an HTTP client at the /mcp endpoint of mossflux serve to connect over Streamable HTTP.\"},\"name\":\"Does the server work with agent clients other than Claude Code?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can reuse the data behind the public demo, provided you follow its licence. The demo searches ChEMBL 37, which is CC BY-SA 3.0, and the ChEMBL release notes give the licence terms. Your own SMILES file keeps whatever licence it already has.\"},\"name\":\"Can I reuse the data behind the public demo?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"An error means the call failed, and an empty list means it ran and no molecule matched. The MCP specification reports tool failures in the result with isError: true. A timed-out substructure search is therefore an error, never a short list.\"},\"name\":\"How does a tool error differ from an empty result?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q118876059\",\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q369472\",\"@type\":\"Thing\",\"description\":\"branch of chemistry\",\"name\":\"Computational chemistry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Computational_chemistry\",\"https://www.wikidata.org/wiki/Q369472\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q186011\",\"@type\":\"Thing\",\"description\":\"subdiscipline of chemistry about stereoisomers and the relative spatial arrangement of atoms\",\"name\":\"Stereochemistry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Stereochemistry\",\"https://www.wikidata.org/wiki/Q186011\"]}],\"name\":\"How to connect an MCP server for chemistry agents\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/KH9oDdtWVjj90twB-GrBNczmZl_DZiX3.webp\"},\"url\":\"https://mossflux.com/blog/mcp-server-chemistry-agents\"},{\"@id\":\"https://mossflux.com/blog/mcp-server-chemistry-agents#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2329\"},{\"@id\":\"https://www.wikidata.org/wiki/Q278487\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"@cyanheads/pubchem-mcp-server - GitHub\",\"url\":\"https://github.com/cyanheads/pubchem-mcp-server\"},{\"@type\":\"CreativeWork\",\"name\":\"API · mossflux docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux docs\",\"url\":\"https://mossflux.com/docs/\"},{\"@type\":\"CreativeWork\",\"name\":\"Ypotheto Computational Chemistry MCP Server - GitHub\",\"url\":\"https://github.com/ypotheto/compchem-mcp\"},{\"@type\":\"CreativeWork\",\"name\":\"Deploy · mossflux docs\",\"url\":\"https://mossflux.com/docs/deploy\"},{\"@type\":\"CreativeWork\",\"name\":\"Correctness · mossflux docs\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"Tools - Model Context Protocol Specification\",\"url\":\"https://modelcontextprotocol.io/specification/2025-06-18/server/tools\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mossflux - GitHub\",\"url\":\"https://github.com/loruorg/mossflux\"},{\"@type\":\"CreativeWork\",\"name\":\"Connect Claude Code to tools via MCP\",\"url\":\"https://docs.claude.com/en/docs/claude-code/mcp\"},{\"@type\":\"CreativeWork\",\"name\":\"Transports - Model Context Protocol specification\",\"url\":\"https://modelcontextprotocol.io/specification/2025-03-26/basic/transports\"},{\"@type\":\"CreativeWork\",\"name\":\"Design · mossflux docs\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"Benchmarks · mossflux docs\",\"url\":\"https://mossflux.com/docs/benchmarks\"},{\"@type\":\"CreativeWork\",\"name\":\"Transports - Model Context Protocol\",\"url\":\"https://modelcontextprotocol.io/specification/2025-06-18/basic/transports\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com\"},{\"@type\":\"CreativeWork\",\"name\":\"CLI · mossflux docs\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mossflux - GitHub\",\"url\":\"https://mossflux.com/#get\"}],\"dateModified\":\"2026-12-09\",\"datePublished\":\"2026-12-09\",\"description\":\"An MCP server for chemistry agents exposes searches as tools over stdio or Streamable HTTP. Learn how exact Tanimoto and SMARTS search run on your SMILES file.\",\"headline\":\"How to connect an MCP server for chemistry agents\",\"image\":\"https://api.birchseek.com/m/KH9oDdtWVjj90twB-GrBNczmZl_DZiX3.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/mcp-server-chemistry-agents#webpage\"},\"keywords\":[\"mcp server for chemistry agents\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/mcp-server-chemistry-agents#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q118876059\"},{\"@id\":\"https://www.wikidata.org/wiki/Q369472\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"},{\"@id\":\"https://www.wikidata.org/wiki/Q186011\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":2171},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"numerical programming package for the Python programming language\",\"name\":\"NumPy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NumPy\",\"https://www.wikidata.org/wiki/Q197520\",\"https://www.google.com/search?kgmid=/m/021plb\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\",\"https://www.google.com/search?kgmid=/m/047gplc\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - mcp
  - cheminformatics
  - similarity search
  - substructure search
  - smiles
  - ai agents
title: How to connect an MCP server for chemistry agents
---

**An MCP server for chemistry agents turns chemistry operations into named tools that an agent discovers and calls over stdio or Streamable HTTP. For library-scale work, [mossflux's five tools](https://mossflux.com/docs/api) (`list_databases`, `similarity_search`, `substructure_search`, `molecule_properties`, `get_molecule`) run exact Tanimoto similarity and SMARTS substructure search over your own SMILES file, with stated limits, and exact means the same rows as [a brute-force scan](https://mossflux.com/docs/).**

You want a language model to find every molecule in ChEMBL or your own SMILES file that matches a query, and a recalled guess won't do. That job is library search, which differs from looking up public data. Many existing servers wrap a [public database such as PubChem](https://github.com/cyanheads/pubchem-mcp-server). Others wrap [toolkits of property and simulation calculators](https://github.com/ypotheto/compchem-mcp).

Choosing an MCP server for chemistry agents means matching it to where the data lives, picking a transport, and knowing what each returned row guarantees.

> **Key Takeaways**
> - A request limit refuses the request; it never changes an answer.
> - A timed-out substructure search returns an error, never a partial list. The default deadline is 10 s, the maximum 60 s.
> - The index lives in memory: ChEMBL 37 (2,896,304 molecules) takes 5.1 GB, about 2.5 KB per molecule.

## What is an MCP server for chemistry agents?

An MCP server for chemistry agents is a program that exposes chemistry operations as named tools an AI agent can discover and call over the Model Context Protocol. Each tool has an input schema and returns structured results or a tool error. The server runs over stdio locally or Streamable HTTP remotely.

![Illustration for What is an MCP server for chemistry agents?](/blog/mcp-server-chemistry-agents/image-1-940298d4de53.webp)

A client lists the tools, calls one by name, reads a structured result, and handles a tool error if the call fails. [The MCP specification](https://modelcontextprotocol.io/specification/2025-06-18/server/tools) says: "To discover available tools, clients send a `tools/list` request."

Each entry in the reply carries a tool name and an input schema, so an MCP server for chemistry agents doesn't need a human to write field names into a prompt.

mossflux runs one engine behind REST, gRPC and MCP, so the five tools mirror the REST endpoints. The [API reference](https://mossflux.com/docs/api) lists each field and limit.

| Tool | Input fields |
|---|---|
| `list_databases` | none |
| `similarity_search` | `smiles`, `threshold`, `k`, `limit`, `db` |
| `substructure_search` | `smarts`, `limit`, `offset`, `timeout_ms`, `db` |
| `molecule_properties` | a SMILES |
| `get_molecule` | a database and a molecule id |

Here is a `tools/call` request for a similarity search on aspirin, `CC(=O)Oc1ccccc1C(=O)O`. It sets `threshold`, so it returns every molecule at or above that Tanimoto score. Send `k` instead for the nearest neighbours.

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "tools/call",
  "params": {
    "name": "similarity_search",
    "arguments": {
      "smiles": "CC(=O)Oc1ccccc1C(=O)O",
      "threshold": 0.7,
      "limit": 10,
      "db": "your_db"
    }
  }
}
```

A request the server refuses, or a substructure search that passes `timeout_ms`, comes back as a tool error instead of a shortened list.

A model's recalled structures can't be searched or verified against a library. That's why an MCP server for chemistry agents matters: a tool call returns rows you can check against the database.

## Lookup, property suite or your own library: which server fits?

The right server depends on the job: a lookup wrapper for public compounds, a property suite for calculation, and library search when the compound set is yours.

| Criterion | Public-database wrapper | Property or simulation suite | Library search (mossflux) |
| --- | --- | --- | --- |
| Who holds the data | Database operator | Nobody; it computes from your input | You, as a SMILES file |
| What a query is | Name, identifier or structure | A structure plus a calculation | SMILES, SMARTS, threshold or k |
| What the agent gets back | Records and cross-references | Calculated values | Matching rows with scores |
| Where it runs | Your machine or a public host | Local libraries | Your own host, self-hosted |

The [`cyanheads` PubChem server](https://github.com/cyanheads/pubchem-mcp-server) describes itself as searching "the PubChem chemical database for compounds, properties, safety data, bioactivity, cross-references, and entity summaries via MCP." The data stays at PubChem, and the agent gets records back.

The Ypotheto server sits at the other end. Its [README](https://github.com/ypotheto/compchem-mcp) says it gives AI assistants "access to computational chemistry, cheminformatics, molecular modeling" and more, so the work is calculation on a structure you supply.

Similarity shows the split most clearly. A similarity query over a SMILES file you host runs on your compounds and nothing else.

[mossflux's repository](https://github.com/loruorg/mossflux) states that mossflux is free and open source under MIT OR Apache-2.0, and self-hosted.

Your own library needs your own server, set up as the [deploy docs](https://mossflux.com/docs/deploy) describe.

No single MCP server for chemistry agents fits every job: a wrapper's the wrong tool for private compounds, and a library server's the wrong tool for a safety data sheet. mossflux doesn't compute simulations.

## How do you connect an agent to an MCP server for chemistry?

You connect an agent to mossflux by installing the CLI, then choosing stdio for a local file or Streamable HTTP for a running server. The [MCP transports specification](https://modelcontextprotocol.io/specification/2025-03-26/basic/transports) defines these two transports, and Streamable HTTP replaced the earlier HTTP+SSE transport.

1. Install from source. You need Rust 1.95 or later. The [CLI reference](https://mossflux.com/docs/cli) lists every subcommand.

   ```sh
   RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli
   ```

2. Run it locally over stdio. Start `mossflux mcp` and point it at your SMILES file, with the arguments the CLI reference gives, then register that command as a stdio server in your client.

3. Serve it remotely. Run `mossflux serve --db NAME=PATH`, with `NAME` as the database name and `PATH` as the SMILES file. The [deployment guide](https://mossflux.com/docs/deploy) notes that the index is built in memory at start and isn't saved to disk, so every restart rebuilds it. `GET /ready` returns 503 while the index loads, then 200.

4. Register the endpoint in Claude Code. [Claude Code's documentation](https://docs.claude.com/en/docs/claude-code/mcp) gives `claude mcp add --transport http` for remote servers.

   ```sh
   claude mcp add --transport http mossflux https://api.mossflux.com/mcp
   ```

Once it's added, ask the agent to list the databases: it calls `list_databases` and reports the ChEMBL 37 database.

For your own library, replace the demo URL with the address of your `mossflux serve` instance, ending in `/mcp`. You can [try the demo](https://mossflux.com/#demo) before you build anything.

If a step fails, check these in order:

- 503 on `/ready`: the index is still building. Wait and poll again.
- Connection refused: confirm port 8080 and the `/mcp` path.
- A stdio client shows no tools: run the `mossflux mcp` command by hand and check that it starts without an error.
- Illegal instruction on start: the binary was built on a different CPU. Rebuild it on the machine that runs it.

## How do similarity and substructure search behave over MCP?

Similarity search compares fingerprints with Tanimoto, and substructure search matches a SMARTS pattern against each molecule's atoms and bonds; in both cases the agent sends a plain string and the server does the rest.

Tanimoto on binary fingerprints is the count of bits set in both molecules divided by the count set in either. The agent picks one of two modes:

- Threshold search returns every molecule with Tanimoto >= t.
- kNN search returns the k nearest.

The server computes its own 2048-bit ECFP4-style fingerprints, so a similarity query is just a SMILES. The [design notes](https://mossflux.com/docs/design), which cover the engines in more detail, state that the bits mossflux sets are its own and don't match RDKit's.

BitBound pruning rests on popcount. If two molecules have A and B bits set, Tanimoto can't exceed min(A,B)/max(A,B). Molecules whose popcount is too far from the query's can't reach t, so the server skips them.

SMARTS extends SMILES with query primitives. A SMILES is a valid SMARTS, so `c1ccccc1` works as a query unchanged.

The path screen is a superset filter that never drops a match.

Here are the two inputs an agent would send to a database called `chembl` (the name is set with `--db` when the server starts):

```json
{"smiles": "CC(=O)Oc1ccccc1C(=O)O", "threshold": 0.7, "limit": 20, "db": "chembl"}
{"smarts": "S(=O)(=O)N", "limit": 20, "timeout_ms": 10000, "db": "chembl"}
```

- The first line is aspirin as a threshold search at 0.7.
- The second finds every sulfonamide.

The `limit` caps the hits returned and doesn't change which molecules match.

## What does exact mean for an agent's search results?

Exact means the server returns the same rows as a brute-force scan of the database, with no false negatives and no false positives. [The mossflux docs](https://mossflux.com/docs/) put it as "Every answer is exactly what a brute-force scan returns."

A prune rejects a molecule only on a proven bound.

kNN ranks by exact fraction.

A limit refuses; it never changes an answer. Each request is capped at 10,000 hits and 4 concurrent searches by default, and searches beyond four wait. The [API docs](https://mossflux.com/docs/api) list these limits with the endpoint fields.

A substructure search under a deadline returns an error, never a partial list.

A short SMARTS query can still take exponential time, which is why the deadline exists. The server default is 10 s and the maximum is 60 s.

[The MCP tools specification](https://modelcontextprotocol.io/specification/2025-06-18/server/tools) separates tool execution errors, which come back in the tool result with an error flag, from successful results. A timeout is that kind of error, so an agent never reads it as zero matches. Its next step is a narrower SMARTS or a longer deadline.

Substructure results are tested against a brute-force oracle (`brute.rs`) and against RDKit, where 114 of 114 queries agree.

One engine sits behind REST, gRPC and MCP, so an agent and a service integration cannot disagree on the same query.

## What are the limits, and what is not claimed?

mossflux's limits sit in what it reads from your SMILES and in its in-memory index, and its docs list what it does not claim about search method and speed.

1. Stereochemistry is ignored.
2. Salts and tautomers are not handled.
3. Other formats are not read.
4. Canonicalise before ingestion. Settling salts, tautomers and stereo is your job.
5. Inputs have size limits. Malformed input is an error with a byte position or line number.
6. The index lives in memory. ChEMBL 37 (2,896,304 molecules) builds in 33 to 41 s into a 5.1 GB index, about 2.5 KB of RAM per molecule. The [deploy docs](https://mossflux.com/docs/deploy) cover sizing.
7. The Docker image is x86-64 only. On arm64, build the image from the Dockerfile.

The one speed figure here is 2.64x to 2.77x faster than FPSim2, from the [benchmark tables](https://mossflux.com/docs/benchmarks), which list each run's conditions. The machine was an AMD EPYC 9645 VM, with 256-bit Morgan r=2 fingerprints on ChEMBL 37 (2.9M molecules), 1 mossflux thread against 1 FPSim2 worker, search only, median of 11.

Those timings predate the 2026-10-03 hardening pass and were not re-measured; the exactness gates pass on the new code.

The docs also state what mossflux does not claim:

- Search is exact only.
- No billion-scale substructure rate.
- No aggregate win over Arthor.

## Frequently asked questions

### Can an agent search my own SMILES file over MCP?

Yes, once you serve the file as a database. The [CLI reference](https://mossflux.com/docs/cli) says to run `mossflux serve --db NAME=PATH` with a `.smi`, `.smiles`, `.ism`, `.can`, TSV or ChEMBL chemreps file, gzip included. The agent then calls `similarity_search` and `substructure_search` against the index built in memory at start.

### Does the server work with agent clients other than Claude Code?

It works with any client that speaks stdio or Streamable HTTP, the two transports the [MCP specification](https://modelcontextprotocol.io/specification/2025-06-18/basic/transports) defines. Use `mossflux mcp` for stdio, or the `/mcp` endpoint of `mossflux serve` for HTTP.

### Can I reuse the data behind the public demo?

You can reuse it under its licence. [The demo](https://mossflux.com) searches ChEMBL 37, which is CC BY-SA 3.0. Your own SMILES file keeps whatever licence it already has.

### How does a tool error differ from an empty result?

An error means the call failed, and an empty list means it ran and no molecule matched. [The MCP specification](https://modelcontextprotocol.io/specification/2025-06-18/server/tools) reports tool failures in the result with `isError: true`, so a timed-out substructure search is an error, never a short list.

## Point an agent at your own compound library

Pick one SMILES file from your own work and canonicalise its salts, tautomers and stereo first. Then install the CLI [from the GitHub repository](https://github.com/loruorg/mossflux), since there are no prebuilt binaries and no crates.io release, and serve the file:

```sh
cargo install --git https://github.com/loruorg/mossflux mossflux-cli
mossflux serve --db mylib=compounds.smi
```

Register the `/mcp` endpoint with your agent client, for example `claude mcp add --transport http mossflux http://localhost:8080/mcp`. Ask for the nearest neighbours of aspirin, `CC(=O)Oc1ccccc1C(=O)O`, and check the hits against compounds you expect to see.

The [mossflux docs](https://mossflux.com/docs/) cover the full API. mossflux is free and open source under MIT OR Apache-2.0, with no paid plan. [Run it on your library](https://mossflux.com/#get).

## Sources

[@cyanheads/pubchem-mcp-server - GitHub](https://github.com/cyanheads/pubchem-mcp-server) · [API · mossflux docs](https://mossflux.com/docs/api) · [mossflux docs](https://mossflux.com/docs/) · [Ypotheto Computational Chemistry MCP Server - GitHub](https://github.com/ypotheto/compchem-mcp) · [Correctness · mossflux docs](https://mossflux.com/docs/correctness) · [Deploy · mossflux docs](https://mossflux.com/docs/deploy) · [Tools - Model Context Protocol Specification](https://modelcontextprotocol.io/specification/2025-06-18/server/tools) · [Benchmarks · mossflux docs](https://mossflux.com/docs/benchmarks). Every other source is linked where the article cites it.
