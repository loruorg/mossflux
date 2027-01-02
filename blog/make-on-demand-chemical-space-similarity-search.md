---
description: Is make-on-demand chemical space similarity search exact? Hits must match a full scan of the export. Compare hit IDs with catalogue results to check coverage.
faq:
  - answer: If a SMARTS search times out, expect a deadline error from mossflux rather than a partial list of matches. Mark the request as failed and leave the hit count unset. Record zero only when a completed search reports no matches for the required motif.
    question: Will a SMARTS search return partial matches if it times out?
  - answer: "Give each supplier's SMILES file its own database name. For two local exports, try mossflux serve --db north=north.smi --db south=south.smi. Use GET /v1/databases to check that both names appear. To search the first supplier's export, set db to north in your request."
    question: "Can I keep different suppliers' exports in separate databases?"
  - answer: Try Tversky with beta set below alpha. Check that a missing query bit carries a larger penalty than an extra target bit. Treat the weighting as a ranking preference and check any required substructure separately with SMARTS before accepting a hit.
    question: "Can I favour compounds that retain more of the query's features?"
image: /blog/make-on-demand-chemical-space-similarity-search/featured-69bb8b0a0231.webp
image_alt: Illustration for Search make-on-demand space for similar chemicals
publishDate: "2027-01-02"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/make-on-demand-chemical-space-similarity-search#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q906396\",\"@type\":\"Thing\",\"description\":\"property space of all possible molecules/compounds within given boundary conditions\",\"name\":\"Chemical space\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_space\",\"https://www.wikidata.org/wiki/Q906396\",\"https://www.google.com/search?kgmid=/m/059rk4\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q17126276\",\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]}],\"datePublished\":\"2027-01-02\",\"description\":\"Is make-on-demand chemical space similarity search exact? Hits must match a full scan of the export. Compare hit IDs with catalogue results to check coverage.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mossflux returns a deadline error instead of a partial match list when a SMARTS search times out. Mark the request as failed and leave the hit count unset. Record zero only when a completed search finds no matches for the required motif.\"},\"name\":\"Will a SMARTS search return partial matches if it times out?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Give each supplier’s SMILES file its own database name. For two local exports, you could name the databases north and south. Check that the server lists both, then specify north to search only that supplier’s export.\"},\"name\":\"Can I keep different suppliers' exports in separate databases?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Set beta below alpha in a Tversky search. A missing query bit then carries a larger penalty than an extra target bit. Check any required substructure separately with SMARTS before accepting a hit.\"},\"name\":\"Can I favour compounds that retain more of the query's features?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1539893\",\"@type\":\"Thing\",\"description\":\"abstract description of molecular features that are necessary for molecular recognition of a ligand by a biological macromolecule\",\"name\":\"Pharmacophore\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Pharmacophore\",\"https://www.wikidata.org/wiki/Q1539893\",\"https://www.google.com/search?kgmid=/m/04421z\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q273499\",\"@type\":\"Thing\",\"description\":\"technique in chemistry\",\"name\":\"Chemical synthesis\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_synthesis\",\"https://www.wikidata.org/wiki/Q273499\",\"https://www.google.com/search?kgmid=/m/0lm33\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q130850909\",\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q899050\",\"@type\":\"Thing\",\"description\":\"hypothetical unit in retrosynthetic analysis\",\"name\":\"Synthon\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Synthon\",\"https://www.wikidata.org/wiki/Q899050\",\"https://www.google.com/search?kgmid=/m/05wggg\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q485014\",\"@type\":\"Thing\",\"description\":\"compound having a structure similar to that of another compound, but differing from it in respect to a certain component\",\"name\":\"Structural analog\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Structural_analog\",\"https://www.wikidata.org/wiki/Q485014\",\"https://www.google.com/search?kgmid=/m/08qng4\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\",\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]}],\"name\":\"Search make-on-demand space for similar chemicals\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/0D6nnanLPunE8Fq7LkNwaaxUpAsLC5KX.webp\"},\"url\":\"https://mossflux.com/blog/make-on-demand-chemical-space-similarity-search\"},{\"@id\":\"https://mossflux.com/blog/make-on-demand-chemical-space-similarity-search#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q906396\"},{\"@id\":\"https://www.wikidata.org/wiki/Q17126276\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Enamine REAL Space\",\"url\":\"https://enamine.net/compound-collections/real-compounds/real-space-navigator\"},{\"@type\":\"CreativeWork\",\"name\":\"Exact similarity search guarantee: How to verify\",\"url\":\"https://mossflux.com/blog/exact-similarity-search-guarantee\"},{\"@type\":\"CreativeWork\",\"name\":\"Ultra-Large Combinatorial Make-On-Demand Spaces | Alipheron\",\"url\":\"https://www.alipheron.com/spaces/\"},{\"@type\":\"CreativeWork\",\"name\":\"Tanimoto vs cosine similarity for fingerprints\",\"url\":\"https://mossflux.com/blog/tanimoto-cosine-similarity\"},{\"@type\":\"CreativeWork\",\"name\":\"Call a REST API for compound similarity search\",\"url\":\"https://mossflux.com/blog/rest-api-compound-similarity-search\"},{\"@type\":\"CreativeWork\",\"name\":\"infiniSee • Chemical Space Navigation Platform - BioSolveIT\",\"url\":\"https://www.biosolveit.de/products/infinisee/\"},{\"@type\":\"CreativeWork\",\"name\":\"Scaffold‐Based Libraries Versus Make‐on‐Demand Space: A Comparative Assessment of Chemical Content\",\"url\":\"https://pmc.ncbi.nlm.nih.gov/articles/PMC12711158/\"},{\"@type\":\"CreativeWork\",\"name\":\"Similarity search deployment guide: Sizing RAM\",\"url\":\"https://mossflux.com/blog/similarity-search-deployment-guide\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux API reference\",\"url\":\"https://mossflux.com/docs/api\"}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2027-01-02\",\"description\":\"Is make-on-demand chemical space similarity search exact? Hits must match a full scan of the export. Compare hit IDs with catalogue results to check coverage.\",\"headline\":\"Search make-on-demand space for similar chemicals\",\"image\":\"https://api.birchseek.com/m/0D6nnanLPunE8Fq7LkNwaaxUpAsLC5KX.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/make-on-demand-chemical-space-similarity-search#webpage\"},\"keywords\":[\"make-on-demand chemical space similarity search\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/make-on-demand-chemical-space-similarity-search#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1539893\"},{\"@id\":\"https://www.wikidata.org/wiki/Q273499\"},{\"@id\":\"https://www.wikidata.org/wiki/Q130850909\"},{\"@id\":\"https://www.wikidata.org/wiki/Q899050\"},{\"@id\":\"https://www.wikidata.org/wiki/Q485014\"},{\"@id\":\"https://www.wikidata.org/wiki/Q466769\"}],\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":2083},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"conventional distance in mathematics and physics\",\"name\":\"Euclidean distance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Euclidean_distance\",\"https://www.wikidata.org/wiki/Q847073\",\"https://www.google.com/search?kgmid=/m/0f3f9\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"type of molecular fingerprint\",\"name\":\"extended-connectivity fingerprint\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q126094665\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"academic discipline in cheminformatics\",\"name\":\"Virtual screening\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Virtual_screening\",\"https://www.wikidata.org/wiki/Q4112105\",\"https://www.google.com/search?kgmid=/m/025tl5f\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - chemical space
  - similarity search
  - tanimoto
  - molecular fingerprints
  - smarts
title: Search make-on-demand space for similar chemicals
---

**For make-on-demand chemical space similarity search, [mossflux defines exactness](https://mossflux.com/blog/exact-similarity-search-guarantee) as returning the same qualifying rows as a brute-force scan of the candidate export. You can enumerate [Enamine REAL Space](https://enamine.net/compound-collections/real-compounds/real-space-navigator) product by product or define it by the synthon combinations its synthesis protocols permit. Verify full coverage separately: every qualifying product from a catalogue-wide scan must appear in the export.**

Keep the supplier’s file, your query and the cutoff, even if you get no hits. Can't find an analogue? Look up its supplier ID in the file you searched.

> **Key Takeaways**
> - Run [`mossflux search`](https://mossflux.com/docs/cli) with and without `--limit 10`.
> - Apply a mandatory SMARTS filter before selecting the `k` nearest neighbours.
> - Record which generator produced your 2,048-bit ECFP4-style fingerprints, even when both engines use the same fingerprint label.
> - Keep the total match count separate from the number of hits on a page.

## Which products does exact similarity search cover in make-on-demand chemical space?

In make-on-demand chemical space similarity search, [mossflux’s threshold rule](https://mossflux.com/docs/design) includes every product row whose Tanimoto score meets or exceeds the cutoff `t`.

![Illustration for Which products does exact similarity search cover in make-on-demand chemical space?](/blog/make-on-demand-chemical-space-similarity-search/image-1-00c93822f605.webp)

According to [Alipheron’s description of combinatorial spaces](https://www.alipheron.com/spaces/), a reaction can join two or three reactants. The compatible reactant combinations determine which products are possible.

To model one [REAL Space snapshot](https://enamine.net/compound-collections/real-compounds/real-space-navigator), record the synthons (building-block fragments) each allowed reaction accepts. Preserve the stable source ID of every product row.

Fix the query `q`, structure preparation and fingerprint definition. For a collection `S`, write the set of qualifying rows as `H(S) = {r ∈ S : T(q,r) ≥ t}`, where `T(q,r)` is the Tanimoto score for product row `r`.

For [mossflux’s index correctness check](https://mossflux.com/blog/brute-force-indexed-similarity-search), compute `H(S)` with a brute-force scan. The sets of hit IDs must match in both directions. Don't just compare the totals.

| Where does the row ID appear? | What to check next |
| --- | --- |
| Scan results only | Have you fetched every page of indexed hits? |
| Indexed results only | Did the scan use the same file, query and cutoff? |
| Neither list | Is the row in the export? If it is, score it on its own. |

BitBound pruning uses the number of set bits in a fingerprint, its popcount. Let `a` and `b` be the positive query and target popcounts and `c` the number of shared bits. The [mossflux Tanimoto formula](https://mossflux.com/blog/tanimoto-cosine-similarity) is `c/(a+b-c)`.

The fingerprints can't share more than `min(a,b)` bits. At that limit, the denominator is `max(a,b)`. So the score can't exceed `min(a,b)/max(a,b)`.

If you round `t` for pruning, round down. Skip a row only if its upper bound falls below that cutoff. Test the remaining rows against the original `t`.

Try the query `11100000` against the target `11110000` at `t = 0.75`.

- **Count the bits.** The query has `a = 3` set bits and the target has `b = 4`.
- **Test the bound.** Divide the smaller count by the larger. The result is `3/4`, right at the cutoff. Don't prune this row.
- **Check the score.** The target shares all the query’s set bits, so `c = 3`. The score equals the bound.

The linear scan and inverted bitmap index must both keep the row.

## Should you use Tanimoto, fuzzy pharmacophore similarity or SMARTS?

Use [Tanimoto similarity](https://mossflux.com/blog/tanimoto-cosine-similarity) to rank analogues by fingerprint overlap, fuzzy pharmacophore similarity to compare features across scaffolds and SMARTS to require specific connectivity.

| Your goal | Search criterion | What qualifies as a hit | What the hit doesn't establish |
| --- | --- | --- | --- |
| Rank analogues | Binary fingerprint Tanimoto | A place among the `k` nearest neighbours | Presence of a required motif |
| Change scaffolds | Fuzzy pharmacophore similarity | A similar arrangement of molecular features | Identical connectivity |
| Retain a motif | SMARTS substructure search | The specified atoms and bonds in the required arrangement | High fingerprint similarity |

[BioSolveIT’s infiniSee](https://www.biosolveit.de/products/infinisee/) retrieves molecules from chemical spaces by similarity. To compare results for a single query, assess Analog Hunter (SpaceLight) candidates by their fingerprint overlap with the query.

For Scaffold Hopper (FTrees), check whether donors and acceptors retain a similar arrangement across different cores. With Motif Matcher (SpaceMACS), identify the largest substructure each candidate shares with the query.

For analogues of `CCCS(=O)(=O)N`, require the [sulfonamide SMARTS pattern](https://mossflux.com/blog/substructure-search-sulfonamide-smarts) `S(=O)(=O)N`. Assume an unrestricted search ranks `CCCS(=O)(=O)C` first and `CS(=O)(=O)N` second.

For this make-on-demand chemical space similarity search, try each order with `k = 1`:

| Order | What you check | Result in this example |
| --- | --- | --- |
| Rank, then filter | Test only the top candidate. It shares `CCCS(=O)(=O)` but lacks the required `S-N` bond. | You get no hits. You haven't tested the next candidate. |
| Filter, then rank | Test every row with SMARTS. Rank only the rows that pass. | The next candidate in the original ranking becomes your top match. |

Build a separate database `M` from all rows that match the SMARTS pattern. In the [mossflux REST similarity request](https://mossflux.com/blog/rest-api-compound-similarity-search), supply the query SMILES, set `db` to `M` and request `k = 1`. The first hit is now `CS(=O)(=O)N`.

## What makes a Tanimoto score reproducible across search engines?

To reproduce a Tanimoto score across engines, use the same prepared structures and generate identical fingerprints for both the query and the target.

Before you load the files, decide how you'll handle salts, tautomers and stereochemistry. Record those rules alongside the inputs:

- **Query:** Keep the original structure and the version you searched.
- **Targets:** Link each prepared structure to the row it came from.
- **Exceptions:** If you skipped a row or changed a rule, note which row and why.

To repeat a make-on-demand chemical space similarity search, record which fingerprint generator you used. Save its version, settings and original bit width. If you folded the fingerprints, note the rule and final width too. Include the metric: [mossflux’s comparison of Tanimoto and cosine](https://mossflux.com/blog/tanimoto-cosine-similarity) shows that cosine scores the same pair of non-empty binary fingerprints at least as high as Tanimoto.

To compare [mossflux and RDKit](https://mossflux.com/compare/rdkit), use 2,048-bit ECFP4-style fingerprints for one enumerated collection. For `mossflux search`, generate the FPS file and compatible query bits with identical RDKit settings.

Give the local server the same prepared products in a SMILES file:

```sh
mossflux serve --db candidates=products.smi
```

Treat the server as a separate fingerprint generator. Don't assume the bits match just because the labels and widths do. Compare the server’s set bits with RDKit’s for the query, then for the target.

For Tanimoto, `score == 1.0` means `c` equals `a+b-c`, so both fingerprints set the same bits. Fold `1000` and `0010` by overlaying each fingerprint’s halves and keeping every set bit. Both become `10`.

Bui and colleagues [compared the chemical content](https://pmc.ncbi.nlm.nih.gov/articles/PMC12711158/) of scaffold-based libraries and make-on-demand space. To test strict overlap in your own collection, hold the scaffold fixed and change one side chain (R-group) from methyl to ethyl.

Count only whole-structure matches under the [mossflux API rules](https://mossflux.com/docs/api) for `POST /v1/exact`. Check isotopes and stereochemistry independently if required.

## How do threshold search, kNN and pagination change the hit list?

Use threshold search to get every row at or above the cutoff. Want just the `k` nearest rows? Use kNN. Pagination controls which part of either list you see.

The [mossflux REST guide](https://mossflux.com/blog/rest-api-compound-similarity-search) specifies a query SMILES, a database name and either a Tanimoto threshold or `k` for `POST /v1/similarity`.

If you’ve configured a local database named `candidates`, try this aspirin query:

```json
{"db":"candidates","smiles":"CC(=O)Oc1ccccc1C(=O)O","threshold":0.85,"limit":10,"offset":0}
```

With `threshold` set to `0.85`, [mossflux’s threshold check](https://mossflux.com/docs/design) includes a score of `17/20` because it equals the cutoff.

Change `offset` from `0` to `10` to skip the first page.

For a separate kNN request, replace `"threshold":0.85` with `"k":25` and omit `limit` and `offset`. Request 25 neighbours even if your client displays 10 hits per page.

To check [exact kNN ranking](https://mossflux.com/blog/exact-knn-similarity-ranking), sort the [Tanimoto scores](https://mossflux.com/blog/tanimoto-cosine-similarity) as exact fractions from highest to lowest before rounding.

For a tie at rank `k`, the [mossflux correctness rules](https://mossflux.com/docs/correctness) favour the lower target popcount. If the popcounts match, choose the earlier row.

When you audit a make-on-demand chemical space similarity search, check which `offset` values the API allows. Don't compare hit lists until you've fetched every page.

[Try the demo](https://mossflux.com/#demo) with the aspirin SMILES alone and confirm that you’re searching ChEMBL 37.

## How do you size a server for make-on-demand chemical space similarity search?

Count the rows in the SMILES files you'll serve. Base your RAM budget on those rows, not the full virtual catalogue.

Restart the server with the files you'll use in production. Time how long it takes to become ready for queries. The [mossflux deployment guide](https://mossflux.com/blog/similarity-search-deployment-guide) recommends withholding traffic until `/ready` succeeds.

| Quantity | Capacity check |
| --- | --- |
| Virtual catalogue size | Enamine defines [REAL Space](https://enamine.net/compound-collections/real-compounds/real-space-navigator) through synthesis protocols applied to reagents and building blocks. |
| Enumerated rows | Compare the number of rows ingested from each file with its product count. |
| Index memory | For a local ChEMBL 37 run, record index size alongside the loaded row count, hardware and background load. For overall RAM, mossflux recommends about 2.5 KB per molecule. |
| Fingerprint search throughput | Measure rows searched per second on precomputed fingerprints. Record the dataset, fingerprint width, threshold, processor, instruction set, thread count and number of trials. |

Run each check with the files you'll serve:

- **Query on its own:** Run a search with no other searches active. Record the time and save the hit IDs.
- **Query under load:** Repeat the search while other queries run. Measure any wait for a slot separately from the search time. Did you get the same hits?
- **Broad query:** Run it on its own. Record how many rows you asked for and how many came back. Check the page settings before you investigate a possible hit limit.

## Frequently asked questions

Use the [mossflux API reference](https://mossflux.com/docs/api) to check SMARTS deadlines, select a supplier’s database and set Tversky weights.

### Will a SMARTS search return partial matches if it times out?

mossflux returns a deadline error instead of a partial match list when a SMARTS search times out. Mark the request as failed and leave the hit count unset. Record zero only when a completed search finds no matches for the required motif.

### Can I keep different suppliers' exports in separate databases?

Give each supplier’s SMILES file its own database name. For two local exports, you could name the databases north and south. Check that the server lists both, then specify north to search only that supplier’s export.

### Can I favour compounds that retain more of the query's features?

Set beta below alpha in a Tversky search. A missing query bit then carries a larger penalty than an extra target bit. Check any required substructure separately with SMARTS before accepting a hit.

## What should you send the supplier after a make-on-demand chemical space similarity search?

Send the structure and the supplier’s own IDs. To find them, keep a lookup table, or crosswalk, that links each local hit to its export row.

| When | Fields to record | Check |
| --- | --- | --- |
| Before import | `source_snapshot`, `supplier`, `supplier_record` and `export_row` | Can you find the product in the original file? |
| On import | `db` and `id` for each `export_row` | Can you trace the local hit back to the right supplier and snapshot? |

If two records describe the same structure, retain both sets of supplier identifiers. Keep the original product ID whenever the supplier provides one.

For each hit, retrieve the local molecule with [mossflux’s molecule endpoint](https://mossflux.com/docs/api), `GET /v1/databases/{db}/molecules/{id}`. Look up `db` and `id` in the crosswalk to find the corresponding supplier record.

Use [Alipheron’s Compound Ordering Information](https://www.alipheron.com/spaces/) to select the result-file fields for the synthesis enquiry. Give the chemist the reaction ID and every reactant ID under their original column headings.

Attach a short search record to the hit list:

- **Scope:** Identify the collection snapshot and say which products the export covered.
- **Inputs:** Include the query as submitted and as searched, along with the fingerprint definition.
- **Selection:** State the threshold or `k` and how you broke ties. If you used a motif filter, say whether you applied it before or after ranking.

[Run it on your library](https://mossflux.com/#get)

## Sources

[Exact similarity search guarantee: How to verify](https://mossflux.com/blog/exact-similarity-search-guarantee) · [Enamine REAL Space](https://enamine.net/compound-collections/real-compounds/real-space-navigator) · [Ultra-Large Combinatorial Make-On-Demand Spaces | Alipheron](https://www.alipheron.com/spaces/) · [Tanimoto vs cosine similarity for fingerprints](https://mossflux.com/blog/tanimoto-cosine-similarity) · [infiniSee • Chemical Space Navigation Platform - BioSolveIT](https://www.biosolveit.de/products/infinisee/) · [Scaffold‐Based Libraries Versus Make‐on‐Demand Space: A…](https://pmc.ncbi.nlm.nih.gov/articles/PMC12711158/) · [Call a REST API for compound similarity search](https://mossflux.com/blog/rest-api-compound-similarity-search) · [Similarity search deployment guide: Sizing RAM](https://mossflux.com/blog/similarity-search-deployment-guide). Every other source is linked where the article cites it.

Facts checked on 30 December 2026 against 9 sources.
