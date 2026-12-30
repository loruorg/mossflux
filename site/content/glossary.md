---
title: "Cheminformatics glossary: 38 search terms"
h1: Cheminformatics glossary
label: Glossary
description: Short definitions of the words in molecular search, from Tanimoto and ECFP4 to SMARTS, folding and VF2, each with a link to a longer explanation.
terms: true
related: [/smarts-patterns, /tools/, /docs/]
---

The words that come up when you search a compound library, in plain English. Each entry links to a page with more detail where there is one.

## Aromatic atom

An atom in a ring whose electrons are shared around the ring, as in benzene. SMILES and SMARTS write it in lowercase: `c` is an aromatic carbon and `C` is not. Programs use different rules for what counts as aromatic, so one ring can match a pattern in one program and miss it in another.

## BitBound

A rule that skips molecules in a similarity search without scoring them. If one fingerprint has far more bits set than the other, their Tanimoto score cannot reach the cutoff, whatever the bits are. The rule never skips a real hit. See [how to speed up Tanimoto search](/blog/speed-up-tanimoto-search).

## Bit collision

Two different pieces of structure that set the same bit of a fingerprint. Narrow fingerprints have more collisions, and each one can push a score up. See [256 against 2048 bits](/blog/morgan-fingerprint-bits).

## Canonical SMILES

One fixed spelling of a molecule, chosen by a program's rules, so that equal molecules get equal text. The spelling differs between programs and versions, so compare canonical SMILES only when one program made them all.

## ChEMBL

A public database of bioactive molecules, kept by EMBL-EBI. Release 37 has 2,897,819 compounds, each with a ChEMBL ID such as CHEMBL25, which is aspirin. You can download it and [search it on your own computer](/blog/local-chembl-search-setup).

## Chemical space

All the molecules that could be considered for a job. A make-on-demand chemical space is a list of molecules that a supplier has not made yet but expects to be able to make.

## Cheminformatics

The use of computers to store, search and compare chemical structures and data. Also spelled chemoinformatics.

## Cosine similarity

A score between two fingerprints: the bits they share, divided by the square root of the product of their bit counts. It runs from 0 to 1. The [Tanimoto calculator](/tools/tanimoto-calculator) shows it for any two molecules.

## Dice coefficient

A score between two fingerprints: twice the shared bits, divided by the sum of both bit counts. It ranks hits for one query in the same order as Tanimoto, but its numbers are higher. See [how to convert a cutoff](/blog/tanimoto-vs-dice-coefficient).

## ECFP4

An extended-connectivity fingerprint of diameter 4. It records the surroundings of each atom up to 2 bonds away. It is close to a Morgan fingerprint of radius 2, but [not always the same bits](/blog/ecfp4-vs-morgan-fingerprint).

## Exact search

A search that returns every molecule that meets the condition and no other. Approximate methods are allowed to miss some. See [exact or approximate](/blog/exact-approximate-chemical-similarity-search).

## Exact structure search

A search for one molecule itself, however its SMILES is written. Molecules that only contain it do not match. The [command line docs](/docs/cli#exact-structure-exact) have an example.

## Fingerprint

A row of bits that describes a molecule. Each bit stands for one or more small pieces of structure, and it is set when the molecule has one of them. Comparing two rows of bits takes nanoseconds, so a search can score millions of molecules in each query.

## Folding

Making a fingerprint narrower by combining its parts with OR, for example from 2048 to 256 bits. The search reads less memory, and bit collisions go up. A cutoff chosen at one width does not fit the other.

## FPS file

A text file of fingerprints defined by the chemfp project. Each line has the bits in hex, a tab and an ID. mossflux [reads FPS files](/docs/cli#input-files) with fingerprints from any program.

## InChIKey

A 27-character code made from the InChI of a molecule, an identifier defined by IUPAC. Equal molecules get equal keys, so it is a common way to find duplicates.

## Jaccard index

The size of what two sets share, divided by the size of both together. For binary fingerprints it is [the same number as Tanimoto](/blog/jaccard-tanimoto-coefficient).

## Kekulé form

A drawing of an aromatic ring with fixed single and double bonds, as in `C1=CC=CC=C1` for benzene. mossflux reads it as the same molecule as `c1ccccc1`.

## kNN search

A search for the k most similar molecules, with no cutoff. Use it when you need a fixed number of neighbors. See [exact kNN ranking](/blog/exact-knn-similarity-ranking).

## Lead optimization

The stage of drug discovery in which chemists change a promising molecule to improve it. Similarity and substructure searches find its analogs that somebody has made or tested before.

## MCP

The Model Context Protocol, a standard way to give an AI agent tools. mossflux has [an MCP server](/docs/api#mcp), so an agent can search a compound library.

## Molecular formula

The number of atoms of each element, such as C9H8O4. Many molecules share one formula. The [formula search](/tools/molecular-formula-search) lists those in ChEMBL.

## Morgan fingerprint

A circular fingerprint. It starts from each atom and grows outward by a fixed number of bonds, the radius. RDKit's Morgan fingerprint with radius 2 is the usual stand-in for ECFP4. See [what radius 2 means](/blog/morgan-fingerprint-radius).

## Popcount

The number of bits that are set to 1. Processors count the bits of a word in one instruction, and most of the time in a similarity search goes into that count. See [popcount and Tanimoto speed](/blog/popcount-tanimoto-speedup).

## Prefilter

A cheap test that removes molecules that cannot match, before the slow test runs. A safe prefilter may let a wrong molecule through but never drops a right one.

## Recursive SMARTS

A pattern inside a pattern, written `$(...)`. It describes the surroundings of an atom without adding those atoms to the match. See [worked examples](/blog/smarts-recursion-examples).

## Ring lock

A search option that stops a ring in the query from matching a part of a larger ring system. With it, benzene no longer matches naphthalene. In mossflux it is `--lock-rings`.

## Salt stripping

Removing the counterion from a SMILES before you make fingerprints, so that a drug and its sodium salt look alike. See [how to do it](/blog/salt-stripping-fingerprinting).

## Scaffold hopping

Looking for molecules that act like a known one but have a different core. Similarity search at a low cutoff can suggest candidates. A substructure search for the old core cannot, because it returns only molecules that have it.

## Similarity search

A search that ranks a library by how alike each molecule is to a query. It returns every molecule above a cutoff, or the k nearest.

## SMARTS

A language for patterns in molecules. `[OX2H]c` means an OH on an aromatic carbon, which finds phenols. The [SMARTS patterns page](/smarts-patterns) has 74 patterns to copy.

## SMILES

A molecule written as one line of text. `CCO` is ethanol. [The SMILES to structure tool](/tools/smiles-to-structure) draws it, and [this article](/blog/smiles-vs-smarts-difference) compares it with SMARTS.

## Substructure search

A search for every molecule that contains a given piece, written as SMARTS or SMILES.

## Subgraph isomorphism

The computer science name for the question behind a substructure search: does this small graph occur inside that large one? In general it is NP-complete, so [some queries need a time limit](/blog/substructure-search-hard-deadline).

## Tanimoto coefficient

The usual similarity score between two fingerprints: the shared bits, divided by the bits set in either one. 1 means equal bits, 0 means no bit in common. The [calculator](/tools/tanimoto-calculator) shows the steps for two molecules.

## Tautomers

Forms of one compound that differ in the place of a hydrogen and a double bond, such as a keto and an enol form. Their SMILES differ, so a search treats them as two molecules unless you standardize them first.

## Tversky index

A similarity score with two weights, one for the bits that only the query has and one for those that only the other molecule has. With a small second weight, it favors molecules that contain the query.

## Virtual screening

Choosing which compounds to test in the lab with a computer. Ligand-based screening starts from known active molecules and often uses similarity search. Structure-based screening docks molecules into a protein.
