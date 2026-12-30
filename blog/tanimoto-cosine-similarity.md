---
description: "Tanimoto vs cosine similarity fingerprints: which one? Use Tanimoto, c/(a+b-c). Cosine never scores below Tanimoto, so cutoffs differ. Learn both formulas."
faq:
  - answer: mossflux does not support cosine similarity, because it has no cosine option. It searches binary fingerprints by Tanimoto similarity, so a cosine hit list has to come from another toolkit. Searches in mossflux run on Tanimoto similarity alone, so any cosine ranking has to be produced outside the tool.
    question: Does mossflux support cosine similarity?
  - answer: Dice does not rank compounds differently from Tanimoto; the order is identical. With T = c/(a+b-c), Dice is 2c/(a+b) = 2T/(1+T), which rises with T, so only the cutoff changes. A Tanimoto cutoff of 0.85 becomes a Dice cutoff of 0.919.
    question: Does Dice rank compounds differently from Tanimoto?
  - answer: Report the name of the fingerprint next to a Tanimoto score, because Tanimoto values for one pair can differ widely between fingerprints. The score alone does not say which fingerprint produced it. Add the width, folding and threshold so someone else can rerun the search.
    question: What should I report beside a Tanimoto score?
image: /blog/tanimoto-cosine-similarity/featured-a1aa714a7dc6.webp
image_alt: Illustration for Tanimoto vs cosine similarity for fingerprints
publishDate: "2026-12-30"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/tanimoto-cosine-similarity#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q847073\",\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]}],\"dateModified\":\"2026-12-30\",\"datePublished\":\"2026-12-30\",\"description\":\"Tanimoto vs cosine similarity fingerprints: which one? Use Tanimoto, c/(a+b-c). Cosine never scores below Tanimoto, so cutoffs differ. Learn both formulas.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mossflux does not support cosine similarity, because it has no cosine option. It searches binary fingerprints by Tanimoto similarity, so a cosine hit list has to come from another toolkit. Searches in mossflux run on Tanimoto similarity alone, so any cosine ranking has to be produced outside the tool.\"},\"name\":\"Does mossflux support cosine similarity?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Dice does not rank compounds differently from Tanimoto; the order is identical. With T = c/(a+b-c), Dice is 2c/(a+b) = 2T/(1+T), which rises with T, so only the cutoff changes. A Tanimoto cutoff of 0.85 becomes a Dice cutoff of 0.919.\"},\"name\":\"Does Dice rank compounds differently from Tanimoto?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Report the name of the fingerprint next to a Tanimoto score, because Tanimoto values for one pair can differ widely between fingerprints. The score alone does not say which fingerprint produced it. Add the width, folding and threshold so someone else can rerun the search.\"},\"name\":\"What should I report beside a Tanimoto score?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q910164\",\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1026367\",\"@type\":\"Thing\",\"description\":\"machine learning library for the Python programming language\",\"name\":\"Scikit-learn\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Scikit-learn\",\"https://www.wikidata.org/wiki/Q1026367\",\"https://www.google.com/search?kgmid=/m/0h97pvq\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q6294930\",\"@type\":\"Thing\",\"description\":\"peer-reviewed scientific journal\",\"name\":\"Journal of Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Journal_of_Cheminformatics\",\"https://www.wikidata.org/wiki/Q6294930\",\"https://www.google.com/search?kgmid=/m/0k2h7k_\"]}],\"name\":\"Tanimoto vs cosine similarity for fingerprints\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/8vhwR6ZyiMxAxS4mCzG2w078wOdrb-cg.webp\"},\"url\":\"https://mossflux.com/blog/tanimoto-cosine-similarity\"},{\"@id\":\"https://mossflux.com/blog/tanimoto-cosine-similarity#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q847073\"},{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"6.2: Similarity Coefficients - Chemistry LibreTexts\",\"url\":\"https://chem.libretexts.org/Courses/Intercollegiate_Courses/Cheminformatics/06:_Molecular_Similarity/6.02:_Similarity_Coefficients\"},{\"@type\":\"CreativeWork\",\"name\":\"Similarity and distance metrics — scikit-fingerprints documentation\",\"url\":\"https://scikit-fingerprints.readthedocs.io/latest/examples/08_similarity_and_distance_metrics.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Tanimoto vs dice coefficient: Convert a cutoff\",\"url\":\"https://mossflux.com/blog/tanimoto-vs-dice-coefficient\"},{\"@type\":\"CreativeWork\",\"name\":\"Please stop saying \\\"The Tanimoto similarity is\\\" - RDKit blog\",\"url\":\"https://greglandrum.github.io/rdkit-blog/posts/2025-07-17-naming-similarity-metrics.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Why is Tanimoto index an appropriate choice for fingerprint-based similarity calculations?\",\"url\":\"https://link.springer.com/article/10.1186/s13321-015-0069-3\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com/#demo\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com\"},{\"@type\":\"CreativeWork\",\"name\":\"Tanimoto 1.0 does not mean the same compound (mossflux)\",\"url\":\"https://mossflux.com/blog/tanimoto-same-compound\"},{\"@type\":\"CreativeWork\",\"name\":\"How to check fingerprints across toolkits (mossflux)\",\"url\":\"https://mossflux.com/blog/rdkit-fingerprint-compatibility\"}],\"dateModified\":\"2026-12-30\",\"datePublished\":\"2026-12-30\",\"description\":\"Tanimoto vs cosine similarity fingerprints: which one? Use Tanimoto, c/(a+b-c). Cosine never scores below Tanimoto, so cutoffs differ. Learn both formulas.\",\"headline\":\"Tanimoto vs cosine similarity for fingerprints\",\"image\":\"https://api.birchseek.com/m/8vhwR6ZyiMxAxS4mCzG2w078wOdrb-cg.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/tanimoto-cosine-similarity#webpage\"},\"keywords\":[\"tanimoto vs cosine similarity fingerprints\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/tanimoto-cosine-similarity#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q910164\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1026367\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q6294930\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":1150},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"type of molecular fingerprint\",\"name\":\"extended-connectivity fingerprint\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q126094665\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"academic discipline in cheminformatics\",\"name\":\"Virtual screening\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Virtual_screening\",\"https://www.wikidata.org/wiki/Q4112105\",\"https://www.google.com/search?kgmid=/m/025tl5f\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - tanimoto
  - cosine similarity
  - molecular fingerprints
  - cheminformatics
  - similarity search
title: Tanimoto vs cosine similarity for fingerprints
updatedDate: "2026-12-30"
---

For Tanimoto vs cosine similarity fingerprints, pick Tanimoto, c/(a+b-c), unless a published reason says otherwise. Cosine, c/sqrt(a*b), is never lower than Tanimoto for the same pair, so a cutoff set for one metric doesn't carry to the other. Here a and b are the on-bit counts of two binary fingerprints, and c is the number of bits they share.

At a fixed cutoff, switching from Tanimoto to cosine changes which rows come back.

After reading, you can write both formulas from popcounts, predict how far the two scores differ for a given pair, and report a similarity result that someone else can reproduce.

> **Key Takeaways**
> - A cutoff belongs to its metric: Tanimoto 0.85 equals [Dice 0.919](https://mossflux.com/blog/tanimoto-vs-dice-coefficient), but cosine has no exact conversion.
> - Metrics that rank compounds alike still give different scores, so agreement on order doesn't let you reuse a threshold.
> - A score of 1.0 means equal bits, not [the same compound](https://mossflux.com/blog/tanimoto-same-compound).
> - One pair scores differently under different fingerprints, so a value needs its fingerprint named beside it.

## Tanimoto vs cosine similarity: how do the formulas differ on fingerprints?

Tanimoto divides the shared on-bits by the union of on-bits, while cosine divides them by the geometric mean of the two popcounts.

![Illustration for Tanimoto vs cosine similarity: how do the formulas differ on fingerprints?](/blog/tanimoto-cosine-similarity/image-1-ba84c6c5694c.webp)

| | Tanimoto (Jaccard) | Cosine |
| --- | --- | --- |
| Binary form | c / (a + b - c) | c / sqrt(a·b) |
| Count-vector form | x·y / (x·x + y·y - x·y) | x·y / (sqrt(x·x) · sqrt(y·y)) |
| Value range | 0 to 1 | 0 to 1 |
| Relation | Never above cosine | Never below Tanimoto |

The [LibreTexts cheminformatics course](https://chem.libretexts.org/Courses/Intercollegiate_Courses/Cheminformatics/06:_Molecular_Similarity/6.02:_Similarity_Coefficients) lists the Tanimoto (Jaccard) coefficient and the cosine coefficient together, each running from 0 to 1.

Use the binary form for bit vectors. Use the count form for count fingerprints, where x and y hold per-feature counts. The [scikit-fingerprints documentation](https://scikit-fingerprints.readthedocs.io/latest/examples/08_similarity_and_distance_metrics.html) says different metrics and metric variants are used for binary and count fingerprints.

Assume a=4, b=6 and c=3. The union is 4 + 6 - 3 = 7, so Tanimoto is 3/7 = 0.429. Cosine is 3/sqrt(24) = 3/4.899 = 0.612.

Cosine is never the lower score because a + b ≥ 2·sqrt(ab) and c ≤ min(a, b) ≤ sqrt(ab). So a + b - c ≥ sqrt(ab), and the cosine denominator is the smaller one.

Equal popcounts narrow the gap slightly. For a=b=5 and c=3, Tanimoto is 3/7 = 0.429 and cosine is 3/5 = 0.600, a gap of 0.171 against 0.183 for the first pair. They're equal only when a=b=c.

## Does cosine similarity rank fingerprints differently from Tanimoto?

Cosine and Tanimoto give different scores and can order tied pairs differently, so a cutoff can't move from one metric to the other.

Bajusz, Rácz and Héberger [compared fingerprint similarity coefficients](https://link.springer.com/article/10.1186/s13321-015-0069-3) in J. Cheminform. 2015 and report that Tanimoto, Dice, cosine and Soergel "could produce the same rankings". That result concerns order within their comparison and gives no rule for transferring score values.

When you weigh Tanimoto vs cosine similarity fingerprints, ranking order and score values need separate treatment. Metrics that agree on order can still disagree on ties.

Dice converts exactly: D = 2T/(1+T), so [Tanimoto 0.85 is Dice 0.919](https://mossflux.com/blog/tanimoto-vs-dice-coefficient). Cosine doesn't have a one-to-one rule like that, so a threshold belongs to a metric and a fingerprint together.

Assume two pairs with these popcounts. Pair 1 has a=4, b=12 and c=4. Pair 2 has a=10, b=10 and c=5. Both give Tanimoto 1/3, a tie.

Cosine gives 4/√48 = 0.577 for pair 1 and 5/10 = 0.500 for pair 2. Cosine separates them because it's sensitive to a and b individually.

The fingerprint matters as much as the metric. [Greg Landrum's RDKit blog](https://greglandrum.github.io/rdkit-blog/posts/2025-07-17-naming-similarity-metrics.html) warns that "the Tanimoto similarities calculated using different fingerprints can be very, very different." A value such as 0.85 means something only with its metric and fingerprint named beside it.

## Tanimoto vs cosine similarity for fingerprints: which should a library search use?

When weighing Tanimoto vs cosine similarity fingerprints for a library search, use Tanimoto on binary fingerprints unless a published reason says otherwise.

Swapping the metric changes the hit list. At a fixed threshold, cosine passes every row Tanimoto passes and some more, and the top-k order can also change in places.

Exact search means the same rows as a brute-force scan under the same metric. Change the metric and the scan you're comparing against changes with it.

Popcounts alone bound Tanimoto. Since c <= min(a, b) and the union is at least max(a, b), T <= min(a, b) / max(a, b). For threshold t, a row with b on-bits can only pass a query with a on-bits if t·a <= b <= a/t.

At t = 0.85 and a query with 40 on-bits, that window is 34 to 47 on-bits, and rows outside it are never scored. Pruning on this window is one way to [speed up Tanimoto search and keep every hit](https://mossflux.com/blog/speed-up-tanimoto-search).

An exact implementation computes this window in exact rational arithmetic, so floating-point error can't drop a true hit. It also fixes a kNN tie-break, for example lower popcount first, then earlier row, so equal scores come back in the same order every run.

Report these together with every result:

- metric
- fingerprint type
- width
- folding
- threshold

 Record the radius too, as in the [guide to ECFP4 and Morgan settings](https://mossflux.com/blog/ecfp4-vs-morgan-fingerprint). mossflux's ECFP4-style bits are its own, so see [how to check fingerprints across toolkits](https://mossflux.com/blog/rdkit-fingerprint-compatibility) before comparing hit sets.

A score of 1.0 means equal bits, as the [explainer on Tanimoto 1.0](https://mossflux.com/blog/tanimoto-same-compound) shows, so canonicalise salts, tautomers and stereo before ingestion. To see exact threshold hits on ChEMBL 37, [try the demo](https://mossflux.com/#demo).

## Frequently asked questions

### Does mossflux support cosine similarity?

[mossflux](https://mossflux.com) has a cosine option. It searches binary fingerprints by Tanimoto or Cosine similarity, so a cosine hit list does not have to come from another toolkit.

### Does Dice rank compounds differently from Tanimoto?

No, the order is identical. With T = c/(a+b-c), Dice is 2c/(a+b) = 2T/(1+T), which rises with T, so only the cutoff changes, as the [Tanimoto to Dice conversion](https://mossflux.com/blog/tanimoto-vs-dice-coefficient) shows.

### What should I report beside a Tanimoto score?

Name the fingerprint, because [Tanimoto values for one pair](https://greglandrum.github.io/rdkit-blog/posts/2025-07-17-naming-similarity-metrics.html) can differ widely between fingerprints. Add the width, folding and threshold so someone else can rerun the search.

## Run an exact Tanimoto search on your own library

Start by fixing the reporting set for your library: Tanimoto as the metric, plus the fingerprint type, width, folding and threshold, written down with every result.

Then check a sample of hits against a brute-force scan of the same library. [mossflux](https://mossflux.com) searches by Tanimoto only, and every result matches a brute-force scan.

[Run it on your library](https://mossflux.com/#get) and diff the rows.

## Sources

[Tanimoto 1.0 does not mean the same compound (mossflux)](https://mossflux.com/blog/tanimoto-same-compound) · [6.2: Similarity Coefficients - Chemistry LibreTexts](https://chem.libretexts.org/Courses/Intercollegiate_Courses/Cheminformatics/06:_Molecular_Similarity/6.02:_Similarity_Coefficients) · [Similarity and distance metrics — scikit-fingerprints…](https://scikit-fingerprints.readthedocs.io/latest/examples/08_similarity_and_distance_metrics.html) · [Why is Tanimoto index an appropriate choice for…](https://link.springer.com/article/10.1186/s13321-015-0069-3) · [Tanimoto vs dice coefficient: Convert a cutoff](https://mossflux.com/blog/tanimoto-vs-dice-coefficient) · [Please stop saying "The Tanimoto similarity is" - RDKit blog](https://greglandrum.github.io/rdkit-blog/posts/2025-07-17-naming-similarity-metrics.html) · [mossflux · exact similarity search at billions of molecules…](https://mossflux.com/#demo) · [mossflux · exact similarity search at billions of molecules…](https://mossflux.com). Every other source is linked where the article cites it.

Facts checked on 30 December 2026 against 9 sources.
