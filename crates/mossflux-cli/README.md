# mossflux-cli

The `mossflux` command: exact molecular similarity, substructure, exact
structure and formula search over SMILES and chemfp FPS files, plus the
`serve` and `mcp` servers.

```sh
cargo install mossflux-cli   # or, without Rust: curl -fsSL https://mossflux.com/install.sh | sh
mossflux substruct --smiles my.smi --smarts 'C(=O)[OH]' --format tsv
mossflux instructions   # the guide for coding agents
```

Documentation: [mossflux.com/docs/cli](https://mossflux.com/docs/cli).
Licence: MIT or Apache-2.0.
