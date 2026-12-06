---
description: Are the Jaccard vs Tanimoto coefficient the same? Yes for sets and binary vectors. Learn where the extended and Rogers-Tanimoto forms differ, with an example.
faq:
  - answer: Yes, 1 minus the Tanimoto coefficient is a true metric, known as the Jaccard distance, for sets and binary vectors. It satisfies the triangle inequality as well as the other metric axioms, so you can use it wherever a method requires a metric distance.
    question: Is 1 minus Tanimoto a true distance metric?
  - answer: "A published test exists for this: the BMC Bioinformatics paper titled \"Jaccard/Tanimoto similarity test and estimation methods for biological presence-absence data\". Its abstract sets the problem as species presences and absences across bioregions, so check that your data fit that setting."
    question: Can I test whether a Jaccard or Tanimoto value is statistically significant?
  - answer: "Dice and Tanimoto rank hits identically, because Dice = 2T / (1 + T) rises whenever T rises. The cut-off values differ: a Tanimoto cut-off of 0.5 equals a Dice cut-off of about 0.67 (2 × 0.5 / 1.5), so don't reuse a threshold across the two."
    question: Will Dice and Tanimoto give the same ranking for one query?
  - answer: "The Jaccard index appears outside chemistry, mainly in ecology and microbiology. The BMC Bioinformatics paper on Jaccard/Tanimoto similarity applies it to binary presence-absence data, where it evaluates species co-occurrences. The paper's abstract sets the problem as species presences and absences across bioregions."
    question: Does the Jaccard index appear outside chemistry?
image: /blog/jaccard-tanimoto-coefficient/featured-fda36c79f3f3.webp
image_alt: "Illustration for Jaccard vs tanimoto coefficient: Are they equal?"
publishDate: "2026-12-06"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/jaccard-tanimoto-coefficient#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q865360\",\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q7150\",\"@type\":\"Thing\",\"description\":\"scientific study of the relationships between living organisms\",\"name\":\"Ecology\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Ecology\",\"https://www.wikidata.org/wiki/Q7150\",\"https://www.google.com/search?kgmid=/m/02mgp\"]}],\"datePublished\":\"2026-12-06\",\"description\":\"Are the Jaccard vs Tanimoto coefficient the same? Yes for sets and binary vectors. Learn where the extended and Rogers-Tanimoto forms differ, with an example.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, 1 minus the Tanimoto coefficient is a true metric, known as the Jaccard distance, for sets and binary vectors. It satisfies the triangle inequality as well as the other metric axioms, so you can use it wherever a method requires a metric distance.\"},\"name\":\"Is 1 minus Tanimoto a true distance metric?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A published test exists for this: the BMC Bioinformatics paper titled \\\"Jaccard/Tanimoto similarity test and estimation methods for biological presence-absence data\\\". Its abstract sets the problem as species presences and absences across bioregions, so check that your data fit that setting.\"},\"name\":\"Can I test whether a Jaccard or Tanimoto value is statistically significant?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Dice and Tanimoto rank hits identically, because Dice = 2T / (1 + T) rises whenever T rises. The cut-off values differ: a Tanimoto cut-off of 0.5 equals a Dice cut-off of about 0.67 (2 × 0.5 / 1.5), so don't reuse a threshold across the two.\"},\"name\":\"Will Dice and Tanimoto give the same ranking for one query?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The Jaccard index appears outside chemistry, mainly in ecology and microbiology. The BMC Bioinformatics paper on Jaccard/Tanimoto similarity applies it to binary presence-absence data, where it evaluates species co-occurrences. The paper's abstract sets the problem as species presences and absences across bioregions.\"},\"name\":\"Does the Jaccard index appear outside chemistry?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q7432\",\"@type\":\"Thing\",\"description\":\"one of the basic units of biological classification and a taxonomic rank\",\"name\":\"Species\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Species\",\"https://www.wikidata.org/wiki/Q7432\",\"https://www.google.com/search?kgmid=/m/06zf0\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q4913888\",\"@type\":\"Thing\",\"description\":\"data whose unit can take on only two possible states, traditionally labeled as 0 and 1 in accordance with the binary numeral system and Boolean algebra.\",\"name\":\"Binary data\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Binary_data\",\"https://www.wikidata.org/wiki/Q4913888\",\"https://www.google.com/search?kgmid=/m/0j7k4g5\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q128570\",\"@type\":\"Thing\",\"description\":\"interdisciplinary science that combines biology, computer science and statistics to help in the collection, analysis and understanding of biological data\",\"name\":\"Bioinformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Bioinformatics\",\"https://www.wikidata.org/wiki/Q128570\",\"https://www.google.com/search?kgmid=/m/01c62\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q4835939\",\"@type\":\"Thing\",\"description\":\"journal\",\"name\":\"BMC Bioinformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/BMC_Bioinformatics\",\"https://www.wikidata.org/wiki/Q4835939\",\"https://www.google.com/search?kgmid=/m/03gsmr5\"]}],\"name\":\"Jaccard vs tanimoto coefficient: Are they equal?\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/YcIQsjjJkCnzxA68zce1jAcl78z6aQ0G.webp\"},\"url\":\"https://mossflux.com/blog/jaccard-tanimoto-coefficient\"},{\"@id\":\"https://mossflux.com/blog/jaccard-tanimoto-coefficient#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q865360\"},{\"@id\":\"https://www.wikidata.org/wiki/Q7150\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Online calculator: Jaccard / Tanimoto coefficient\",\"url\":\"https://planetcalc.com/1664/\"},{\"@type\":\"CreativeWork\",\"name\":\"scipy.spatial.distance.rogerstanimoto\",\"url\":\"https://docs.scipy.org/doc/scipy/reference/generated/scipy.spatial.distance.rogerstanimoto.html\"},{\"@type\":\"CreativeWork\",\"name\":\"scipy.spatial.distance.jaccard — SciPy Manual\",\"url\":\"https://docs.scipy.org/doc/scipy/reference/generated/scipy.spatial.distance.jaccard.html\"},{\"@type\":\"CreativeWork\",\"name\":\"rdkit.DataStructs.cDataStructs module — RDKit documentation\",\"url\":\"https://www.rdkit.org/docs/source/rdkit.DataStructs.cDataStructs.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Why is Tanimoto index an appropriate choice for fingerprint-based similarity calculations?\",\"url\":\"https://jcheminf.biomedcentral.com/articles/10.1186/s13321-015-0069-3\"},{\"@type\":\"CreativeWork\",\"name\":\"Jaccard/Tanimoto similarity test and estimation methods for biological presence-absence data\",\"url\":\"https://link.springer.com/article/10.1186/s12859-019-3118-5\"},{\"@type\":\"CreativeWork\",\"name\":\"API · mossflux docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"CLI · mossflux docs\",\"url\":\"https://mossflux.com/docs/cli\"},{\"@type\":\"CreativeWork\",\"name\":\"Do Structurally Similar Molecules Have Similar Biological Activity?\",\"url\":\"https://en.wikipedia.org/wiki/Chemical_similarity\"},{\"@type\":\"CreativeWork\",\"name\":\"Daylight Theory: Fingerprints\",\"url\":\"https://www.daylight.com/dayhtml/doc/theory/theory.finger.html\"},{\"@type\":\"CreativeWork\",\"name\":\"jaccard_score, scikit-learn documentation\",\"url\":\"https://scikit-learn.org/stable/modules/generated/sklearn.metrics.jaccard_score.html\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux design\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux correctness\",\"url\":\"https://mossflux.com/docs/correctness\"},{\"@type\":\"CreativeWork\",\"name\":\"Jaccard index - Wikipedia\",\"url\":\"https://en.wikipedia.org/wiki/Jaccard_index\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com/#get\"}],\"dateModified\":\"2026-12-06\",\"datePublished\":\"2026-12-06\",\"description\":\"Are the Jaccard vs Tanimoto coefficient the same? Yes for sets and binary vectors. Learn where the extended and Rogers-Tanimoto forms differ, with an example.\",\"headline\":\"Jaccard vs tanimoto coefficient: Are they equal?\",\"image\":\"https://api.birchseek.com/m/YcIQsjjJkCnzxA68zce1jAcl78z6aQ0G.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/jaccard-tanimoto-coefficient#webpage\"},\"keywords\":[\"jaccard vs tanimoto coefficient\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/jaccard-tanimoto-coefficient#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q7432\"},{\"@id\":\"https://www.wikidata.org/wiki/Q4913888\"},{\"@id\":\"https://www.wikidata.org/wiki/Q128570\"},{\"@id\":\"https://www.wikidata.org/wiki/Q4835939\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":2626},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"numerical programming package for the Python programming language\",\"name\":\"NumPy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NumPy\",\"https://www.wikidata.org/wiki/Q197520\",\"https://www.google.com/search?kgmid=/m/021plb\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"oxoacid having the structure RC(=O)OH, used as a suffix in systematic name formation to denote the –C(=O)OH group including its carbon atom\",\"name\":\"Carboxylic acid\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Carboxylic_acid\",\"https://www.wikidata.org/wiki/Q134856\",\"https://www.google.com/search?kgmid=/m/01ts1\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - jaccard index
  - tanimoto coefficient
  - chemical fingerprints
  - similarity search
  - rdkit
  - scipy
title: "Jaccard vs tanimoto coefficient: Are they equal?"
---

**Jaccard vs Tanimoto coefficient: for binary vectors and sets they are [the same quantity](https://planetcalc.com/1664/), |A ∩ B| / |A ∪ B|, and the names come from different fields. Two things differ: the extended real-valued Tanimoto form and the Rogers-Tanimoto coefficient.**

Your general-purpose library says Jaccard, your chemistry tool says Tanimoto, and the numbers for the same pair of bit vectors look unrelated. `scipy.spatial.distance.jaccard` is documented as a [dissimilarity](https://docs.scipy.org/doc/scipy/reference/generated/scipy.spatial.distance.jaccard.html), while RDKit's `DataStructs.TanimotoSimilarity` is documented as a [similarity](https://www.rdkit.org/docs/source/rdkit.DataStructs.cDataStructs.html).

Afterwards you can tell when two tools must agree, and why a score from one toolkit's fingerprints can't be compared with another's.

Key takeaways on the Jaccard vs Tanimoto coefficient question:

- For binary vectors, Tanimoto ≤ Dice ≤ cosine. Dice and Tanimoto rank hits identically but need different cut-offs.
- Set the cut-off per fingerprint type, because 0.85 isn't universal. A distance of 0.15 is a similarity of 0.85.
- A prune that rejects only on a proven bound lets a fast threshold search return the same rows as a brute-force scan.
- Scores from different toolkits' fingerprints aren't comparable, even when the formula is identical.

## Jaccard vs Tanimoto coefficient: are they the same thing?

For sets and binary vectors, the Jaccard index and the binary Tanimoto coefficient are one formula under two names. [PlanetCalc](https://planetcalc.com/1664/) describes the "Jaccard / Tanimoto coefficient" as using "the ratio of the intersecting set to the union set as the measure of similarity."

![Illustration for Jaccard vs Tanimoto coefficient: are they the same thing?](/blog/jaccard-tanimoto-coefficient/image-1-fc23e3497c9c.webp)

Write a for the number of bits set in A, b for the number set in B, c for the number set in both, and d for the number clear in both.

| Context | Name used | Formula | Identical to Jaccard? |
| --- | --- | --- | --- |
| Two sets | Jaccard index | \|A ∩ B\| / \|A ∪ B\| | Yes (same thing) |
| Two binary fingerprints | Tanimoto | c / (a + b − c) | Yes |
| Two real-valued vectors | Extended Tanimoto | A·B / (\|A\|² + \|B\|² − A·B) | No, but it reduces to the binary form on 0/1 data |
| Bit vectors that count shared zeros | Rogers-Tanimoto | (c + d) / (c + d + 2(a + b − 2c)) | No |

Two names exist because separate fields use the same ratio. The Jaccard vs Tanimoto coefficient debate is about vocabulary, not arithmetic. A [BMC Bioinformatics paper on presence-absence data](https://link.springer.com/article/10.1186/s12859-019-3118-5) opens by noting that surveys of species presences and absences "are used in a broad area of biological studies from ecology to microbiology." Species co-occurrence is the same calculation as comparing two fingerprints.

For chemistry, Bajusz, Rácz and Héberger ask ["Why is Tanimoto index an appropriate choice for fingerprint-based similarity calculations?"](https://jcheminf.biomedcentral.com/articles/10.1186/s13321-015-0069-3) (J. Cheminform., 2015). Their subject is the Tanimoto index on fingerprints, which is why chemistry tools use that name for the binary form.

Each form suits different data:

- Jaccard index: comparing sets, such as species lists or token sets.
- Tanimoto on fingerprints: comparing molecules by bits set, where the result matches Jaccard exactly.
- Extended Tanimoto: weighted or count vectors, where you shouldn't expect Jaccard to agree.
- Rogers-Tanimoto: cases where a shared absence is evidence of similarity, which is rare for fingerprints.

## Jaccard vs Tanimoto coefficient variants: do the real-valued and Rogers-Tanimoto forms match?

The extended Tanimoto form matches the binary one only on 0/1 data, and the Rogers-Tanimoto coefficient never matches it, because it also counts bits that are 0 in both vectors. Only the binary form is Jaccard.

1. Binary form: T = c / (a + b - c). It equals Jaccard.
2. Extended form: T = A·B / (|A|² + |B|² - A·B), for vectors with real-valued entries. For 0/1 vectors, A·B = c, |A|² = a and |B|² = b, so it reduces to the binary form. It equals Jaccard only when every entry is 0 or 1.
3. [The Rogers-Tanimoto coefficient](https://docs.scipy.org/doc/scipy/reference/generated/scipy.spatial.distance.rogerstanimoto.html): matches over matches plus twice the mismatches. Matches are c + d and mismatches are a + b - 2c, so the coefficient is (c + d) / (2a + 2b - 3c + d). It is not Jaccard, because d is in it.

The d term sits in both the numerator and the denominator. In a sparse fingerprint almost every position is 0 in both vectors, so d is large and pushes the score towards 1. That is the wrong direction for fingerprints. Two unrelated molecules end up looking close.

Take two 2,048-bit fingerprints with 50 bits set each and no bit in common. Jaccard is 0. Rogers-Tanimoto is 1,948 / 2,148, about 0.91, because d = 2,048 - 100 = 1,948.

A tool that reports Rogers-Tanimoto will therefore disagree with one that reports Jaccard or binary Tanimoto on almost every fingerprint pair. Read the formula before you trust the label. A name that ends in Tanimoto doesn't prove that shared zeros are left out, so check whether the docs mention the d term.

## Jaccard vs Tanimoto coefficient by hand: how do you score one pair of bit vectors?

To score one pair of bit vectors, count a (the 1 bits in A), b (the 1 bits in B) and c (the positions where both have a 1), then divide c by the union a + b - c. Take A = 10110110 and B = 10011100, with positions numbered 1 to 8.

```text
1. Count a, the ones in A (positions 1,3,4,6,7):    a = 5
2. Count b, the ones in B (positions 1,4,5,6):      b = 4
3. Count c, ones in both (positions 1,4,6):         c = 3
4. Union = a + b - c = 5 + 4 - 3:                   6
5. Tanimoto T = c / union = 3 / 6:                  0.5
6. Distance = 1 - T:                                0.5
7. Dice = 2c / (a + b) = 6 / 9:                     0.6667
8. Cosine = c / sqrt(a * b) = 3 / sqrt(20):         0.6708
```

Steps 3 and 4 are where people slip. Positions 2 and 8 are 0 in both vectors, so d = 2, and Tanimoto ignores them.

Rogers-Tanimoto counts those two positions as matches, and the other 3 positions (3, 5 and 7) as mismatches. Adding d to the matches is the only change from the Jaccard calculation.

The order of a and b doesn't matter either. T(A, B) = T(B, A), because swapping them leaves the union and c unchanged. You can score the query against the library, or the library against the query, and get the same numbers.

The three scores order as Tanimoto 0.5 < Dice 0.6667 < cosine 0.6708 for this pair. The order holds for any pair of binary vectors.

Dice equals 2T / (1 + T), which is at least T because T never exceeds 1. Cosine is at least Dice because (a + b) / 2 is at least sqrt(a * b), the arithmetic-geometric mean inequality.

To check step 7, compute 2T / (1 + T) = 1 / 1.5 = 0.6667. Going the other way, T = Dice / (2 - Dice) = 0.6667 / 1.3333 = 0.5.

Because the two formulas are monotone transforms of each other, Dice and Tanimoto rank hits identically for one query. Their cut-offs differ: a Tanimoto cut-off of 0.5 is a Dice cut-off of 0.6667.

Cosine depends on a and b separately, not only on T, so it can order hits differently. On binary data, the Jaccard vs Tanimoto coefficient name never changes a score. Switching to cosine can change which hits come first.

## Which fingerprint scores count as similar, and what is the 0.85 myth?

A Tanimoto score counts as similar only relative to the fingerprint that produced it. Each fingerprint type turns the same two molecules into a different pair of bit sets, and the [Daylight theory manual](https://www.daylight.com/dayhtml/doc/theory/theory.finger.html) defines the Tanimoto coefficient over those fingerprint bits.

The 0.85 myth is the belief that a score of 0.85 or above marks two molecules as similar, whatever fingerprint you used. Each fingerprint type gives the same pair different bits, and so a different score, so set the cut-off per fingerprint type.

A high score doesn't guarantee similar activity either. Martin, Kofron and Traphagen asked ["Do structurally similar molecules have similar biological activity?"](https://en.wikipedia.org/wiki/Chemical_similarity) (J. Med. Chem., 2002).

The review ["Molecular Similarity in Medicinal Chemistry"](https://en.wikipedia.org/wiki/Chemical_similarity) by Maggiora, Vogt, Stumpfe and Bajorath (J. Med. Chem., 2014) treats the same question.

For a concrete query, take aspirin, `CC(=O)Oc1ccccc1C(=O)O`. The [mossflux API docs](https://mossflux.com/docs/api) list `POST /v1/similarity` with the fields smiles, threshold, k, limit and db. A threshold search needs only the first two:

```json
{
  "smiles": "CC(=O)Oc1ccccc1C(=O)O",
  "threshold": 0.5
}
```

Tune the 0.5 for your fingerprint; it's a starting value, not a recommended cut-off. Start loose, look at the hits, then tighten it. Too low and weak matches swamp the list. Too high and you miss close analogues.

Each toolkit builds its own bits from a SMILES, so scores from different toolkits are not comparable, even for the same SMILES. Compare a score only with scores from the same fingerprint settings. If you change the radius or the bit length, rescore the whole set.

To run a similarity search over an FPS file from the shell, use the `mossflux search` subcommand described in the [CLI docs](https://mossflux.com/docs/cli).

## Jaccard vs Tanimoto in RDKit, SciPy and scikit-learn: which function?

For binary input, RDKit's `DataStructs.TanimotoSimilarity`, chemfp's `threshold_tanimoto_search`, SciPy's `jaccard` and scikit-learn's `jaccard_score` compute the same quantity. SciPy's is the one that trips code reviews, because it returns a distance.

| | RDKit | chemfp | SciPy | scikit-learn |
| --- | --- | --- | --- | --- |
| Function | `DataStructs.TanimotoSimilarity` | `threshold_tanimoto_search` | `scipy.spatial.distance.jaccard` | `sklearn.metrics.jaccard_score` |
| Returns | Similarity | Similarity scores | Distance | Similarity |
| Tanimoto similarity | Use as is | Use as is | 1 minus result | Use as is |
| Input it expects | Fingerprints | Fingerprints | Boolean arrays | Label arrays |

RDKit's DataStructs module lists [`TanimotoSimilarity`](https://www.rdkit.org/docs/source/rdkit.DataStructs.cDataStructs.html) among its functions.

[scikit-learn's page](https://scikit-learn.org/stable/modules/generated/sklearn.metrics.jaccard_score.html) defines the Jaccard index as "the size of the intersection divided by the size of the union of two label sets", so `jaccard_score` is a similarity, but it's built for label arrays.

Two empty fingerprints give 0/0, and each library sets its own rule for that case. SciPy documents its all-zero behaviour on the `jaccard` page, and scikit-learn controls it with the `zero_division` parameter of `jaccard_score`.

The two rules don't treat the empty pair the same way, so filter or special-case empty fingerprints before you score anything. An empty fingerprint can point to a problem upstream, such as a SMILES that failed to parse. Log it rather than score it.

"Jaccard" in one tool equals "Tanimoto" in another under these conditions:

- Binary vectors or sets: same quantity, whatever the name.
- A distance on one side: they match only after you convert it to a similarity with 1 minus the result.
- Fingerprints from different toolkits: not comparable, even with identical formulas, because each toolkit turns a molecule into different bits.

Each function fits a different job:

- RDKit: scoring pairs in Python when the fingerprints are RDKit's own.
- chemfp: threshold searches over a fingerprint collection.
- SciPy: general boolean arrays, when you want a distance.
- scikit-learn: comparing predicted and true label sets.

## How does a similarity threshold become a popcount bound?

A Tanimoto threshold becomes a popcount bound because the shared bits can't outnumber the smaller of two popcounts, so the popcounts alone cap the best score a pair can reach.

Call the on-bit counts a and b, and the shared on-bits c. Then T = c / (a + b − c). Since c ≤ min(a, b), the union is at least max(a, b), so T ≤ min(a, b) / max(a, b).

A hit at threshold t therefore needs a popcount between t·a and a/t. Anything outside that window can be skipped.

Take a query with 40 on-bits and t = 0.7. Only rows with 28 to 57 on-bits can qualify (a/t is 57.14, rounded down).

A row with 20 on-bits scores at most 20/40 = 0.5, so it is rejected without comparing a single bit. The same bound works for any query: compute the popcount range once, skip every row outside it, and score only the rows inside it. The higher the threshold, the narrower that range becomes.

The prune is cheap when rows are sorted by popcount, because the qualifying range is then one contiguous slice. mossflux's [design page](https://mossflux.com/docs/design) describes BitBound pruning over a popcount-sorted arena.

### Why the prune can't change the answer

Exact means the result matches a brute-force scan row for row, with neither missed hits nor extra rows. A prune rejects a row only when the bound proves it can't reach t, and every row that survives still gets its exact score.

Floating point is where a bound can quietly fail. A product like t·a can land a hair off an integer and exclude a true hit. A safe implementation rounds the bound outward, so it can only keep extra rows. Those rows still get their exact score, and any that miss t drop out.

The [correctness page](https://mossflux.com/docs/correctness) defines what "exact" means and lists the tests behind it.

### Edge cases that decide whether two tools agree

- `score == 1.0` means equal bits, not the same compound. Salts, tautomers and stereo must be canonicalised before ingestion.
- A tool with another tie rule can return a different top k from identical scores.

mossflux's search is exact only, with no approximate mode. A score from `mossflux search` or `POST /v1/similarity` uses mossflux's own bits, so compare it only with other mossflux scores.

You can run a threshold query against ChEMBL in the [mossflux demo](https://mossflux.com/#demo).

## Frequently asked questions

### Is 1 minus Tanimoto a true distance metric?

Subtracting the Tanimoto coefficient from 1 gives the [Jaccard distance](https://en.wikipedia.org/wiki/Jaccard_index), which is a proper metric for sets and binary vectors. You can use it wherever a method requires a metric distance.

### Can I test whether a Jaccard or Tanimoto value is statistically significant?

A published test exists. The [BMC Bioinformatics paper](https://link.springer.com/article/10.1186/s12859-019-3118-5) is titled "Jaccard/Tanimoto similarity test and estimation methods for biological presence-absence data". Its abstract sets the problem as species presences and absences across bioregions, so check that your data fit that setting.

### Will Dice and Tanimoto give the same ranking for one query?

They rank hits identically, because Dice = 2T / (1 + T) rises whenever T rises. A Tanimoto cut-off of 0.5 equals a Dice cut-off of about 0.67 (2 × 0.5 / 1.5), so don't reuse a threshold across the two.

### Does the Jaccard index appear outside chemistry?

It does, mainly in ecology and microbiology. The same [BMC Bioinformatics paper](https://link.springer.com/article/10.1186/s12859-019-3118-5) applies Jaccard/Tanimoto similarity to binary presence-absence data, where it evaluates species co-occurrences across bioregions.

## Run an exact Tanimoto threshold search on your own library

Before you compare scores from two tools, check whether each function returns a distance or a similarity, and which fingerprint produced the bits. Then check how each one handles empty fingerprints. Those three checks catch the usual causes of a mismatch.

Then take a fingerprinted library and a threshold, and get exactly the rows a brute-force scan would return. [Run mossflux on your library](https://mossflux.com/#get).

It's free and open source (`MIT OR Apache-2.0`), and it installs from source with `cargo install --git https://github.com/loruorg/mossflux mossflux-cli`. Run `mossflux search` over an FPS file, or post aspirin `CC(=O)Oc1ccccc1C(=O)O` and a threshold to `POST /v1/similarity`.

The [mossflux docs home](https://mossflux.com/docs/) links to the CLI, API and design pages.

## Sources

[Online calculator: Jaccard / Tanimoto coefficient](https://planetcalc.com/1664/) · [scipy.spatial.distance.rogerstanimoto](https://docs.scipy.org/doc/scipy/reference/generated/scipy.spatial.distance.rogerstanimoto.html) · [scipy.spatial.distance.jaccard — SciPy Manual](https://docs.scipy.org/doc/scipy/reference/generated/scipy.spatial.distance.jaccard.html) · [rdkit.DataStructs.cDataStructs module — RDKit documentation](https://www.rdkit.org/docs/source/rdkit.DataStructs.cDataStructs.html) · [Jaccard/Tanimoto similarity test and estimation methods for…](https://link.springer.com/article/10.1186/s12859-019-3118-5) · [Why is Tanimoto index an appropriate choice for…](https://jcheminf.biomedcentral.com/articles/10.1186/s13321-015-0069-3) · [Do Structurally Similar Molecules Have Similar Biological…](https://en.wikipedia.org/wiki/Chemical_similarity) · [mossflux · exact similarity search at billions of molecules…](https://mossflux.com/#get). Every other source is linked where the article cites it.
