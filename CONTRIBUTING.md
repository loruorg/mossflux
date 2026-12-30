# Contributing

Report a bug or ask for a feature in an [issue](https://github.com/loruorg/mossflux/issues).
Report a vulnerability as [SECURITY.md](SECURITY.md) says, never in an issue.

Before you change a search path, read [Correctness](docs/correctness.md): every
answer must stay equal to a brute-force scan. [Design](docs/design.md) lists the
ideas that were tried and rejected.

## Pull requests

1. Change one thing in each pull request.
2. Add a test that fails without your change.
3. Run the commands in [Development](docs/development.md#commands). All must pass.
4. A performance claim states machine, instruction set, dataset, width, threads
   and trials.

## License

mossflux is under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your
option. Before we can merge your pull request, you must agree to the
[Contributor License Agreement](CONTRIBUTOR_LICENSE_AGREEMENT.md): tick its box
in the pull request description. The agreement also lets us offer mossflux under
other licenses. You keep all rights to use your contribution in other places.
