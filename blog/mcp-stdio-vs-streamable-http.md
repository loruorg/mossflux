---
description: MCP stdio vs Streamable HTTP? Use stdio for a local subprocess and Streamable HTTP for a server behind a URL. Compare setup, memory cost and security for each.
faq:
  - answer: "The standalone HTTP+SSE transport is deprecated: the 2025-03-26 revision of the MCP specification replaced it with Streamable HTTP. Server-Sent Events as a format is still in use, because a Streamable HTTP server may answer a request with an SSE stream instead of a single JSON response."
    question: Is SSE deprecated in MCP?
  - answer: "Stdio isn't deprecated: it remains one of MCP's two standard transports, alongside Streamable HTTP. The client starts the server as a local process, then exchanges messages with it over standard input and output. A local server therefore needs no move to HTTP."
    question: Is stdio deprecated in MCP?
  - answer: "A stdio server can't take remote connections directly, because the client launches it as a local subprocess with no network listener. For remote use, add a bridge that translates HTTP to stdio, or run a server with its own Streamable HTTP transport."
    question: Can a stdio MCP server be used remotely?
  - answer: "MCP no longer supports JSON-RPC batching: the 2025-06-18 revision removed it, after the 2025-03-26 revision had added it. On Streamable HTTP, each message is its own HTTP POST, so a client that packs several calls into one JSON array must split them."
    question: Does MCP still support JSON-RPC batching?
image: /blog/mcp-stdio-vs-streamable-http/featured-3fc4aa14a7e3.webp
image_alt: An illustration of two distinct data processing machines in a dark green laboratory setting with glowing connections.
publishDate: "2027-01-01"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/mcp-stdio-vs-streamable-http#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\",\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q7455583\",\"@type\":\"Thing\",\"description\":\"web push technology\",\"name\":\"Server-sent events\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Server-sent_events\",\"https://www.wikidata.org/wiki/Q7455583\",\"https://www.google.com/search?kgmid=/m/0bbzryw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1164443\",\"@type\":\"Thing\",\"description\":\"JSON-based wire protocol for remote procedure calls\",\"name\":\"JSON-RPC\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JSON-RPC\",\"https://www.wikidata.org/wiki/Q1164443\",\"https://www.google.com/search?kgmid=/m/06wb0l\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\",\"@type\":\"Thing\",\"description\":\"text-based open standard designed for human-readable data interchange\",\"name\":\"JSON\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JSON\",\"https://www.wikidata.org/wiki/Q2063\",\"https://www.google.com/search?kgmid=/m/05cntt\"]}],\"datePublished\":\"2027-01-01\",\"description\":\"MCP stdio vs Streamable HTTP? Use stdio for a local subprocess and Streamable HTTP for a server behind a URL. Compare setup, memory cost and security for each.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The standalone HTTP+SSE transport is deprecated: the 2025-03-26 revision of the MCP specification replaced it with Streamable HTTP. Server-Sent Events as a format is still in use, because a Streamable HTTP server may answer a request with an SSE stream instead of a single JSON response.\"},\"name\":\"Is SSE deprecated in MCP?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Stdio isn't deprecated: it remains one of MCP's two standard transports, alongside Streamable HTTP. The client starts the server as a local process, then exchanges messages with it over standard input and output. A local server therefore needs no move to HTTP.\"},\"name\":\"Is stdio deprecated in MCP?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A stdio server can't take remote connections directly, because the client launches it as a local subprocess with no network listener. For remote use, add a bridge that translates HTTP to stdio, or run a server with its own Streamable HTTP transport.\"},\"name\":\"Can a stdio MCP server be used remotely?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"MCP no longer supports JSON-RPC batching: the 2025-06-18 revision removed it, after the 2025-03-26 revision had added it. On Streamable HTTP, each message is its own HTTP POST, so a client that packs several calls into one JSON array must split them.\"},\"name\":\"Does MCP still support JSON-RPC batching?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q2764521\",\"@type\":\"Thing\",\"description\":\"request method supported by the HTTP protocol\",\"name\":\"POST\",\"sameAs\":[\"https://en.wikipedia.org/wiki/POST_(HTTP)\",\"https://www.wikidata.org/wiki/Q2764521\",\"https://www.google.com/search?kgmid=/m/05p7hcr\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q132364\",\"@type\":\"Thing\",\"description\":\"system for exchanging messages between computing systems\",\"name\":\"Communication protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Communication_protocol\",\"https://www.wikidata.org/wiki/Q132364\",\"https://www.google.com/search?kgmid=/g/11_ym4_t2\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2534297\",\"@type\":\"Thing\",\"description\":\"computing process spawned by a parent process\",\"name\":\"Child process\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Child_process\",\"https://www.wikidata.org/wiki/Q2534297\",\"https://www.google.com/search?kgmid=/g/121zpl6v\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q184914\",\"@type\":\"Thing\",\"description\":\"special character in computing signifying the end of a line of text\",\"name\":\"Newline\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Newline\",\"https://www.wikidata.org/wiki/Q184914\",\"https://www.google.com/search?kgmid=/m/01jmrt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q212108\",\"@type\":\"Thing\",\"description\":\"act of confirming the truth of an attribute of a datum or entity, often used as part of access control\",\"name\":\"Authentication\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Authentication\",\"https://www.wikidata.org/wiki/Q212108\",\"https://www.google.com/search?kgmid=/m/0cw7p\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q44484\",\"@type\":\"Thing\",\"description\":\"HTTP over Transport Layer Security (TLS)\",\"name\":\"HTTPS\",\"sameAs\":[\"https://en.wikipedia.org/wiki/HTTPS\",\"https://www.wikidata.org/wiki/Q44484\",\"https://www.google.com/search?kgmid=/m/03jkw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q42253\",\"@type\":\"Thing\",\"description\":\"web address to a particular file or page\",\"name\":\"URL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/URL\",\"https://www.wikidata.org/wiki/Q42253\",\"https://www.google.com/search?kgmid=/m/07xy0\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q5205813\",\"@type\":\"Thing\",\"description\":\"type of computer attack\",\"name\":\"DNS rebinding\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DNS_rebinding\",\"https://www.wikidata.org/wiki/Q5205813\",\"https://www.google.com/search?kgmid=/m/02z2m61\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q118876059\",\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]}],\"name\":\"Should you use MCP stdio or Streamable HTTP?\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/yw7rV2hQmQlc1ggaACG01MyPw4W0oUss.webp\"},\"url\":\"https://mossflux.com/blog/mcp-stdio-vs-streamable-http\"},{\"@id\":\"https://mossflux.com/blog/mcp-stdio-vs-streamable-http#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\"},{\"@id\":\"https://www.wikidata.org/wiki/Q7455583\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1164443\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"MCP Transports: stdio vs SSE vs Streamable HTTP | AgentCat\",\"url\":\"https://agentcat.com/guides/comparing-stdio-sse-streamablehttp/\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux API (REST, MCP, gRPC)\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"MCP Transport: stdio vs Streamable HTTP - wati.io\",\"url\":\"https://www.wati.io/en/blog/mcp-stdio-vs-streamable-http/\"},{\"@type\":\"CreativeWork\",\"name\":\"Connect Claude Code to tools via MCP\",\"url\":\"https://code.claude.com/docs/en/mcp\"},{\"@type\":\"CreativeWork\",\"name\":\"Transports - Model Context Protocol\",\"url\":\"https://modelcontextprotocol.io/specification/2025-06-18/basic/transports\"},{\"@type\":\"CreativeWork\",\"name\":\"MCP transports: stdio vs Streamable HTTP, and SSE\",\"url\":\"https://mcpprobe.com/guides/mcp-transports-stdio-vs-streamable-http\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux deploy documentation\",\"url\":\"https://mossflux.com/docs/deploy\"},{\"@type\":\"CreativeWork\",\"name\":\"MCP specification changelog, 2026-07-28 revision\",\"url\":\"https://modelcontextprotocol.io/specification/2026-07-28/changelog\"},{\"@type\":\"CreativeWork\",\"name\":\"Security Best Practices - Model Context Protocol\",\"url\":\"https://modelcontextprotocol.io/docs/tutorials/security/security_best_practices\"},{\"@type\":\"CreativeWork\",\"name\":\"Transports - Model Context Protocol\",\"url\":\"https://modelcontextprotocol.io/specification/2025-11-25/basic/transports\"},{\"@type\":\"CreativeWork\",\"name\":\"Authorization - Model Context Protocol\",\"url\":\"https://modelcontextprotocol.io/specification/2025-11-25/basic/authorization\"},{\"@type\":\"CreativeWork\",\"name\":\"Key Changes, MCP specification 2025-06-18\",\"url\":\"https://modelcontextprotocol.io/specification/2025-06-18/changelog\"},{\"@type\":\"CreativeWork\",\"name\":\"Key Changes, MCP specification 2025-03-26\",\"url\":\"https://modelcontextprotocol.io/specification/2025-03-26/changelog\"},{\"@type\":\"CreativeWork\",\"name\":\"How to connect an MCP server for chemistry agents\",\"url\":\"https://mossflux.com/blog/mcp-server-chemistry-agents\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com\"}],\"dateModified\":\"2027-01-01\",\"datePublished\":\"2027-01-01\",\"description\":\"MCP stdio vs Streamable HTTP? Use stdio for a local subprocess and Streamable HTTP for a server behind a URL. Compare setup, memory cost and security for each.\",\"headline\":\"Should you use MCP stdio or Streamable HTTP?\",\"image\":\"https://api.birchseek.com/m/yw7rV2hQmQlc1ggaACG01MyPw4W0oUss.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/mcp-stdio-vs-streamable-http#webpage\"},\"keywords\":[\"mcp stdio vs streamable http\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/mcp-stdio-vs-streamable-http#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q2764521\"},{\"@id\":\"https://www.wikidata.org/wiki/Q132364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2534297\"},{\"@id\":\"https://www.wikidata.org/wiki/Q184914\"},{\"@id\":\"https://www.wikidata.org/wiki/Q212108\"},{\"@id\":\"https://www.wikidata.org/wiki/Q44484\"},{\"@id\":\"https://www.wikidata.org/wiki/Q42253\"},{\"@id\":\"https://www.wikidata.org/wiki/Q5205813\"},{\"@id\":\"https://www.wikidata.org/wiki/Q118876059\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":2084},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"type of molecular fingerprint\",\"name\":\"extended-connectivity fingerprint\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q126094665\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"academic discipline in cheminformatics\",\"name\":\"Virtual screening\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Virtual_screening\",\"https://www.wikidata.org/wiki/Q4112105\",\"https://www.google.com/search?kgmid=/m/025tl5f\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - mcp transports
  - stdio
  - streamable http
  - mcp security
  - chemistry search
  - json-rpc
title: Should you use MCP stdio or Streamable HTTP?
---

**For MCP stdio vs Streamable HTTP, use stdio when the client should run the server as a local subprocess, and use Streamable HTTP when the server should sit behind a URL. The [tools and JSON-RPC messages](https://agentcat.com/guides/comparing-stdio-sse-streamablehttp/) are the same on both, so you're choosing who owns the process and who can reach it.**

The choice comes up when a chemistry search server works well on one laptop and a colleague asks to search the same SMILES file. With mossflux, the `similarity_search` tool is available [over stdio through `mossflux mcp`](https://mossflux.com/docs/api) and over Streamable HTTP at `/mcp` when you run `mossflux serve`.

> **Key Takeaways**
> - Each stdio client [starts its own server process](https://www.wati.io/en/blog/mcp-stdio-vs-streamable-http/), so startup work and memory repeat.
> - The 2026-07-28 MCP revision removed protocol-level sessions and the `initialize` handshake. Pass an explicit handle when calls must share state.
> - SSE resumability is gone from the 2026-07-28 revision, so a client must reissue a request lost in flight.
> - Before you expose an HTTP endpoint, validate the `Origin` header, require authentication and turn on TLS.

## MCP stdio vs Streamable HTTP: which should you use?

Choose between MCP stdio and Streamable HTTP by where the server runs, who keeps it running and whether queries may leave the machine. [AgentCat's transport comparison](https://agentcat.com/guides/comparing-stdio-sse-streamablehttp/) pairs stdio with a local subprocess that the client launches, and Streamable HTTP with a network service behind a URL.

![Illustration for MCP stdio vs Streamable HTTP: which should you use?](/blog/mcp-stdio-vs-streamable-http/image-1-b12391eabdac.webp)

| Criterion | stdio | Streamable HTTP |
| --- | --- | --- |
| Who starts the server | The MCP client | You or your platform team |
| Where it runs | Same machine as the client | Any host with a reachable URL |
| Message framing | One JSON-RPC message per line | HTTP POST; JSON or SSE reply |
| Logging | stderr | The service's own logs |
| Credentials | Process environment | HTTP authorisation |
| Typical fit | A SMILES file on your laptop | A library on a server |

A similarity search takes the same arguments on either transport, so you can switch later without redesigning the tool.

On the wire, MCP stdio vs Streamable HTTP comes down to framing. According to [Wati's transport guide](https://www.wati.io/en/blog/mcp-stdio-vs-streamable-http/), a stdio server exchanges newline-delimited JSON-RPC over stdin and stdout. Streamable HTTP accepts POST requests at one endpoint and answers with a single JSON response or a request-scoped SSE stream.

Three checks settle most MCP stdio vs Streamable HTTP decisions:

| Check | Pick stdio if | Pick Streamable HTTP if |
| --- | --- | --- |
| Who launches the server? | Your desktop client starts and stops it | It must keep running after the client closes |
| Where does the library live? | On your own disk | On another host |
| May queries leave the machine? | No, and you trust the server command | Yes, to a host you trust |

Stdio is the better fit for a computational chemist with one local SMILES file. The client starts the server beside the file, and there's no network service to look after.

Streamable HTTP fits a platform team with an in-house collection on a server the team runs. The team then controls the host, the library file and the logs.

Once the transport is settled, compare the search itself with the criteria for [choosing an AI chemistry search MCP tool](https://mossflux.com/blog/ai-chemistry-search-mcp-tool).

## How does setup differ for MCP stdio vs Streamable HTTP?

Setup on stdio names a command to run, setup on Streamable HTTP names a URL to call, and the tool call inside is the same JSON-RPC request on both.

Anthropic's [Claude Code MCP documentation](https://code.claude.com/docs/en/mcp) gives a syntax for each. Applied to mossflux, an exact molecular search server, the commands are:

| Transport | Claude Code setup | What you supply |
|---|---|---|
| stdio | `claude mcp add --transport stdio mossflux -- mossflux mcp` | A command (`mossflux`) and its argument (`mcp`) |
| Streamable HTTP | `claude mcp add --transport http mossflux https://api.mossflux.com/mcp` | A URL |

Everything after `--` is the command that Claude Code launches. Add your SMILES file there too, using the database argument in the mossflux docs. The full setup is in [how to connect an MCP server for chemistry agents](https://mossflux.com/blog/mcp-server-chemistry-agents).

### One aspirin search, sent two ways

This example asks `similarity_search` for neighbours of aspirin, `CC(=O)Oc1ccccc1C(=O)O`, with a Tanimoto threshold of 0.7.

On stdio, the client writes the request to the server's stdin as [one line, ending in a newline](https://www.wati.io/en/blog/mcp-stdio-vs-streamable-http/):

```json
{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"similarity_search","arguments":{"smiles":"CC(=O)Oc1ccccc1C(=O)O","threshold":0.7},"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"example-client","version":"1.0.0"},"io.modelcontextprotocol/clientCapabilities":{}}}}
```

On Streamable HTTP, each message is an [HTTP POST to one endpoint](https://mcpprobe.com/guides/mcp-transports-stdio-vs-streamable-http). The same object becomes the body, under a set of headers:

```http
POST /mcp HTTP/1.1
Host: api.mossflux.com
Content-Type: application/json
Accept: application/json, text/event-stream
MCP-Protocol-Version: 2026-07-28
Mcp-Method: tools/call
Mcp-Name: similarity_search

{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"similarity_search","arguments":{"smiles":"CC(=O)Oc1ccccc1C(=O)O","threshold":0.7},"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"example-client","version":"1.0.0"},"io.modelcontextprotocol/clientCapabilities":{}}}}
```

The `_meta` block carries the protocol version and client details with the request. The 2026-07-28 revision removed the `initialize` handshake, so there's no opening exchange to hold them.

Your MCP client normally writes these fields and headers for you. If you write your own client, check each name against the specification revision you target.

### Where the replies and logs go

When an HTTP server answers with an SSE (server-sent events) stream, it can send several messages in one reply.

A stdio server replies on stdout, which has a strict rule. The [2025-06-18 MCP Transports page](https://modelcontextprotocol.io/specification/2025-06-18/basic/transports) bars a server from writing anything there that isn't a valid MCP message.

A stray print to stdout can therefore corrupt the exchange. Logs may go to stderr, so send a wrapper script's debug output there.

## What does MCP stdio vs Streamable HTTP cost in memory?

With an in-memory index, one process per client costs a full index build and a full copy of the index in RAM for every stdio client. A Streamable HTTP server loads the data once and answers from that copy. The gap is small for a light server and large for a data-heavy one.

mossflux builds its index in memory at every start. Its [deploy documentation](https://mossflux.com/docs/deploy) lists ChEMBL 37, with 2,896,304 molecules, as a 33 to 41 s build and a 5.1 GB index.

For your own file, the same documentation says to plan for about 2.5 KB of RAM per molecule. You can [run mossflux on your library](https://mossflux.com/#get) and time the start yourself.

A shared server has its own waits. The [mossflux API documentation](https://mossflux.com/docs/api) says `/ready` returns 503 until every database is loaded, so clients should hold their queries until it returns 200. The server also runs 4 concurrent searches by default, and further searches wait.

## What changed in the stateless 2026-07-28 MCP revision?

The 2026-07-28 MCP revision removes [protocol-level sessions and the initialize handshake](https://www.wati.io/en/blog/mcp-stdio-vs-streamable-http/), so every request has to stand on its own. State that spans calls travels as an explicit handle in tool arguments.

The [specification's changelog](https://modelcontextprotocol.io/specification/2026-07-28/changelog) lists three changes that affect clients and servers:

- **Sessions:** The protocol has no sessions and no `Mcp-Session-Id` header. If a tool saves a hit list for a later call, it returns a handle, such as a list ID, and the model passes that ID as an argument.
- **Handshake:** The protocol version and client capabilities travel in each request's `_meta` fields.
- **Resumability:** A request lost to a broken stream must be sent again, because `Last-Event-ID` can't resume it. 

Sending a request again is simple for a read-only search. Run `similarity_search` twice with aspirin against an unchanged database, and the second call changes no stored data. The server does repeat the search work, so a retry costs compute time.

A tool that writes or sends needs more care. If the stream breaks after a tool has ordered a compound, the client can't tell whether the order went through, and a blind retry could place a second one. A unique order key in the tool arguments lets the server recognise the repeat.

Long SMARTS searches add a separate limit. SMARTS describes a structural pattern, and [substructure matching is NP-complete](https://mossflux.com/blog/substructure-search-np-complete), so a short query can take exponential time.

mossflux therefore applies a deadline to matching: 10 s by default and 60 s at most, according to its [API documentation](https://mossflux.com/docs/api). Past the deadline it returns an error, never a partial list.

Three separate limits can end a search:

- **Deadline:** runs on the server.
- **Transport cancellation:** the client's signal to stop a request.
- **Client timeout:** how long the client will wait.

Check both ends. If your client gives up after 5 s, a search with a 10 s deadline hasn't reached its own limit.

## How does security compare for MCP stdio vs Streamable HTTP?

On stdio, security depends on whether you trust the command you launch, while on Streamable HTTP it depends on who can reach the endpoint and how it checks them.

| Criterion | stdio | Streamable HTTP |
| --- | --- | --- |
| Main risk | Untrusted command | Unwanted callers, DNS rebinding |
| Credentials | Environment | HTTP authorisation |
| First control | Vet the command | Validate `Origin` |
| Where a SMILES goes | Local process | Server's host |

A stdio server runs as a program on your machine. MCP's [security best practices](https://modelcontextprotocol.io/docs/tutorials/security/security_best_practices) warn that attackers who compromise a local server "can execute any command with MCP client privileges". Read the full command, check its source and limit which files it can open.

Credentials on stdio come from the process environment. The 2025-11-25 [MCP authorisation specification](https://modelcontextprotocol.io/specification/2025-11-25/basic/authorization) says stdio implementations should "retrieve credentials from the environment". Pass only the variables the server needs.

For HTTP, the 2025-11-25 [Transports page](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports) says servers must validate the `Origin` header to prevent DNS rebinding attacks. In such an attack, a website you visit could reach a server on your own machine. The same page says local servers should bind only to localhost.

If other machines can reach the endpoint, require authentication and put TLS in front of it. Localhost binding no longer protects you there.

Query confidentiality also depends on the transport. A SMILES sent to a remote endpoint leaves your machine, whereas a stdio server receives it locally. Your MCP client or model provider may still see the query on either transport, and a local server can make network calls of its own.

Keep confidential structures out of the public demo, which isn't a hosted product for private libraries. Run [chemistry search via MCP on your own data](https://mossflux.com/blog/chemistry-search-mcp) instead, and check what your model provider retains.

## Frequently asked questions

### Is SSE deprecated in MCP?

The standalone HTTP+SSE transport is deprecated: the 2025-03-26 revision of the MCP specification [replaced it with Streamable HTTP](https://www.wati.io/en/blog/mcp-stdio-vs-streamable-http/). Server-Sent Events as a format is still in use, because a Streamable HTTP server may answer a request with an SSE stream instead of a single JSON response.

### Is stdio deprecated in MCP?

Stdio isn't deprecated: it remains one of [MCP's two standard transports](https://mcpprobe.com/guides/mcp-transports-stdio-vs-streamable-http), alongside Streamable HTTP. The client starts the server as a local process, then exchanges messages with it over standard input and output. A local server therefore needs no move to HTTP.

### Can a stdio MCP server be used remotely?

A stdio server can't take remote connections directly, because the client launches it as a local subprocess with no network listener. For remote use, add a bridge that translates HTTP to stdio, or run a server with its own Streamable HTTP transport.

### Does MCP still support JSON-RPC batching?

MCP no longer supports JSON-RPC batching: the [2025-06-18 revision](https://modelcontextprotocol.io/specification/2025-06-18/changelog) removed it, after the [2025-03-26 revision](https://modelcontextprotocol.io/specification/2025-03-26/changelog) had added it. On Streamable HTTP, each message is its own HTTP POST, so a client that packs several calls into one JSON array must split them.

## Start with one client, then share the server

Run `mossflux mcp` against your SMILES file, connect your client, and save the hits from three queries you know well.

When you're ready to share the library, start `mossflux serve` on the same file and swap the command in your client entry for the server's URL. The [search tools work over stdio or Streamable HTTP](https://mossflux.com/blog/mcp-server-chemistry-agents), so your queries stay the same.

Rerun the three queries and compare the hits. With [exact molecular search in mossflux](https://mossflux.com), every result matches a brute-force scan.

Keep the endpoint on localhost until you've put access controls in front of it.

[Run it on your library](https://mossflux.com/#get): install mossflux, load your SMILES file and send your first query.

## Sources

[MCP Transports: stdio vs SSE vs Streamable HTTP | AgentCat](https://agentcat.com/guides/comparing-stdio-sse-streamablehttp/) · [mossflux API (REST, MCP, gRPC)](https://mossflux.com/docs/api) · [MCP Transport: stdio vs Streamable HTTP - wati.io](https://www.wati.io/en/blog/mcp-stdio-vs-streamable-http/) · [MCP transports: stdio vs Streamable HTTP, and SSE](https://mcpprobe.com/guides/mcp-transports-stdio-vs-streamable-http) · [Transports - Model Context Protocol](https://modelcontextprotocol.io/specification/2025-06-18/basic/transports) · [mossflux deploy documentation](https://mossflux.com/docs/deploy) · [MCP specification changelog, 2026-07-28 revision](https://modelcontextprotocol.io/specification/2026-07-28/changelog) · [Transports - Model Context Protocol](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). Every other source is linked where the article cites it.

Facts checked on 29 December 2026 against 15 sources.
