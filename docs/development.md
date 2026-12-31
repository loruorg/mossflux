# Development

mossflux needs Rust 1.95 or later. All the commands below must pass before a change is done.

## Commands

```sh
cargo build --release --all
cargo test --release --all
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all
cargo +1.95 check --all --all-targets   # MSRV; use a separate CARGO_TARGET_DIR
cargo audit
```

CI (`.github/workflows/ci.yml`) runs all of these, with tests on Linux,
macOS and Windows. Tests run at reduced sizes by default. See [Correctness](correctness.md)
to arm the full gates.

## Datasets

`data/` is gitignored. Never commit it.

| File | Size | Content | Source |
| --- | ---: | --- | --- |
| `chembl_37_chemreps.txt.gz` | 279 MiB | ChEMBL 37 SMILES, TSV | `scripts/fetch_chembl.sh` |
| `chembl_37.fps.gz` | 168 MiB | 2048-bit RDKit Morgan r=2, FPS | EBI ChEMBL FTP, same directory |
| `chembl_37.h5` | 314 MiB | FPSim2 index | EBI ChEMBL FTP, same directory |

ChEMBL 37 has 2,897,819 compounds (2,897,820 lines with the header).
`chembl_37.fps.gz` was not made by `scripts/gen_fingerprints.py`. Do not
regenerate it. The 256-bit comparison builds its own `data/chembl_37_256.fps`
and `.h5` with `scripts/reproduce_arthor_compare.sh`.

```sh
./scripts/fetch_chembl.sh
python scripts/gen_fingerprints.py data/chembl_37_chemreps.txt.gz \
  data/chembl_37_256.fps --nbits 256
```

## Website

mossflux.com is built from `site/` (the home page), `docs/` (these pages)
and `blog/` into `dist/`. Add a new docs page to `NAV` in
`scripts/site/build.mjs`.

Each page is also published as Markdown at its address plus `.md`. The build
makes the copies (`scripts/site/markdown.mjs`), and fails when one is above
50 KB. `/llms.txt` lists the main pages. Leave an element out of the copy with
`data-md="skip"`.

What mossflux is, its price and how to start are in `site/facts.json`. The home
page, `llms.txt`, the README, Get started and the page for coding agents repeat
them. After a change, run `node scripts/site/facts.mjs`. The page for coding
agents is `crates/mossflux-cli/src/instructions.md`, because
`mossflux instructions` prints it.

A content page is `site/content/{section}/{slug}.md`, served at
`/{section}/{slug}`. `index.md` is the hub of its section and lists the other
pages. The front matter keys are at the top of `scripts/site/pages.mjs`.
`{{a.b}}` prints a value from `site/facts.json`.

The build stops on a broken internal link or anchor, a page that no other page
links to, and a repeated title or description (`scripts/site/check.mjs`). For
blog posts it only warns.

A blog post is `blog/{slug}.md`, served at `/blog/{slug}`. Front matter:
`title`, `description`, `publishDate` (YYYY-MM-DD), and optionally `updatedDate`,
`tags`, `faq` (a list of `question` and `answer`), `author`, `image`, `image_alt`
and `schema_json`. The body has no H1. Images go in `blog/{slug}/` and are
served at `/blog/{slug}/{file}`.

```sh
npm install --prefix scripts/site
node scripts/site/build.mjs     # writes dist/; --no-images is faster
npm test --prefix scripts/site  # the Worker: types and tests
npx wrangler dev                # http://localhost:8787
npx wrangler deploy             # runs the build, then deploys
```

A push to main that changes the site deploys it (`.github/workflows/deploy.yml`)
and sends the new and changed pages to IndexNow (`scripts/site/indexnow.mjs`).
Visit counts: `scripts/site/worker/` reports crawlers and AI agents, the page
script counts visits without cookies. Neither sends the query of a page address.

Share images need Google Chrome. Without
it, every page uses `site/og.jpg`.

## Release

1. Set the version in `Cargo.toml` (`[workspace.dependencies]`) and in each
   `crates/*/Cargo.toml`, and add it to `CHANGELOG.md`.
2. Push to main and wait until CI is green.
3. Push the tag `vX.Y.Z`. It publishes the Docker image and makes a draft
   release with the binaries and the notes from `CHANGELOG.md`
   (`.github/workflows/release.yml`). Wait for both: the docs and the crate name
   commands that the image must have.
4. `cargo publish --workspace`
5. `gh release edit vX.Y.Z --draft=false --latest`. The install scripts
   (`site/install.sh`, `site/install.ps1`) take the files of the latest release.

## Traps

1. The tree is rustfmt-clean. If `cargo fmt` gives a diff much larger than your
   change, stop and find why.
2. `MOSSFLUX_FUZZ_CHEMBL` needs an absolute path to a decompressed file (`.gz` is
   refused), because tests run in the crate directory.
3. Fuzz cost grows about quadratically. N=200 takes seconds. The default 3000 did
   not finish in 10 minutes.
4. `target-cpu=native` binaries are not portable. For a znver3 build, set
   `RUSTFLAGS` and a separate `CARGO_TARGET_DIR`, or you overwrite the native
   binary.
5. In the release profile, `overflow-checks`, fat LTO and `codegen-units = 1` are
   deliberate. Do not change them for a benchmark.
6. There is no planner: `bench --abandon auto` means off. Early abandon is opt-in
   with `--abandon on`.
7. `bench --queries` is seeded random sampling (seed `0xB1054ED`). A different
   seed moves every number.
8. Similarity has two paths. If you touch the linear or bitmap path, run
   `bench --inverted`.
9. SMARTS atom maps and chirality are parsed and ignored. Unsupported constructs
   (for example aromatic `Se`, `Te`, `As`) are `SmartsError::Unsupported` with a
   position.
10. Time on an idle machine. Load inflates timings about 1.5x. Check `uptime`
    first.
11. Time verify with `screen_query` + `verify_screened`. `verify_candidates`
    re-runs the census and measures a cost `search` does not pay.
12. Prove perception changes neutral with the full-corpus hash check in
    [Correctness](correctness.md). Unit tests cannot see all molecules.
13. `--query-index` is a file record number, not an arena row.
14. Test new census-exact classes with `verify_candidates` over every row. The
    screen can hide false positives on small corpora.
