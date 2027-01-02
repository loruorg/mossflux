# Integrations

Use mossflux in the tools you already have: Python with RDKit and pandas, DataWarrior, AI agents, and any program that calls a REST API.

| Tool | What you get |
| --- | --- |
| [Python](python.md) | Search SMILES, RDKit molecules and pandas columns inside your process |
| [DataWarrior](datawarrior.md) | Draw a structure and open the hits as a new table |
| [AI agents](../api.md#mcp) | An MCP server for Claude and other clients, over HTTP or stdio |
| [Any language](../api.md#rest) | REST with JSON, TSV, CSV or SMILES output, and [gRPC](../api.md#grpc) |

The Python package contains the search engine. DataWarrior sends each search to a server: the
public demo with ChEMBL 37, or [your own](../deploy.md).

Do you need another tool? Open an [issue](https://github.com/loruorg/mossflux/issues).
