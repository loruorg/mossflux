# Pricing

mossflux is free and open source. There is no paid plan, no account and no API key.

| | Your own computer or server | Public demo |
| --- | --- | --- |
| Price | Free | Free |
| For | Your own library, private data, bulk searches, commercial products | Trying a search, and connecting an AI agent to ChEMBL 37 |
| Data | Any SMILES file | ChEMBL 37, 2,896,304 molecules |
| License | MIT or Apache-2.0, at your option | The answers hold ChEMBL data: CC BY-SA 3.0 |
| Searches at a time | 4 by default. You set the limit | 4. More searches wait |
| Hits per request | 10,000 by default. You set the limit | 10,000 |
| Time per search | 10 s by default, 60 s at most. You set both | 10 s by default, 60 s at most |
| Start | [`docker run` or `cargo install`](../../docs/README.md) | [`curl https://api.mossflux.com`](../../docs/README.md#try-the-demo) |

The demo has no promise of uptime. Please do not use it for bulk searches: run your own server.

## What your own server costs

You pay for the computer. mossflux keeps the index in memory, about 2.5 KB for each molecule.

| Library | Molecules | Memory |
| --- | ---: | ---: |
| Small in-house set | 100,000 | about 0.25 GB |
| Large in-house set | 1 million | about 2.5 GB |
| ChEMBL 37 | 2.9 million | 7.2 GB, measured |
| Larger library | 10 million | about 25 GB |

[Deploy](../../docs/deploy.md#sizing) has the conditions of the measurement.

## Support

Ask questions and report bugs in [GitHub issues](https://github.com/loruorg/mossflux/issues). There is no paid support.
