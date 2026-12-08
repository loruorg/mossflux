---
description: "Which Tanimoto cutoff for similar compounds is right? None is universal: set it per fingerprint from random-pair scores in your library. Learn the 5 steps."
faq:
  - answer: A Tanimoto score of 0.85 does not mean two compounds share activity, because the 0.85 value is a library-design heuristic from Daylight-era fingerprints. Martin et al. (2002) measured follow-up activity, and Jasial et al. (2016) report per-fingerprint values. Treat any cutoff as a filter.
    question: Does a Tanimoto score of 0.85 mean two compounds share activity?
  - answer: A score of 1.0 does not mean the two inputs are the same compound, since score == 1.0 only means the fingerprint bits are equal. Canonicalise salts, tautomers and stereo before ingestion, as the correctness page describes for exact search in mossflux.
    question: "Does a score of 1.0 mean it's the same compound?"
  - answer: "A cutoff tuned in RDKit should not be reused in mossflux, because the server's 2,048-bit ECFP4-style bits are its own and are not RDKit-compatible bit for bit. Re-derive the cutoff against random pairs for that fingerprint before applying it to mossflux results."
    question: Can I reuse a cutoff tuned in RDKit in mossflux?
image: /blog/tanimoto-cutoff-similar-compounds/featured-245b3c461990.webp
image_alt: Illustration for Pick a Tanimoto cutoff for similar compounds
publishDate: "2026-12-08"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/tanimoto-cutoff-similar-compounds#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q57055\",\"@type\":\"Thing\",\"description\":\"chemical compound with antipyretic and pain relieving properties\",\"name\":\"Paracetamol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Paracetamol\",\"https://www.wikidata.org/wiki/Q57055\",\"https://www.google.com/search?kgmid=/m/0lbt3\"]}],\"datePublished\":\"2026-12-08\",\"description\":\"Which Tanimoto cutoff for similar compounds is right? None is universal: set it per fingerprint from random-pair scores in your library. Learn the 5 steps.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A Tanimoto score of 0.85 does not mean two compounds share activity, because the 0.85 value is a library-design heuristic from Daylight-era fingerprints. Martin et al. (2002) measured follow-up activity, and Jasial et al. (2016) report per-fingerprint values. Treat any cutoff as a filter.\"},\"name\":\"Does a Tanimoto score of 0.85 mean two compounds share activity?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A score of 1.0 does not mean the two inputs are the same compound, since score == 1.0 only means the fingerprint bits are equal. Canonicalise salts, tautomers and stereo before ingestion, as the correctness page describes for exact search in mossflux.\"},\"name\":\"Does a score of 1.0 mean it's the same compound?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A cutoff tuned in RDKit should not be reused in mossflux, because the server's 2,048-bit ECFP4-style bits are its own and are not RDKit-compatible bit for bit. Re-derive the cutoff against random pairs for that fingerprint before applying it to mossflux results.\"},\"name\":\"Can I reuse a cutoff tuned in RDKit in mossflux?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q419175\",\"@type\":\"Thing\",\"description\":\"pharmaceutical drug\",\"name\":\"Phenacetin\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Phenacetin\",\"https://www.wikidata.org/wiki/Q419175\",\"https://www.google.com/search?kgmid=/g/121lsy2l\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q278487\",\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27701587\",\"@type\":\"Thing\",\"description\":\"open access publishing platform owned by Taylor \\u0026 Francis\",\"name\":\"F1000Research\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q27701587\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\",\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]}],\"name\":\"Pick a Tanimoto cutoff for similar compounds\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/5td-35zLsrAdqYDxFFsW17rXa1oU4T26.webp\"},\"url\":\"https://mossflux.com/blog/tanimoto-cutoff-similar-compounds\"},{\"@id\":\"https://mossflux.com/blog/tanimoto-cutoff-similar-compounds#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q57055\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Tanimoto Similarity Threshold: Why 0.85 Depends on the Fingerprint\",\"url\":\"https://www.chemstitch.ai/blog/tanimoto-similarity-threshold-fingerprint\"},{\"@type\":\"CreativeWork\",\"name\":\"Tanimoto Similarity Explained — rosicast 0.0.0 documentation\",\"url\":\"https://gdl.readthedocs.io/en/latest/ipynbs/Notes/Tanimoto_Similarity_Explained.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Neighborhood Behavior: A Useful Concept for Validation of \\\"Molecular Diversity\\\" Descriptors (J Med Chem 1996, 39, 3049-3059)\",\"url\":\"https://doi.org/10.1021/jm960290n\"},{\"@type\":\"CreativeWork\",\"name\":\"Do Structurally Similar Molecules Have Similar Biological Activity? (J Med Chem 2002)\",\"url\":\"https://doi.org/10.1021/jm020155c\"},{\"@type\":\"CreativeWork\",\"name\":\"Activity-relevant similarity values for fingerprints and implications for similarity searching (F1000Research 2016)\",\"url\":\"https://f1000research.com/articles/5-591\"},{\"@type\":\"CreativeWork\",\"name\":\"Design · mossflux docs\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"API · mossflux docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"Benchmarks · mossflux docs\",\"url\":\"https://mossflux.com/docs/benchmarks\"},{\"@type\":\"CreativeWork\",\"name\":\"CLI · mossflux docs\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux docs\",\"url\":\"https://mossflux.com/#get\"}],\"dateModified\":\"2026-12-08\",\"datePublished\":\"2026-12-08\",\"description\":\"Which Tanimoto cutoff for similar compounds is right? None is universal: set it per fingerprint from random-pair scores in your library. Learn the 5 steps.\",\"headline\":\"Pick a Tanimoto cutoff for similar compounds\",\"image\":\"https://api.birchseek.com/m/5td-35zLsrAdqYDxFFsW17rXa1oU4T26.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/tanimoto-cutoff-similar-compounds#webpage\"},\"keywords\":[\"tanimoto cutoff for similar compounds\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/tanimoto-cutoff-similar-compounds#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q419175\"},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"},{\"@id\":\"https://www.wikidata.org/wiki/Q278487\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27701587\"},{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":1243},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"numerical programming package for the Python programming language\",\"name\":\"NumPy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NumPy\",\"https://www.wikidata.org/wiki/Q197520\",\"https://www.google.com/search?kgmid=/m/021plb\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\",\"https://www.google.com/search?kgmid=/m/047gplc\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - tanimoto
  - similarity search
  - molecular fingerprints
  - cheminformatics
  - morgan fingerprint
  - knn search
title: Pick a Tanimoto cutoff for similar compounds
---

**There is no universal Tanimoto cutoff for similar compounds: a threshold only means something for the fingerprint it was set on. Quote every cutoff with fingerprint type, radius, bit length and software, because a bare `Tanimoto >= 0.7` can't be reproduced. Pick the value by comparing scores against random pairs from your own library, scored with the same fingerprint.**

A cutoff of 0.7 or 0.85, copied from a paper, a blog post or another toolkit into a filter or an API call, often returns a different hit list than its source did. As [ChemStitch's threshold analysis](https://www.chemstitch.ai/blog/tanimoto-similarity-threshold-fingerprint) puts it, the cause is usually the fingerprint: the same molecule pair scores differently under each type.

After reading, you'll be able to state a Tanimoto cutoff for similar compounds that others can reproduce, justify it against a random-pair baseline and run it as an exact search.

> **Key Takeaways**
> - The 0.85 rule of thumb comes from Daylight-era library design, and a score above it does not guarantee shared activity.
> - Threshold search returns every molecule scoring at least t, so hits grow as t falls; kNN returns a fixed k.
> - A molecule scoring exactly t is a hit, because the engine compares exact fractions.
> - A cutoff bounds candidate popcounts, so pruning skips rows only on a proven bound and still matches a brute-force scan.

## What does a Tanimoto cutoff for similar compounds mean?

A Tanimoto cutoff is a minimum score t on the ratio c / (a + b - c): the bits two molecules share over the bits set in either. The ratio comes from three counts.

![Illustration for What does a Tanimoto cutoff for similar compounds mean?](/blog/tanimoto-cutoff-similar-compounds/image-1-d9d9a8e00792.webp)

[ChemStitch](https://www.chemstitch.ai/blog/tanimoto-similarity-threshold-fingerprint) defines them: a is the bits set in molecule A, b the bits set in molecule B, and c the bits set in both. A full criterion also names the fingerprint:

```text
Morgan radius 2, 2,048 bits, RDKit, Tanimoto >= t
```

In RDKit that fingerprint comes from `rdFingerprintGenerator.GetMorganGenerator(radius=2, fpSize=2048)`.

| Field | Value in this example |
|---|---|
| Fingerprint type | Morgan |
| Radius | 2 |
| Bit length | 2,048 |
| Software | RDKit |
| Cutoff | Tanimoto >= `t` |

Paracetamol `CC(=O)Nc1ccc(O)cc1` and phenacetin `CCOc1ccc(NC(C)=O)cc1` make a useful test pair. The [GDL Tanimoto notebook](https://gdl.readthedocs.io/en/latest/ipynbs/Notes/Tanimoto_Similarity_Explained.html) scores the pair at 0.5357142857142857, which is 15/28 in lowest terms.

Read as c / (a + b - c), that score means the shared bits and the bits set in either stand in the ratio 15 to 28. The division checks by hand: 15 ÷ 28 = 0.5357142857142857.

Change the radius, the width or the toolkit and a, b and c change, so the same pair gets a different score. ChemStitch reports that a PubChem search at a threshold of 85 returns phenacetin for paracetamol and drops it at 86, while its own RDKit Morgan script scores the pair at 0.533.

## Where does the 0.85 Tanimoto cutoff come from, and what should you use instead?

The 0.85 Tanimoto cutoff is a rule of thumb from early Daylight-fingerprint work, so test it on your own library before you rely on it.

Patterson et al. (J Med Chem 1996, 39:3049-3059) is the paper usually cited for it. It's titled ["Neighborhood Behavior: A Useful Concept for Validation of 'Molecular Diversity' Descriptors"](https://doi.org/10.1021/jm960290n), and it worked on Daylight fingerprints.

Martin, Kofron and Traphagen (J Med Chem 2002) later tested the idea against follow-up activity data under the title ["Do Structurally Similar Molecules Have Similar Biological Activity?"](https://doi.org/10.1021/jm020155c).

Jasial, Hu, Vogt and Bajorath (F1000Research 2016) published ["Activity-relevant similarity values for fingerprints and implications for similarity searching"](https://f1000research.com/articles/5-591), which puts the cutoff on a per-fingerprint footing.

[ChemStitch's analysis](https://www.chemstitch.ai/blog/tanimoto-similarity-threshold-fingerprint) states that the 0.85 value is a library-design heuristic from Daylight-era fingerprints. It isn't a general threshold, and a score above it doesn't guarantee shared activity.

To choose a Tanimoto cutoff for similar compounds in your own data:

1. Fix the fingerprint: type, radius, bit width, software.
2. Sample a few thousand random pairs from your library and score them with that fingerprint.
3. Read off the 95% and 99% levels of those scores, and set the cutoff above them.
4. Check the cutoff against compounds with known activity from your own project, counting how many known actives pass and how many inactives pass with them.

The random-pair levels move with the fingerprint, so repeat the sampling whenever you change radius or width.

## Threshold search or kNN: how does a cutoff become an exact query?

A cutoff becomes an exact query when the engine decides `score >= t` on the exact fraction and skips candidates only on a proven bound. mossflux's [design page](https://mossflux.com/docs/design) describes both search modes.

kNN returns the k nearest, which fits a fixed-size shortlist. kNN ranks by exact fraction, and ties go to the lower popcount, then the earlier row.

A molecule scoring exactly t is a hit.

| Mode | Returns | Fits |
|---|---|---|
| Threshold search | Every molecule scoring at least `t`, so hits grow as `t` falls | A complete list to review against known actives |
| kNN | The `k` nearest, ranked by exact fraction | A fixed-size shortlist |

The cutoff also limits the scan. For a query with popcount a and a candidate with popcount b, t <= min(a,b)/max(a,b). If a is 40 and t is 0.85, only candidates with popcounts from 34 to 47 can qualify.

Here is a threshold query for aspirin against `POST /v1/similarity`. The 0.7 threshold is only an example value:

```json
{
  "smiles": "CC(=O)Oc1ccccc1C(=O)O",
  "threshold": 0.7,
  "limit": 100
}
```

The [API page](https://mossflux.com/docs/api) documents the fields `smiles`, `threshold`, `k`, `limit` and `db`, and a per-request cap of 10,000 hits.

From the shell, `mossflux search` runs over an FPS file. On the [CLI page](https://mossflux.com/docs/cli), `--limit` caps only the printed hits, and the counts stay exact.

The [benchmarks page](https://mossflux.com/docs/benchmarks) reports 21.4 billion molecules a second effective on 8 cores (EPYC, native build) over ChEMBL 256-bit fingerprints at t = 0.85. It also states that these timings predate the 2026-10-03 hardening pass. The figure applies to that threshold and width only.

To see how hit counts change with t, [try the demo](https://mossflux.com/#demo).

## Frequently asked questions

### Does a Tanimoto score of 0.85 mean two compounds share activity?

No. Martin et al. (2002) measured follow-up activity, and Jasial et al. (2016) report activity-relevant values per fingerprint. Treat any cutoff as a filter.

### Does a score of 1.0 mean it's the same compound?

No. `score == 1.0` means equal bits. Canonicalise salts, tautomers and stereo before ingestion, as the [correctness page](https://mossflux.com/docs/correctness) describes for exact search.

### Can I reuse a cutoff tuned in RDKit in mossflux?

No. The [mossflux API page](https://mossflux.com/docs/api) says the server's 2,048-bit ECFP4-style bits are its own, not RDKit-compatible bit for bit. Re-derive the cutoff against random pairs for that fingerprint.

## Set and test your cutoff on your own library

Start by scoring random pairs from your library with the fingerprint your search will use, because that's the baseline your Tanimoto cutoff for similar compounds has to beat. Set `t` above that baseline, and record it with the fingerprint's type, radius, width and software so a colleague can rerun it.

A threshold search returns every molecule scoring at least `t`, matching a brute-force scan, so the list you review against known actives is complete. [Run it on your library](https://mossflux.com/#get) with mossflux, and use the [mossflux docs](https://mossflux.com/docs/) for the commands.

## Sources

[Tanimoto Similarity Threshold: Why 0.85 Depends on the…](https://www.chemstitch.ai/blog/tanimoto-similarity-threshold-fingerprint) · [Tanimoto Similarity Explained — rosicast 0.0.0 documentation](https://gdl.readthedocs.io/en/latest/ipynbs/Notes/Tanimoto_Similarity_Explained.html) · [Neighborhood Behavior: A Useful Concept for Validation of…](https://doi.org/10.1021/jm960290n) · [Do Structurally Similar Molecules Have Similar Biological…](https://doi.org/10.1021/jm020155c) · [Activity-relevant similarity values for fingerprints and…](https://f1000research.com/articles/5-591) · [Design · mossflux docs](https://mossflux.com/docs/design) · [API · mossflux docs](https://mossflux.com/docs/api) · [Benchmarks · mossflux docs](https://mossflux.com/docs/benchmarks). Every other source is linked where the article cites it.
