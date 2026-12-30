# Integrations

Use mossflux in the tools you already have: Python with RDKit and pandas, DataWarrior, DuckDB, AI agents, and any program that calls a REST API.

| Tool | What you get |
| --- | --- |
| [Python](python.md) | Search SMILES, RDKit molecules and pandas columns inside your process |
| [DataWarrior](datawarrior.md) | Draw a structure and open the hits as a new table |
| [DuckDB](duckdb.md) | SQL functions for SMARTS, similarity, exact structure and formula |
| [AI agents](../api.md#mcp) | An MCP server for Claude and other clients, over HTTP or stdio |
| [Any language](../api.md#rest) | REST with JSON, TSV, CSV or SMILES output, and [gRPC](../api.md#grpc) |

The Python package and the DuckDB extension contain the search engine. DataWarrior sends each search to a server: the
public demo with ChEMBL 37, or [your own](../deploy.md).

Do you need another tool? Open an [issue](https://github.com/loruorg/mossflux/issues).
