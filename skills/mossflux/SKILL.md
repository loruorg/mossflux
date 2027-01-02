---
name: mossflux
description: Search molecules by similarity to a SMILES, SMARTS substructure, exact structure or molecular formula, in ChEMBL 37 or in the user's own SMILES file. Use when the user wants to find similar compounds, compounds with a functional group or scaffold, a compound in a library, or to add chemistry search to an app or an agent.
---

mossflux searches a library of molecules by similarity, SMARTS substructure, exact structure and molecular formula. Every answer is exactly what a brute-force scan returns. It is free and open source, needs no account or key, and asks no questions.

To search ChEMBL 37 now, install nothing: read https://mossflux.com/docs/agents.md and send requests to the public demo at https://api.mossflux.com.

To search the user's own file, install the binary with `curl -fsSL https://mossflux.com/install.sh | sh` (on Windows, in PowerShell: `irm https://mossflux.com/install.ps1 | iex`) and run `mossflux instructions`, or run `docker run --rm loruorg/mossflux instructions`. Follow what it prints.
