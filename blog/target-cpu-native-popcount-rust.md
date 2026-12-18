---
description: "Does Rust popcount need target-cpu=native? Yes: the default x86-64 build skips popcnt. Learn to set the flag, check it, and pick native or runtime detection."
faq:
  - answer: "Put it in a project-level .cargo config file. An entry in ~/.cargo/config covers one account on one computer, so another account or machine won't use it. A project-level .cargo config worked in one bug report where build.rs flags and a profile.dev entry did not."
    question: Where should I put target-cpu=native so teammates get it too?
  - answer: RUSTFLAGS changes every crate in your build, since it affects all compiled crates. The flag applies to every crate in the build, so any setting placed in RUSTFLAGS, such as a target-feature entry, reaches each crate that gets compiled in that build.
    question: Does RUSTFLAGS change every crate in my build?
  - answer: A comma-separated list in the flag enables several features at once. For example, -C target-feature=+sse3,+avx turns on both sse3 and avx in a single setting. Because RUSTFLAGS affects all compiled crates, every crate in the build receives the whole list of features.
    question: How do I enable more than one CPU feature with RUSTFLAGS?
image: /blog/target-cpu-native-popcount-rust/featured-15e1ef26e36c.webp
image_alt: Illustration for How to enable target-cpu=native popcount in rust
publishDate: "2026-12-18"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/target-cpu-native-popcount-rust#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q5300\",\"@type\":\"Thing\",\"description\":\"central computer component that executes instructions\",\"name\":\"Central processing unit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Central_processing_unit\",\"https://www.wikidata.org/wiki/Q5300\",\"https://www.google.com/search?kgmid=/m/01lr2\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q60885542\",\"@type\":\"Thing\",\"description\":\"compiler of the Rust programming language\",\"name\":\"rustc\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q60885542\"]}],\"datePublished\":\"2026-12-18\",\"description\":\"Does Rust popcount need target-cpu=native? Yes: the default x86-64 build skips popcnt. Learn to set the flag, check it, and pick native or runtime detection.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Put it in a project-level .cargo config file. An entry in ~/.cargo/config covers one account on one computer, so another account or machine won't use it. A project-level .cargo config worked in one bug report where build.rs flags and a profile.dev entry did not.\"},\"name\":\"Where should I put target-cpu=native so teammates get it too?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"RUSTFLAGS changes every crate in your build, since it affects all compiled crates. The flag applies to every crate in the build, so any setting placed in RUSTFLAGS, such as a target-feature entry, reaches each crate that gets compiled in that build.\"},\"name\":\"Does RUSTFLAGS change every crate in my build?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A comma-separated list in the flag enables several features at once. For example, -C target-feature=+sse3,+avx turns on both sse3 and avx in a single setting. Because RUSTFLAGS affects all compiled crates, every crate in the build receives the whole list of features.\"},\"name\":\"How do I enable more than one CPU feature with RUSTFLAGS?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q388\",\"@type\":\"Thing\",\"description\":\"family of Unix-like operating systems\",\"name\":\"Linux\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Linux\",\"https://www.wikidata.org/wiki/Q388\",\"https://www.google.com/search?kgmid=/m/0fpzzp\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q339387\",\"@type\":\"Thing\",\"description\":\"class of parallel computers in Flynn's taxonomy, with multiple processing elements that perform the same operation on multiple data points simultaneously\",\"name\":\"Single instruction, multiple data\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Single_instruction,_multiple_data\",\"https://www.wikidata.org/wiki/Q339387\",\"https://www.google.com/search?kgmid=/m/0fdb_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q5645805\",\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q272629\",\"@type\":\"Thing\",\"description\":\"64-bit version of x86 architecture\",\"name\":\"X86-64\",\"sameAs\":[\"https://en.wikipedia.org/wiki/X86-64\",\"https://www.wikidata.org/wiki/Q272629\",\"https://www.google.com/search?kgmid=/m/01kdmy\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q47506\",\"@type\":\"Thing\",\"description\":\"computer program that transforms source code into object code\",\"name\":\"Compiler\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Compiler\",\"https://www.wikidata.org/wiki/Q47506\",\"https://www.google.com/search?kgmid=/m/01r0b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q165436\",\"@type\":\"Thing\",\"description\":\"any low-level programming language in which there is a very strong correspondence between the instructions in the language and the architecture's machine code instructions\",\"name\":\"Assembly language\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Assembly_language\",\"https://www.wikidata.org/wiki/Q165436\",\"https://www.google.com/search?kgmid=/m/0p8g\"]}],\"name\":\"How to enable target-cpu=native popcount in rust\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/qrSbdBDj-FHGhxFrB9Hi51u9eLCP0Rsp.webp\"},\"url\":\"https://mossflux.com/blog/target-cpu-native-popcount-rust\"},{\"@id\":\"https://mossflux.com/blog/target-cpu-native-popcount-rust#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q5300\"},{\"@id\":\"https://www.wikidata.org/wiki/Q60885542\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"What is the target when I use --native with Rust on a i7-1165G7 processor?\",\"url\":\"https://stackoverflow.com/questions/74694890/what-is-the-target-when-i-use-native-with-rust-on-a-i7-1165g7-processor\"},{\"@type\":\"CreativeWork\",\"name\":\"How to best ensure target-cpu=native?\",\"url\":\"https://users.rust-lang.org/t/how-to-best-ensure-target-cpu-native/53167\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com\"},{\"@type\":\"CreativeWork\",\"name\":\"target-cpu = \\\"native\\\" doesn't work correctly · Issue #147176 · rust-lang/rust\",\"url\":\"https://github.com/rust-lang/rust/issues/147176\"},{\"@type\":\"CreativeWork\",\"name\":\"Configuration - The Cargo Book\",\"url\":\"https://doc.rust-lang.org/cargo/reference/config.html\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux CLI\",\"url\":\"https://mossflux.com/blog/rust-chemistry-search-server\"},{\"@type\":\"CreativeWork\",\"name\":\"Using RUSTFLAGS - Rust SIMD Performance Guide\",\"url\":\"https://rust-lang.github.io/packed_simd/perf-guide/target-feature/rustflags.html\"}],\"dateModified\":\"2026-12-18\",\"datePublished\":\"2026-12-18\",\"description\":\"Does Rust popcount need target-cpu=native? Yes: the default x86-64 build skips popcnt. Learn to set the flag, check it, and pick native or runtime detection.\",\"headline\":\"How to enable target-cpu=native popcount in rust\",\"image\":\"https://api.birchseek.com/m/qrSbdBDj-FHGhxFrB9Hi51u9eLCP0Rsp.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/target-cpu-native-popcount-rust#webpage\"},\"keywords\":[\"target-cpu native popcount rust\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/target-cpu-native-popcount-rust#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q388\"},{\"@id\":\"https://www.wikidata.org/wiki/Q339387\"},{\"@id\":\"https://www.wikidata.org/wiki/Q5645805\"},{\"@id\":\"https://www.wikidata.org/wiki/Q272629\"},{\"@id\":\"https://www.wikidata.org/wiki/Q47506\"},{\"@id\":\"https://www.wikidata.org/wiki/Q165436\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":1037},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"data structure for database query optimization at the expense of write and storage to maintain the index structure\",\"name\":\"Database index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Database_index\",\"https://www.wikidata.org/wiki/Q580427\",\"https://www.google.com/search?kgmid=/m/05q990\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\",\"https://www.google.com/search?kgmid=/m/047gplc\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - rust
  - popcount
  - target-cpu
  - compiler flags
  - tanimoto similarity
title: How to enable target-cpu=native popcount in rust
---

**For target-cpu native popcount in Rust, [build with `RUSTFLAGS='-C target-cpu=native'`](https://users.rust-lang.org/t/how-to-best-ensure-target-cpu-native/53167) (or `rustflags` in a Cargo config file) so `u64::count_ones()` compiles to the hardware `popcnt` instruction. [The default x86-64 target](https://stackoverflow.com/questions/74694890/what-is-the-target-when-i-use-native-with-rust-on-a-i7-1165g7-processor) emits code without it. The binary is tuned to the build CPU, so run it only on similar CPUs.**

Tanimoto search over binary fingerprints spends its inner loop on popcounts, two per `u64` word. If that loop runs as generic code, a target-cpu native popcount Rust build changes it with one compiler flag.

You will be able to enable hardware popcount, confirm what `native` resolved to on your machine, and choose between a native build and runtime detection for the hosts that will run your service.

> **Key Takeaways**
> - In [mossflux's exact search](https://mossflux.com), hardware popcount changes speed, not answers: native and generic builds must return the same rows as a brute-force scan.
> - `target-cpu` isn't a Cargo profile key: a `profile.dev` entry failed in [one bug report](https://github.com/rust-lang/rust/issues/147176), a project `.cargo` config worked.
> - Build native when you know the CPU that will run the binary. Ship a baseline build with runtime detection for a mixed fleet.

## Do target-cpu native popcount Rust builds differ from default ones?

Rust's `u64::count_ones()` does not use `popcnt` on the default `x86_64-unknown-linux-gnu` target. [A Stack Overflow question on Rust 1.65](https://stackoverflow.com/questions/74694890/what-is-the-target-when-i-use-native-with-rust-on-a-i7-1165g7-processor) reports that for this function it gets "assembly that doesn't use the popcnt instruction".

```rust
pub fn f(x: u64) -> u32 {
    x.count_ones()
}
```

Raise the target with `-C target-cpu=native` or `-C target-feature=+popcnt` and the compiler can emit the instruction.

The loop below computes a Tanimoto score over `u64` words, with two popcounts per word. It returns the [Jaccard-Tanimoto coefficient](https://mossflux.com/blog/jaccard-tanimoto-coefficient), the ratio of shared bits to bits set in either fingerprint.

```rust
pub fn tanimoto(a: &[u64], b: &[u64]) -> f64 {
    let (mut and, mut or) = (0u32, 0u32);
    for (x, y) in a.iter().zip(b) {
        and += (x & y).count_ones();
        or += (x | y).count_ones();
    }
    and as f64 / or as f64
}
```

In the disassembly of a release build, look for the `popcnt` mnemonic. The effect on a full fingerprint scan is covered in [popcount and Tanimoto speedup](https://mossflux.com/blog/popcount-tanimoto-speedup).

## How do you set up target-cpu native popcount Rust builds and confirm popcnt?

Set `-C target-cpu=native` through `RUSTFLAGS` or a Cargo config file, then check that `target_feature="popcnt"` appears in what `native` resolved to.

1. Build with the flag: run `RUSTFLAGS='-C target-cpu=native' cargo build --release`. For a narrower change, [the Rust SIMD performance guide](https://rust-lang.github.io/packed_simd/perf-guide/target-feature/rustflags.html) gives `-C target-feature=+popcnt`, which enables one feature instead of the whole host CPU.
2. Make it persistent. Put this in `.cargo/config.toml`, and a plain `cargo build --release` picks it up:

   ```toml
   [build]
   rustflags = ["-C", "target-cpu=native"]
   ```

 [The Cargo Book](https://doc.rust-lang.org/cargo/reference/config.html) notes that extensionless `.cargo/config` is the older name that Cargo still reads.
3. Confirm it took effect. Run `rustc --print target-cpus` to list valid names, then run `rustc -C target-cpu=native --print cfg | grep popcnt`, which prints `target_feature="popcnt"` on success. The form is `-C target-cpu=native`; rustc and Cargo have no `--native` option.

If the flag seems ignored, check these causes:

- Plain `rustc` doesn't read `RUSTFLAGS`, but Cargo does. A bare `rustc --print cfg` and a Cargo build can therefore disagree, so pass the flag to `rustc` directly when you check.
- Build scripts can't set it. In [rust-lang issue #147176](https://github.com/rust-lang/rust/issues/147176), a `build.rs` line `println!("cargo:rustc-env=RUSTFLAGS=-C target-cpu=native")` was reported not to work.
- `target-cpu` isn't a profile key. The same report found `profile.dev` with `target-cpu = "native"` had no effect, while a project-level `.cargo` config file did. Use `build.rustflags` instead.
- Only one flag source wins. Cargo's reference says the sources are checked in order and the first one is used, so `RUSTFLAGS` overrides `build.rustflags`.

mossflux builds from source with this flag. Build it on the host that will run it.

## Build for the host or detect at runtime: which should a service ship?

A service should build native when it knows the CPU that will run it, and ship a baseline build with runtime detection when it doesn't.

| | Native build | Baseline plus detection |
| --- | --- | --- |
| How enabled | `RUSTFLAGS="-C target-cpu=native"` | Default build, `#[target_feature]` |
| What runs where | Code tuned to the build CPU | Path picked on the running CPU |
| Older CPU | May fail to run | Scalar fallback |
| Code to write | None | Check plus two paths |

A native build skips the detection code, at the cost of portability.

A baseline build picks its path at run time instead.

```rust
#[target_feature(enable = "popcnt")]
unsafe fn ones_popcnt(w: &[u64]) -> u32 {
    w.iter().map(|x| x.count_ones()).sum()
}

fn ones(w: &[u64]) -> u32 {
    if is_x86_feature_detected!("popcnt") {
        unsafe { ones_popcnt(w) }
    } else {
        w.iter().map(|x| x.count_ones()).sum()
    }
}
```

The `#[target_feature]` function holds the `popcnt` path, and the plain closure is the scalar fallback for CPUs without it.

mossflux fits the first case. It installs from source with `cargo install --git` and has no prebuilt CLI binaries, so you build on the host that will run it, as the [Rust chemistry search server guide](https://mossflux.com/blog/rust-chemistry-search-server) shows.

## Frequently asked questions

### Where should I put target-cpu=native so teammates get it too?

Put it in a project-level `.cargo` config file committed with the code. As [a Rust forum thread](https://users.rust-lang.org/t/how-to-best-ensure-target-cpu-native/53167) points out, an entry in `~/.cargo/config` covers one account on one computer, so another account or machine won't use it.

### Does RUSTFLAGS change every crate in my build?

Yes. [RUSTFLAGS affects all compiled crates](https://rust-lang.github.io/packed_simd/perf-guide/target-feature/rustflags.html), so the flag applies to every crate in the build and dependencies rebuild too. A comma-separated list enables several features at once, for example `-C target-feature=+sse3,+avx`.

## Build mossflux with native popcount on your search host

For a target-cpu native popcount Rust build of mossflux, build on the machine that will serve the index, with the documented install line:

```sh
RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli
```

Next, run `rustc -C target-cpu=native --print cfg` on the same machine and confirm `popcnt` is listed.

Then diff your search results against a brute-force scan, the test behind [exact versus approximate similarity search](https://mossflux.com/blog/exact-approximate-chemical-similarity-search).

[Run it on your library](https://mossflux.com/#get).

## Sources

[How to best ensure target-cpu=native?](https://users.rust-lang.org/t/how-to-best-ensure-target-cpu-native/53167) · [What is the target when I use --native with Rust on a…](https://stackoverflow.com/questions/74694890/what-is-the-target-when-i-use-native-with-rust-on-a-i7-1165g7-processor) · [mossflux · exact similarity search at billions of molecules…](https://mossflux.com) · [target-cpu = "native" doesn't work correctly · Issue…](https://github.com/rust-lang/rust/issues/147176) · [Configuration - The Cargo Book](https://doc.rust-lang.org/cargo/reference/config.html) · [mossflux CLI](https://mossflux.com/blog/rust-chemistry-search-server) · [Using RUSTFLAGS - Rust SIMD Performance Guide](https://rust-lang.github.io/packed_simd/perf-guide/target-feature/rustflags.html)
