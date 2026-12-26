---
description: "Tanimoto vs Dice coefficient: both rank compounds in the same order, and D = 2T/(1 + T). Learn to convert a cutoff by hand: Tanimoto 0.85 is Dice 0.919."
faq:
  - answer: "The Tanimoto coefficient is the Jaccard index when you apply it to sets or binary fingerprints. Chemistry LibreTexts lists them as one metric, the \"Tanimoto (Jaccard) coefficient\". Both count the shared set bits and divide by the bits set in either fingerprint, |A∩B| / |A∪B|. Our Jaccard vs Tanimoto article compares the two names in more detail."
    question: Is the Tanimoto coefficient the same as the Jaccard index?
  - answer: The Dice coefficient is also called the Hodgkin index in the table of similarity coefficients on Chemistry LibreTexts. The same table gives Tanimoto the alternative name Jaccard and gives the cosine coefficient the name Carbo index. Search for any of these names when a paper reports a similarity score and you need to know which formula produced it.
    question: Does the Dice coefficient have other names?
  - answer: "You can keep the fingerprint you already have, because both coefficients read the same bit vectors. They use the same three counts: the bits set in each molecule and the bits they share. Only the formula that combines those counts changes. The choice of fingerprint, such as MACCS keys or ECFP, is separate from the choice of coefficient."
    question: Do I need a different fingerprint to use Dice instead of Tanimoto?
image: /blog/tanimoto-vs-dice-coefficient/featured-1e32a283ebae.webp
image_alt: Two abstract geometric networks in green and dark metal meet along a glowing orange line on a dark split background.
publishDate: "2026-12-26"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/tanimoto-vs-dice-coefficient#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q865360\",\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q910164\",\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]}],\"datePublished\":\"2026-12-26\",\"description\":\"Tanimoto vs Dice coefficient: both rank compounds in the same order, and D = 2T/(1 + T). Learn to convert a cutoff by hand: Tanimoto 0.85 is Dice 0.919.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The Tanimoto coefficient is the Jaccard index when you apply it to sets or binary fingerprints. Chemistry LibreTexts lists them as one metric, the \\\"Tanimoto (Jaccard) coefficient\\\". Both count the shared set bits and divide by the bits set in either fingerprint, |A∩B| / |A∪B|. Our Jaccard vs Tanimoto article compares the two names in more detail.\"},\"name\":\"Is the Tanimoto coefficient the same as the Jaccard index?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The Dice coefficient is also called the Hodgkin index in the table of similarity coefficients on Chemistry LibreTexts. The same table gives Tanimoto the alternative name Jaccard and gives the cosine coefficient the name Carbo index. Search for any of these names when a paper reports a similarity score and you need to know which formula produced it.\"},\"name\":\"Does the Dice coefficient have other names?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can keep the fingerprint you already have, because both coefficients read the same bit vectors. They use the same three counts: the bits set in each molecule and the bits they share. Only the formula that combines those counts changes. The choice of fingerprint, such as MACCS keys or ECFP, is separate from the choice of coefficient.\"},\"name\":\"Do I need a different fingerprint to use Dice instead of Tanimoto?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\",\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q5645805\",\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q126094665\",\"@type\":\"Thing\",\"description\":\"type of molecular fingerprint\",\"name\":\"extended-connectivity fingerprint\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q126094665\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\",\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q41506\",\"@type\":\"Thing\",\"description\":\"private research university in Stanford, California, USA\",\"name\":\"Stanford University\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Stanford_University\",\"https://www.wikidata.org/wiki/Q41506\",\"https://www.google.com/search?kgmid=/m/06pwq\"]}],\"name\":\"Tanimoto vs dice coefficient: Convert a cutoff\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/G_98kgtvU-0naZ3ccfnQrPU4pRaCAb7f.webp\"},\"url\":\"https://mossflux.com/blog/tanimoto-vs-dice-coefficient\"},{\"@id\":\"https://mossflux.com/blog/tanimoto-vs-dice-coefficient#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q865360\"},{\"@id\":\"https://www.wikidata.org/wiki/Q910164\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mossflux repository README\",\"url\":\"https://github.com/loruorg/mossflux\"},{\"@type\":\"CreativeWork\",\"name\":\"Why is Tanimoto index an appropriate choice for fingerprint-based similarity calculations?\",\"url\":\"https://link.springer.com/article/10.1186/s13321-015-0069-3\"},{\"@type\":\"CreativeWork\",\"name\":\"6.2: Similarity Coefficients - Chemistry LibreTexts\",\"url\":\"https://chem.libretexts.org/Courses/Intercollegiate_Courses/Cheminformatics/06:_Molecular_Similarity/6.02:_Similarity_Coefficients\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux API docs\",\"url\":\"https://mossflux.com/docs/api\"},{\"@type\":\"CreativeWork\",\"name\":\"Anatomy of High-Performance 2D Similarity Calculations\",\"url\":\"https://www-cs.stanford.edu/people/ihaque/papers/2dtanimoto.pdf\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux design documentation\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux · exact similarity search at billions of molecules per second\",\"url\":\"https://mossflux.com\"}],\"dateModified\":\"2026-12-26\",\"datePublished\":\"2026-12-26\",\"description\":\"Tanimoto vs Dice coefficient: both rank compounds in the same order, and D = 2T/(1 + T). Learn to convert a cutoff by hand: Tanimoto 0.85 is Dice 0.919.\",\"headline\":\"Tanimoto vs dice coefficient: Convert a cutoff\",\"image\":\"https://api.birchseek.com/m/G_98kgtvU-0naZ3ccfnQrPU4pRaCAb7f.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/tanimoto-vs-dice-coefficient#webpage\"},\"keywords\":[\"tanimoto vs dice coefficient\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/tanimoto-vs-dice-coefficient#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q54152347\"},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q5645805\"},{\"@id\":\"https://www.wikidata.org/wiki/Q126094665\"},{\"@id\":\"https://www.wikidata.org/wiki/Q6120337\"},{\"@id\":\"https://www.wikidata.org/wiki/Q41506\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":2673},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]},{\"@type\":\"Thing\",\"description\":\"type of molecular fingerprint\",\"name\":\"extended-connectivity fingerprint\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q126094665\"]},{\"@type\":\"Thing\",\"description\":\"oxoacid having the structure RC(=O)OH, used as a suffix in systematic name formation to denote the –C(=O)OH group including its carbon atom\",\"name\":\"Carboxylic acid\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Carboxylic_acid\",\"https://www.wikidata.org/wiki/Q134856\",\"https://www.google.com/search?kgmid=/m/01ts1\"]},{\"@type\":\"Thing\",\"description\":\"data structure for database query optimization at the expense of write and storage to maintain the index structure\",\"name\":\"Database index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Database_index\",\"https://www.wikidata.org/wiki/Q580427\",\"https://www.google.com/search?kgmid=/m/05q990\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - tanimoto coefficient
  - dice coefficient
  - chemical similarity
  - molecular fingerprints
  - similarity cutoff
  - cheminformatics
title: "Tanimoto vs dice coefficient: Convert a cutoff"
---

**Tanimoto and Dice rank every pair of compounds identically, so the tanimoto vs dice coefficient choice changes only the scale: D = 2T / (1 + T), and inversely T = D / (2 - D). Because each is a strictly increasing function of the other, the order of hits never changes. A cutoff under one coefficient is a different number under the other, so it must be converted before you reuse it.**

A paper filters its hits at a Tanimoto cutoff, while the tool on your desk reports Dice and may use a different fingerprint. Before you reuse the paper's number, you'll need to know whether the two scores compare at all.

After reading, you can write both formulas from bit counts, convert a cutoff by hand, and run a cutoff written for one coefficient on an engine that implements only the other.

> **Key Takeaways**
> - Dice is never below Tanimoto: Tanimoto 0.85 converts to Dice 34/37 (about 0.919), and Dice 0.85 to Tanimoto 17/23 (about 0.739).
> - Convert cutoffs as exact fractions, because a rounded 0.919 can misplace a boundary pair.
> - Scores from different fingerprints don't compare, so name the fingerprint beside any cutoff.
> - [mossflux searches by Tanimoto only](https://github.com/loruorg/mossflux), so a Dice cutoff is converted to Tanimoto first.

## Tanimoto vs Dice coefficient: how do the formulas differ?

Tanimoto and Dice use the same three counts, a = |A|, b = |B| and c = |A∩B|, and differ only in how they weigh the shared bits c.

![Illustration for Tanimoto vs Dice coefficient: how do the formulas differ?](/blog/tanimoto-vs-dice-coefficient/image-1-3dd01138e327.webp)

| | Tanimoto | Dice |
| --- | --- | --- |
| From sets | \|A∩B\| / (\|A\| + \|B\| - \|A∩B\|) | 2\|A∩B\| / (\|A\| + \|B\|) |
| In counts | c / (a + b - c) | 2c / (a + b) |
| Other names | Jaccard index on bits | Hodgkin index |
| Shared bits count | Once, in the union | Twice |
| Toy pair below | 0.667 | 0.8 |

On bit vectors the Tanimoto coefficient is the Jaccard index. The LibreTexts page on similarity coefficients, quoted in our [Jaccard vs Tanimoto explainer](https://chem.libretexts.org/Courses/Intercollegiate_Courses/Cheminformatics/06:_Molecular_Similarity/6.02:_Similarity_Coefficients), lists "Tanimoto (Jaccard) coefficient 0 1 Dice coefficient (Hodgkin index) 0 1", so both run from 0 to 1.

Tanimoto divides by the union of set bits, so each bit counts once. Use it when you compare against published numbers. [Bajusz, Rácz and Héberger (2015)](https://link.springer.com/article/10.1186/s13321-015-0069-3) devote a paper to the question in its title: "Why is Tanimoto index an appropriate choice for fingerprint-based similarity calculations?"

Dice counts the shared bits twice, so it reads higher on the same pair: D = 2T / (1 + T), never below T. Use it to reproduce a tool that already reports Dice, or when shared bits should carry double weight.

### Hand-checkable example

These are toy bits, not real fingerprints of any compound. A = `10110110` has a = 5 set bits. B = `10100111` has b = 5. They share set bits at positions 1, 3, 6 and 7, so c = 4.

- Tanimoto = 4 / (5 + 5 - 4) = 4/6 = 0.667
- Dice = 2 × 4 / (5 + 5) = 8/10 = 0.8
- Check: 2(2/3) / (1 + 2/3) = (4/3) / (5/3) = 0.8

## Tanimoto vs Dice coefficient: why is the ranking the same?

Tanimoto and Dice rank compounds in the same order because Dice equals 2T / (1 + T), a strictly increasing function of the Tanimoto score T on the range 0 to 1. If one pair scores higher than another under Tanimoto, it scores higher under Dice. Only the score values differ.

It's three lines of algebra. Write T = c / (a + b - c) and D = 2c / (a + b), where a and b are the two bit counts and c is the shared count.

```text
T = c / (a + b - c)   =>   a + b = c (1 + T) / T
D = 2c / (a + b)      =>   D = 2c * T / (c (1 + T)) = 2T / (1 + T)
inverse:                   T = D / (2 - D)
```

The derivative is dD/dT = 2 / (1 + T)^2, which is positive everywhere on 0 to 1, so the map never turns back. It fixes both ends: T = 0 gives D = 0, and T = 1 gives D = 1.

In between, D - T = T(1 - T) / (1 + T), which is never negative. Dice is therefore never below Tanimoto.

A strictly increasing map also keeps equal scores equal. Two pairs tied under Tanimoto are tied under Dice, and the top k of a kNN list contains the same pairs under both.

The argument stops at cosine, c / sqrt(ab), because that score uses a and b separately and not only through T. Take pair X with a = 2, b = 8, c = 2 and pair Y with a = 5, b = 5, c = 2. Both have T = 0.25 and D = 0.4.

Cosine gives 0.5 for X and 0.4 for Y, so it separates pairs that Tanimoto and Dice treat as equal. Cosine isn't a function of T, so its ranking needs its own check against the other two.

## Tanimoto vs Dice coefficient: what does a 0.85 cutoff become?

A Tanimoto cutoff of 0.85 becomes a Dice cutoff of 0.919, and a Dice cutoff of 0.85 becomes a Tanimoto cutoff of 0.739. The arithmetic uses D = 2T / (1 + T) and its inverse T = D / (2 - D):

- Tanimoto 0.85 to Dice: 2(0.85) / 1.85 = 1.7 / 1.85 = 0.919.
- Dice 0.85 to Tanimoto: 0.85 / (2 - 0.85) = 0.85 / 1.15 = 0.739.

A kNN query doesn't change with the switch, but a threshold query does. Reuse a Tanimoto number as a Dice cutoff and the hit set grows. Reuse a Dice number as a Tanimoto cutoff and it shrinks.

### Worked example with bit counts

Take two fingerprints with 19 and 18 set bits that share 17. Tanimoto is 17 / (19 + 18 - 17) = 17/20 = 0.85. Dice is 2(17) / (19 + 18) = 34/37 = 0.919.

Now take two fingerprints with 20 set bits each that also share 17. Dice is 34/40 = 0.85, but Tanimoto is 17 / (20 + 20 - 17) = 17/23 = 0.739. Each pair sits exactly on the cutoff for one coefficient and well away from it for the other.

### Conversion table to copy

| Tanimoto | Dice |
| --- | --- |
| 0.5 | 0.667 |
| 0.7 | 0.824 |
| 0.85 | 0.919 |
| 0.9 | 0.947 |

| Dice | Tanimoto |
| --- | --- |
| 0.8 | 0.667 |
| 0.85 | 0.739 |

### Before you reuse a cutoff

Don't paste a threshold from a paper until you've checked which coefficient your tool computes. If the tool reports only Tanimoto, convert a Dice cutoff first. The converted threshold selects the same pairs a Dice search would.

At the boundary, compare integer counts instead of rounded decimals. For the first pair, Tanimoto >= 17/20 becomes 20c >= 17(a + b - c), which gives 340 >= 340 and passes.

A rounded 0.919 can land on either side of 34/37, depending on how it was typed.

## Does a similarity score mean the same thing on every fingerprint?

A similarity score depends on the fingerprint, because the coefficient only counts bits and each fingerprint sets different bits for the same pair of molecules.

A score of 0.7 on MACCS keys and the same 0.7 on an ECFP-style hashed fingerprint count overlaps between different kinds of features. They don't describe the same degree of similarity, so a cutoff belongs to a pair: the coefficient plus the fingerprint.

Width and radius shift the counts too. Folding a fingerprint to fewer bits makes unrelated features land on the same bit.

A threshold copied from a paper is usable only with the paper's fingerprint and coefficient. For a cutoff of your own, measure it on your fingerprint; our guide to [picking a Tanimoto cutoff for similar compounds](https://mossflux.com/blog/tanimoto-cutoff-similar-compounds) gives the steps.

When you report a result, state five things:

- the coefficient (Tanimoto or Dice)
- the fingerprint type, with its width and radius
- the toolkit that generated the bits
- the exact threshold, written as a fraction if it came from a conversion
- whether the comparison was `>=` or `>`

The toolkit matters because the same recipe can produce different bits in different software. The [mossflux API docs](https://mossflux.com/docs/api) say its server computes its own 2048-bit ECFP4-style fingerprints, and "These bits are mossflux's own and do not match RDKit or other toolkits."

A score from the mossflux server and a score from RDKit are therefore not interchangeable, even when both are labelled Tanimoto on 2048 bits.

## What does each coefficient cost in an exact search?

Tanimoto and Dice cost the same per row in an exact search, because the coefficient changes only the popcount range that the bound lets you skip.

Sort the database by popcount. Let the query have `a` set bits, a row have `b`, and let `c` be the shared bits, with `b <= a`. Since `c <= b` and Tanimoto `T = c / (a + b - c)` grows with `c`, the best a row can do is `T <= b / a`.

A row can reach threshold `t` only if `b >= t*a`. By symmetry, rows with `b > a` need `b <= a/t`. Every row outside that window is skipped unread.

Dice follows the same steps. `D = 2c / (a + b)` is at most `2b / (a + b)`, and solving `2b / (a + b) >= D` gives `b >= a*D / (2 - D)`. Substitute `T = D / (2 - D)` and you get the Tanimoto range at the converted threshold.

The upper limit is `a*(2 - D) / D`. With `a = 40`, a Dice threshold of 2/3 equals a Tanimoto threshold of 1/2, and both keep rows with `b` from 20 to 80.

Inside the window, each row costs one AND-popcount for `c` plus the two stored popcounts. Haque, Pande and Walters study this cost in ["Anatomy of High-Performance 2D Similarity Calculations"](https://www-cs.stanford.edu/people/ihaque/papers/2dtanimoto.pdf). Our article on the [popcount Tanimoto speedup](https://mossflux.com/blog/popcount-tanimoto-speedup) covers the hardware side of that step.

A prune must never reject a true hit, because a rejected row is never seen again. A float product such as `t*a` can land just above or just below an integer, and a bound that lands the wrong way drops a real hit.

The [mossflux design documentation](https://mossflux.com/docs/design) covers both safeguards. mossflux uses a rational bound rounded down, so rounding can only keep an extra row for the exact score check.

Measured speeds, with their machines and conditions, are in the [mossflux benchmark tables](https://mossflux.com/docs/benchmarks).

## How do you run a cutoff written for the other score on an exact engine?

You run a Dice cutoff on a Tanimoto-only engine by converting it to the equivalent Tanimoto threshold, which returns the same rows a Dice query would. The [mossflux README](https://github.com/loruorg/mossflux) says mossflux implements Tanimoto only and does not expose a Dice mode, so the conversion happens before the request.

1. Write the Dice cutoff as an exact fraction D = p/q. A cutoff of 0.9 becomes 9/10. Don't start from a rounded decimal.
2. Convert it with T = p/(2q-p). For 9/10 this gives 9/(20-9) = 9/11.
3. Send `POST /v1/similarity` with `smiles`, `threshold` and `db`. Write the threshold at or just below 9/11, such as 0.8181. Rounding down only admits extra rows, which you drop by checking counts against 9/11. Rounding up can lose true hits.
4. Convert returned scores back with D = 2T/(1+T) if you need Dice values in your output.

```json
{"smiles": "CC(=O)Oc1ccccc1C(=O)O", "threshold": 0.8181, "db": "chembl"}
```

The query is aspirin. The `db` value is the name you gave with `--db NAME=PATH` when you started `mossflux serve`.

A pair with a = 10, b = 10 and c = 9 shows why rounding direction matters. Its Dice score is 18/20 = 0.9 exactly, and its Tanimoto score is 9/(20-9) = 9/11 exactly.

Pass 0.8182 and the pair is lost, because 0.8182 is above 9/11 (0.81818...).

### What stays exact at the cutoff

In the tanimoto vs dice coefficient conversion, a threshold at or below the converted value can't drop a pair that meets the Dice cutoff.

For kNN, the conversion strictly increases, so pairs tied under Tanimoto stay tied under Dice and the order matches.

A score of 1.0 means equal bits, not the same compound (see [does a Tanimoto 1.0 mean the same compound](https://mossflux.com/blog/tanimoto-same-compound)).

[Try the demo](https://mossflux.com/#demo) to run a first query.

## Tanimoto or Dice coefficient: which should you report?

In the tanimoto vs dice coefficient choice, either works for ranking. A reused cutoff, though, must carry its original coefficient and fingerprint.

1. Ranking nearest neighbours: either one works. Both coefficients put the compounds in the same order, so the top k list is identical and only the printed scores differ.
2. Reusing a literature cutoff: use that paper's coefficient and its fingerprint. If only the coefficient differs, convert the cutoff with the formulas above. A different fingerprint rules out any conversion.
3. Building an exact search service: pick one coefficient and store it next to every threshold. When a user supplies the other coefficient, convert on input and keep the converted value as an exact fraction, so a hit at the boundary is never lost to rounding.
4. Comparing across toolkits: compare hit sets instead of scores. Two toolkits can build different bits for the same molecule, so the same coefficient still gives different numbers.
5. Choosing your own cutoff: measure it on your fingerprint and your data instead of copying a number. Our [guide to Tanimoto threshold selection](https://mossflux.com/blog/tanimoto-threshold-selection) walks through the steps.

## Frequently asked questions

### Is the Tanimoto coefficient the same as the Jaccard index?

The Tanimoto coefficient is the Jaccard index when you apply it to sets or binary fingerprints. [Chemistry LibreTexts](https://chem.libretexts.org/Courses/Intercollegiate_Courses/Cheminformatics/06:_Molecular_Similarity/6.02:_Similarity_Coefficients) lists them as one metric, the "Tanimoto (Jaccard) coefficient". Both count the shared set bits and divide by the bits set in either fingerprint, |A∩B| / |A∪B|. Our [Jaccard vs Tanimoto article](https://mossflux.com/blog/jaccard-tanimoto-coefficient) compares the two names in more detail.

### Does the Dice coefficient have other names?

Chemistry LibreTexts lists the Dice coefficient as the "Hodgkin index" in its table of similarity coefficients. The same table gives Tanimoto the alternative name Jaccard and gives the cosine coefficient the name Carbo index. Search for either name when a paper reports a similarity score and you need to know which formula produced it.

### Do I need a different fingerprint to use Dice instead of Tanimoto?

You can keep the fingerprint you already have, because both coefficients read the same bit vectors: the bits set in each molecule and the bits they share. Only the formula that combines those counts changes. The choice of fingerprint, such as MACCS keys or ECFP, is a separate decision from the choice of coefficient.

## Convert your cutoff, then run it on your library

Start with one cutoff you already use. Write it as an exact fraction p/q, convert it, and keep the converted value as a fraction for checking boundary pairs by their counts.

Then test the converted cutoff on your own fingerprint. Run the threshold search, run a brute-force scan that computes Dice directly with the original cutoff, and diff the two hit sets. They should match row for row.

[mossflux](https://mossflux.com) is exact, Tanimoto only, free and open source. Install the CLI from source:

```sh
RUSTFLAGS="-C target-cpu=native" cargo install --git https://github.com/loruorg/mossflux mossflux-cli
```

[Run it on your library](https://mossflux.com/#get).

## Sources

[mossflux repository README](https://github.com/loruorg/mossflux) · [6.2: Similarity Coefficients - Chemistry LibreTexts](https://chem.libretexts.org/Courses/Intercollegiate_Courses/Cheminformatics/06:_Molecular_Similarity/6.02:_Similarity_Coefficients) · [Why is Tanimoto index an appropriate choice for…](https://link.springer.com/article/10.1186/s13321-015-0069-3) · [mossflux API docs](https://mossflux.com/docs/api) · [Anatomy of High-Performance 2D Similarity Calculations](https://www-cs.stanford.edu/people/ihaque/papers/2dtanimoto.pdf) · [mossflux design documentation](https://mossflux.com/docs/design) · [mossflux · exact similarity search at billions of molecules…](https://mossflux.com)

Facts checked on 23 December 2026 against 7 sources.
