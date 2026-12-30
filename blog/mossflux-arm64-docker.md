---
description: Is there a mossflux arm64 Docker image? Yes. loruorg/mossflux is published for arm64 and x86-64. Learn how to check the platform, verify the server and size RAM.
faq:
  - answer: Yes. The loruorg/mossflux image on Docker Hub is published for linux/arm64 and linux/amd64, and docker pull takes the one for your machine. You do not need a --platform flag or a local build.
    question: Is there a mossflux arm64 Docker image?
  - answer: You can, but there is no reason to. The arm64 image runs natively. An emulated x86-64 container is slower, and a time that you measure in it describes the emulator.
    question: Can I run the x86-64 mossflux image on arm64 with QEMU?
  - answer: The published arm64 image is built for neoverse-n1. If you build your own image with TARGET_CPU=native, it runs only on CPUs like the one that built it, so build it on the machine that will run it.
    question: Can I build mossflux on one arm64 machine and run it on another?
  - answer: The server builds its index in memory at start and answers 503 on /ready until every database is loaded. Poll /ready until it returns 200, then send queries. The index is rebuilt on every start, so the wait repeats after each restart.
    question: Why does /ready return 503 right after the container starts?
  - answer: "Plan for about 2.5 KB of RAM per molecule, so multiply your library's molecule count by 2.5 KB. As a reference point, ChEMBL 37 has 2,896,304 molecules and a 5.1 GB index."
    question: How much RAM does mossflux need for my library?
image: /blog/mossflux-arm64-docker/featured-1f0e34ef85f9.webp
image_alt: "Illustration for running mossflux in Docker on arm64"
publishDate: "2026-11-25"
updatedDate: "2026-12-30"
tags:
  - mossflux
  - arm64
  - docker
  - docker compose
  - kubernetes
title: "Mossflux on arm64: Docker image, checks and RAM"
---

The `loruorg/mossflux` image on Docker Hub is published for arm64 and x86-64. On an Apple silicon laptop or an arm64 server, `docker run` pulls the arm64 image and runs it natively:

```sh
docker run -d --name mossflux -p 8080:8080 -p 50051:50051 \
  -v "$PWD/data:/data:ro" loruorg/mossflux \
  serve --db chembl=/data/chembl_37_chemreps.txt.gz
```

Port 8080 is REST and MCP, and 50051 is gRPC. The [deploy page](https://mossflux.com/docs/deploy) has every setting and the download command for ChEMBL 37.

## How do you check which platform you run?

Ask the registry what the tag publishes:

```sh
docker buildx imagetools inspect loruorg/mossflux
```

The list has `linux/amd64` and `linux/arm64`. To see which one you pulled:

```sh
docker image inspect --format '{{.Os}}/{{.Architecture}}' loruorg/mossflux
```

It prints `linux/arm64` on an arm64 host. If it prints `linux/amd64` there, an old image is in the local cache, or `DOCKER_DEFAULT_PLATFORM` is set. Pull again with `docker pull --platform linux/arm64 loruorg/mossflux`.

## When should you build the image yourself?

The published arm64 image is built for `neoverse-n1`, so that it runs on current arm64 servers and on Apple silicon. Build your own only when you want the compiler to use every feature of one CPU:

```sh
git clone https://github.com/loruorg/mossflux && cd mossflux
docker build --build-arg TARGET_CPU=native -t mossflux:local .
```

That image runs only on CPUs like the one that built it. The [rustc book](https://doc.rust-lang.org/rustc/codegen-options/index.html#target-cpu) says why: `native` means "the processor of the host machine". The same is true for the command line that you install with `RUSTFLAGS="-C target-cpu=native" cargo install mossflux-cli`.

## How do you verify the container?

Wait until the index is built. `/ready` answers 503 before that, and 200 after:

```sh
curl -s --retry 120 --retry-delay 1 --retry-all-errors --fail localhost:8080/ready
```

Then send one similarity search and one substructure search:

```sh
curl -s localhost:8080/v1/similarity -H 'content-type: application/json' \
  -d '{"smiles":"CC(=O)Oc1ccccc1C(=O)O","threshold":0.7,"limit":10}'
curl -sG localhost:8080/v1/substructure --data-urlencode 'smarts=S(=O)(=O)N' -d limit=10
```

The answers do not depend on the CPU. Every one is exactly what a brute-force scan returns, on arm64 as on x86-64, and the [correctness page](https://mossflux.com/docs/correctness) lists the tests behind that rule. To compare, run the same two queries on the [public demo](https://mossflux.com/#demo), which holds ChEMBL 37.

## How much RAM does it need?

Plan about 2.5 KB for each molecule. A library of 1,000,000 molecules needs about 2.5 GB. ChEMBL 37, with 2,896,304 molecules, has a 5.1 GB index, and the server process takes 7.2 GB after the build.

The index is not saved to disk, so each start builds it again. For ChEMBL 37 that took 33 to 41 s on an Apple M4 Max.

## How do you deploy it with Compose or Kubernetes?

The [`deploy/` directory](https://github.com/loruorg/mossflux/tree/main/deploy) has a Compose file and Kubernetes manifests. They use the published image, so they work on arm64 nodes and in clusters with both architectures.

Use `/ready` as the readiness probe, so that no search arrives before the index is built. Publish both ports if you have gRPC clients. By default, the server runs 4 searches at once and returns at most 10,000 hits for a request.
