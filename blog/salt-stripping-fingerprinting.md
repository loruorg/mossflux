---
description: Salt stripping before fingerprinting keeps a single parent per record so every salt form scores alike. Learn the RDKit routines and the 4 steps to run it.
faq:
  - answer: You should keep the original record next to the parent. Add an identifier column that ties each stripped SMILES to its source row, so you can search on the parent structure and still report the form that was supplied. Overwriting the source column loses the salt, hydrate or counterion for good.
    question: Should I keep the original salt form after stripping?
  - answer: "Tautomers and stereochemistry each need their own canonicalisation step, and mossflux handles neither. Salt stripping only removes fragments, so tautomer form and stereo marks stay as they were. Canonicalisation of salts, tautomers and stereo is the user's job before ingestion, so standardise them with your toolkit first."
    question: Do tautomers and stereochemistry need the same treatment?
  - answer: Look for a dot in the SMILES string of each row, because a dot separates components. CC(=O)[O-].[Na+] has two components and CC(=O)O has one. Filtering a SMILES file for rows that contain a . character lists every row to strip or review.
    question: How can I tell which rows in my SMILES file are multi-component?
image: /blog/salt-stripping-fingerprinting/featured-ed80687930d7.webp
image_alt: Illustration for How to do salt stripping before fingerprinting
publishDate: "2026-12-10"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mossflux.com/blog/salt-stripping-fingerprinting#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q178022\",\"@type\":\"Thing\",\"description\":\"biometric identifier\",\"name\":\"Fingerprint\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Fingerprint\",\"https://www.wikidata.org/wiki/Q178022\",\"https://www.google.com/search?kgmid=/g/121w18gc\"]}],\"datePublished\":\"2026-12-10\",\"description\":\"Salt stripping before fingerprinting keeps a single parent per record so every salt form scores alike. Learn the RDKit routines and the 4 steps to run it.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You should keep the original record next to the parent. Add an identifier column that ties each stripped SMILES to its source row, so you can search on the parent structure and still report the form that was supplied. Overwriting the source column loses the salt, hydrate or counterion for good.\"},\"name\":\"Should I keep the original salt form after stripping?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Tautomers and stereochemistry each need their own canonicalisation step, and mossflux handles neither. Salt stripping only removes fragments, so tautomer form and stereo marks stay as they were. Canonicalisation of salts, tautomers and stereo is the user's job before ingestion, so standardise them with your toolkit first.\"},\"name\":\"Do tautomers and stereochemistry need the same treatment?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Look for a dot in the SMILES string of each row, because a dot separates components. CC(=O)[O-].[Na+] has two components and CC(=O)O has one. Filtering a SMILES file for rows that contain a . character lists every row to strip or review.\"},\"name\":\"How can I tell which rows in my SMILES file are multi-component?\"}],\"name\":\"How to do salt stripping before fingerprinting\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/xdGvGHCaIV0laK5Sem-n4ICsXJCUg6wR.webp\"},\"url\":\"https://mossflux.com/blog/salt-stripping-fingerprinting\"},{\"@id\":\"https://mossflux.com/blog/salt-stripping-fingerprinting#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q178022\"}],\"author\":{\"@id\":\"https://mossflux.com/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"ChEMBL Structure Pipeline, GitHub\",\"url\":\"https://github.com/chembl/ChEMBL_Structure_Pipeline\"},{\"@type\":\"CreativeWork\",\"name\":\"rdkit.Chem.MolStandardize.rdMolStandardize module, RDKit documentation\",\"url\":\"https://www.rdkit.org/docs/source/rdkit.Chem.MolStandardize.rdMolStandardize.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Daylight Theory: SMILES\",\"url\":\"https://www.daylight.com/dayhtml/doc/theory/theory.smiles.html\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenSMILES specification\",\"url\":\"http://opensmiles.org/opensmiles.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Design · mossflux docs\",\"url\":\"https://mossflux.com/docs/design\"},{\"@type\":\"CreativeWork\",\"name\":\"rdkit.Chem.SaltRemover module\",\"url\":\"https://www.rdkit.org/docs/source/rdkit.Chem.SaltRemover.html\"},{\"@type\":\"CreativeWork\",\"name\":\"An open source chemical structure curation pipeline using RDKit\",\"url\":\"https://jcheminf.biomedcentral.com/articles/10.1186/s13321-020-00456-1\"},{\"@type\":\"CreativeWork\",\"name\":\"Daylight Theory: SMARTS\",\"url\":\"https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html\"},{\"@type\":\"CreativeWork\",\"name\":\"mossflux docs\",\"url\":\"https://mossflux.com/docs/correctness\"}],\"dateModified\":\"2026-12-10\",\"datePublished\":\"2026-12-10\",\"description\":\"Salt stripping before fingerprinting keeps a single parent per record so every salt form scores alike. Learn the RDKit routines and the 4 steps to run it.\",\"headline\":\"How to do salt stripping before fingerprinting\",\"image\":\"https://api.birchseek.com/m/xdGvGHCaIV0laK5Sem-n4ICsXJCUg6wR.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mossflux.com/blog/salt-stripping-fingerprinting#webpage\"},\"keywords\":[\"salt stripping before fingerprinting\"],\"mainEntityOfPage\":{\"@id\":\"https://mossflux.com/blog/salt-stripping-fingerprinting#webpage\"},\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"wordCount\":2165},{\"@id\":\"https://mossflux.com/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mossflux\",\"publisher\":{\"@id\":\"https://mossflux.com/#organization\"},\"url\":\"https://mossflux.com/\"},{\"@id\":\"https://mossflux.com/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"ASCII line notation for the structure of chemical species\",\"name\":\"Simplified Molecular Input Line Entry System\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Simplified_Molecular_Input_Line_Entry_System\",\"https://www.wikidata.org/wiki/Q466769\",\"https://www.google.com/search?kgmid=/m/0729b\"]},{\"@type\":\"Thing\",\"description\":\"cheminformatics software\",\"name\":\"RDKit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/RDKit\",\"https://www.wikidata.org/wiki/Q54152347\"]},{\"@type\":\"Thing\",\"description\":\"interdisciplinary science\",\"name\":\"Cheminformatics\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cheminformatics\",\"https://www.wikidata.org/wiki/Q910164\",\"https://www.google.com/search?kgmid=/m/02rnwp\"]},{\"@type\":\"Thing\",\"description\":\"method of finding chemicals in a database\",\"name\":\"Substructure search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Substructure_search\",\"https://www.wikidata.org/wiki/Q130850909\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"chemical database of bioactive molecules with drug-like properties\",\"name\":\"ChEMBL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ChEMBL\",\"https://www.wikidata.org/wiki/Q6120337\",\"https://www.google.com/search?kgmid=/m/0dljnsn\"]},{\"@type\":\"Thing\",\"description\":\"(as a form of proximity search (metric space)) optimization problem of finding the point in a given set that is closest (or most similar) to a given point\",\"name\":\"Nearest neighbor search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Nearest_neighbor_search\",\"https://www.wikidata.org/wiki/Q608751\",\"https://www.google.com/search?kgmid=/m/025ytbk\"]},{\"@type\":\"Thing\",\"description\":\"notation used for specifying substructural patterns in chemical molecules\",\"name\":\"SMILES arbitrary target specification\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SMILES_arbitrary_target_specification\",\"https://www.wikidata.org/wiki/Q7544680\",\"https://www.google.com/search?kgmid=/m/03gzpd6\"]},{\"@type\":\"Thing\",\"description\":\"chemical information database\",\"name\":\"PubChem\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PubChem\",\"https://www.wikidata.org/wiki/Q278487\",\"https://www.google.com/search?kgmid=/m/087mnk\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity and diversity between sets\",\"name\":\"Jaccard index\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Jaccard_index\",\"https://www.wikidata.org/wiki/Q865360\",\"https://www.google.com/search?kgmid=/m/06vprg\"]},{\"@type\":\"Thing\",\"description\":\"group of atoms in a molecule which imparts specific chemical properties\",\"name\":\"Functional group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Functional_group\",\"https://www.wikidata.org/wiki/Q170409\",\"https://www.google.com/search?kgmid=/m/02ydd\"]},{\"@type\":\"Thing\",\"description\":\"chemical term\",\"name\":\"Chemical similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chemical_similarity\",\"https://www.wikidata.org/wiki/Q2272153\",\"https://www.google.com/search?kgmid=/m/03qnxtm\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"identifier for chemical substances\",\"name\":\"International Chemical Identifier\",\"sameAs\":[\"https://en.wikipedia.org/wiki/International_Chemical_Identifier\",\"https://www.wikidata.org/wiki/Q203250\",\"https://www.google.com/search?kgmid=/m/06cpm3\"]},{\"@type\":\"Thing\",\"description\":\"searching for similar items in a data set\",\"name\":\"Similarity search\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Similarity_search\",\"https://www.wikidata.org/wiki/Q17126276\",\"https://www.google.com/search?kgmid=/m/0y6lbnf\"]},{\"@type\":\"Thing\",\"description\":\"numerical programming package for the Python programming language\",\"name\":\"NumPy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/NumPy\",\"https://www.wikidata.org/wiki/Q197520\",\"https://www.google.com/search?kgmid=/m/021plb\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"measure of similarity between vectors of an inner product space\",\"name\":\"Cosine similarity\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cosine_similarity\",\"https://www.wikidata.org/wiki/Q1784941\",\"https://www.google.com/search?kgmid=/m/047gplc\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"number of nonzero symbols in a string\",\"name\":\"Hamming weight\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hamming_weight\",\"https://www.wikidata.org/wiki/Q5645805\",\"https://www.google.com/search?kgmid=/m/048nw2\"]}],\"name\":\"mossflux\",\"url\":\"https://mossflux.com/\"}]}"
tags:
  - salt stripping
  - molecular fingerprints
  - rdkit
  - smiles standardisation
  - similarity search
title: How to do salt stripping before fingerprinting
---

**Salt stripping before fingerprinting removes counterions and solvent fragments, such as `[Na+]` and `[Cl-]`, from a dot-disconnected SMILES so only the parent molecule is fingerprinted.** Run it before fingerprinting and before ingestion, using a toolkit such as [RDKit's rdMolStandardize](https://www.rdkit.org/docs/source/rdkit.Chem.MolStandardize.rdMolStandardize.html) or the [ChEMBL structure pipeline](https://github.com/chembl/ChEMBL_Structure_Pipeline).

Salts and hydrates show up in a SMILES file as rows that contain a dot, and that's where salt stripping before fingerprinting starts. Similarity and substructure searches treat every fragment in such a row as part of the molecule, so the answer set depends on which salt form a supplier recorded.

After reading, you'll be able to name the routine that strips salts, place it before fingerprinting and ingestion, and spot the rows where it picks the wrong parent.

> **Key Takeaways**
> - Tanimoto compares bit overlap, so an extra fragment changes the score even when the parent compound is the same.
> - "Largest fragment" is a heuristic, and a parent is a policy, so write down which rule you used.
> - Strip first, neutralise charges second, fingerprint last.
> - Keep the original record id beside each cleaned SMILES so every hit traces back to the supplied form.

## What is salt stripping before fingerprinting?

Salt stripping before fingerprinting is the standardisation step that reduces a multi-component structure record to one parent, so every salt form of a compound yields the same bits.

![A stylized illustration showing complex laboratory machinery purifying crystals before digital analysis in a 16:9 frame.](/blog/salt-stripping-fingerprinting/image-1-e44cdfd290f5.webp)

A salt is still one SMILES string. The [Daylight SMILES theory manual](https://www.daylight.com/dayhtml/doc/theory/theory.smiles.html) says "Disconnected compounds are written as individual structures separated by a "." (period)." A fingerprint computed from the whole string covers every component, the ion as well as the drug.

Charges sit inside square brackets after the element symbol. The [OpenSMILES specification](http://opensmiles.org/opensmiles.html) shows this form with `[Cu+2]`, and the same rule gives `[Na+]` for sodium and `[O-]` for a deprotonated oxygen.

Take aspirin and its sodium salt:

```text
CC(=O)Oc1ccccc1C(=O)O
CC(=O)Oc1ccccc1C(=O)[O-].[Na+]
```

The second string differs in three places:

- the acid's `O` is now `[O-]`
- a dot follows it
- `[Na+]` is a second component

A stripping step drops `[Na+]` and neutralises `[O-]` back to `O`, which returns the first string. Both rows then fingerprint identically.

The component that is kept is called the parent. Water and other solvent fragments go in the same step, because they aren't the largest organic unit.

## Why do salt forms of one compound score differently?

Salt forms of one compound score differently because a fingerprint is a set of on-bits, and every extra atom or changed atom environment switches different bits on.

Tanimoto is the number of bits two fingerprints share, divided by the number of bits set in either one: `c / (a + b - c)`. Here `a` and `b` are the popcounts (the count of on-bits) of each fingerprint and `c` is the shared count. When the bits change, `a`, `b` or `c` change, and the score moves with them.

Aspirin `CC(=O)Oc1ccccc1C(=O)O` and its sodium salt differ in two ways:

- The sodium atom is a second fragment. It contributes bits of its own, which the free acid doesn't have.
- The carboxylate oxygen carries a negative charge. Features centred on that group describe a different environment than the neutral `C(=O)O`, so they set different bits.

The popcounts differ, and some bits of the free acid have no partner in the salt. The score between the two forms falls below the score of a fingerprint compared with itself.

A hydrochloride follows the same pattern. Write the parent SMILES, add a `.Cl` component, and that fragment adds its own features. The free acid, the sodium salt and the hydrochloride give three different fingerprints and three different scores against any query.

The [mossflux design page](https://mossflux.com/docs/design) states that `score == 1.0` means equal bits, not the same compound. A query written as a salt mostly matches salt rows, and an exact engine has no way to know that two rows share a parent.

mossflux builds its own 2048-bit ECFP4-style fingerprints, and these bits are not RDKit-compatible bit for bit. The argument doesn't depend on that choice: it holds for any fingerprint type, because extra atoms add features.

## Which toolkit routines remove salts and return the parent?

RDKit's `SaltRemover`, its `rdMolStandardize` routines and the ChEMBL pipeline's parent step all remove salts or return a parent, and you choose by input: a known counterion list, a mixture of fragments, a charged parent, or a ChEMBL-style curation.

| Routine | What the documentation says it does | When to pick it |
| --- | --- | --- |
| [`SaltRemover`](https://www.rdkit.org/docs/source/rdkit.Chem.SaltRemover.html) | Strips fragments that match its salt definitions | Your counterions are known and listed |
| [`rdMolStandardize.LargestFragmentChooser`](https://www.rdkit.org/docs/source/rdkit.Chem.MolStandardize.rdMolStandardize.html) | Keeps the largest fragment | Unknown counterions, one clear parent |
| [`rdMolStandardize.FragmentParent`](https://www.rdkit.org/docs/source/rdkit.Chem.MolStandardize.rdMolStandardize.html) | Returns the largest organic covalent unit | Mixtures with inorganic parts |
| [`rdMolStandardize.Uncharger`](https://www.rdkit.org/docs/source/rdkit.Chem.MolStandardize.rdMolStandardize.html) | Neutralises charges | After stripping, on a charged parent |
| [`rdMolStandardize.ChargeParent`](https://www.rdkit.org/docs/source/rdkit.Chem.MolStandardize.rdMolStandardize.html) | Returns the uncharged fragment parent | Strip and neutralise in one call |
| [ChEMBL structure pipeline parent routine](https://jcheminf.biomedcentral.com/articles/10.1186/s13321-020-00456-1) | Parent step of the curation pipeline | You want ChEMBL's parent definition |

`SaltRemover` works from a defined list. Its `StripMol` method takes a `dontRemoveEverything` argument, and a counterion that isn't on the list stays in the molecule.

Largest-fragment choice takes no salt list, so it handles counterions you haven't seen. It's a heuristic about size, and `LargestFragmentChooser` has a `preferOrganic` option for mixtures where the largest piece isn't the organic one.

The ChEMBL structure pipeline paper (Bento et al., J. Cheminform.) describes a `GetParent` component. Use it when you want your parent to match the one ChEMBL derives.

Run the routine at two points:

- after you read the SMILES and before you compute the fingerprint
- before rows go into an FPS file or a SMILES file that mossflux loads
 An unstripped `CC(=O)Oc1ccccc1C(=O)[O-].[Na+]` stays two fragments in the answer set.

## Which fragment is the parent when a record has several large parts?

The parent is whichever fragment your chosen rule says it is, and "keep the largest fragment" is only one such rule. [RDKit's MolStandardize documentation](https://www.rdkit.org/docs/source/rdkit.Chem.MolStandardize.rdMolStandardize.html) frames its own rule around the largest organic covalent unit, and the `preferOrganic` option covers records where an inorganic piece is bigger than the organic one.

Four cases need a rule other than plain size.

A mixture of two drug-sized molecules has no obvious winner, and a size rule keeps one and silently drops the other. The [ChEMBL structure pipeline paper](https://jcheminf.biomedcentral.com/articles/10.1186/s13321-020-00456-1), "An open source chemical structure curation pipeline using RDKit" (J. Cheminform.), describes a step that removes salts and solvents to reach a parent. That is a defined procedure you can state in your methods.

A large organic counterion can outweigh a small parent, so a size rule keeps the wrong piece. A list of known counterions and solvents decides by identity instead of size, which is how the ChEMBL pipeline removes salts and solvents.

Metal complexes need their own handling. RDKit's MolStandardize module includes a `MetalDisconnector` class. Read its documentation, and the ChEMBL paper's treatment of inorganic and organometallic records, before you run it on organometallic rows.

Charge needs a second step after stripping. Neutralising is separate from choosing the fragment, and `ChargeParent` applies it to the fragment parent. A quaternary nitrogen has no hydrogen to give back, so it stays charged and the neutral form may not exist for that record.

For a row with two organic fragments of similar size, record which rule picked the parent. Keep the original record id beside the cleaned SMILES so a later hit traces back to the full record.

For some rows the right call is to flag or drop them rather than force a parent. The usual candidates are:

- co-crystals
- unusual metal complexes

In salt stripping before fingerprinting, stripping before neutralising means the neutraliser only works on the fragment you've kept.

## How do you do salt stripping before fingerprinting for a mossflux database?

For a mossflux database, salt stripping before fingerprinting happens in your own toolkit script, and the cleaned file is what you load. The [mossflux design page](https://mossflux.com/docs/design) states that canonicalisation (salts, tautomers, stereo) is the user's job before ingestion.

1. Find the multi-component rows. Select every row whose SMILES contains a dot, and keep the source id column beside it. Rows such as `CC(=O)Oc1ccccc1C(=O)[O-].[Na+]` will appear in the list.

2. Standardise with a toolkit routine. Choose the parent first, then neutralise, and the sodium aspirin row becomes `CC(=O)Oc1ccccc1C(=O)O`. Check rows with two large organic parts by hand, because "largest" is a rule you picked.

   ```python
   from rdkit import Chem
   from rdkit.Chem.MolStandardize import rdMolStandardize

   uncharger = rdMolStandardize.Uncharger()

   def clean(smiles):
       mol = Chem.MolFromSmiles(smiles)
       if mol is None:
           return None
       parent = rdMolStandardize.FragmentParent(mol)
       return Chem.MolToSmiles(uncharger.uncharge(parent))
   ```

3. Write the cleaned file. For `mossflux substruct` and for `mossflux serve --db NAME=PATH`, write a SMILES file with the id column; the server computes its own fingerprints from it. For `mossflux search`, write an FPS file with a toolkit that writes the chemfp FPS format. No row in either file should contain a dot, and the two routes don't belong in one comparison, because an FPS file from another toolkit and the server's computed fingerprints are different bit sets.

4. Run the search. Run `mossflux search` on the FPS file or `mossflux substruct` on the SMILES file. The [CLI documentation](https://mossflux.com/docs/cli) lists the arguments, `--limit` and `--timeout`. A served database answers over the [REST, MCP and gRPC endpoints](https://mossflux.com/docs/api).

   ```sh
   mossflux serve --db cleaned=cleaned.smi

   curl -X POST http://localhost:8080/v1/similarity \
     -H 'Content-Type: application/json' \
     -d '{"smiles": "CC(=O)Oc1ccccc1C(=O)O", "threshold": 0.7, "db": "cleaned", "limit": 10}'
   ```

After these steps the sodium salt, the free acid and the hydrochloride of one parent are the same SMILES, and a query treats the three rows alike on every re-run. To try the search side first, [run mossflux on your library](https://mossflux.com/#get).

## How do unstripped salts change similarity and SMARTS results?

Unstripped salts change both search types, because each search reads a record exactly as it was loaded, but the effect differs between them.

In similarity search, the sodium salt `CC(=O)Oc1ccccc1C(=O)[O-].[Na+]` is two fragments in one record, so its fingerprint and popcount differ from the free acid `CC(=O)Oc1ccccc1C(=O)O`. A threshold search that uses the salt as the query and one that uses the parent return different answer sets. Both are correct for the data given.

In substructure search, a SMARTS query is matched against the structure as loaded. The pattern `C(=O)[OH]` matches the aspirin free acid but not the carboxylate in the sodium salt.

The [Daylight SMARTS manual](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html) lists `H<n>` as "total-H-count", so `[OH]` requires one hydrogen, and the carboxylate oxygen `[O-]` has none. A query for `[Na+]` can only match rows that still carry the counterion.

mossflux's documentation says every answer is "exactly what a brute-force scan returns", and its [correctness page](https://mossflux.com/docs/correctness) sets out what exact means and the tests behind it. An exact engine returns every row that a brute-force scan matches on the data it was given, with no false negatives and no false positives.

When salts are still in the file, the answer set of a correct search changes with them, and the engine can't repair that.

## Frequently asked questions

### Should I keep the original salt form after stripping?

Yes, keep the original record next to the parent. An identifier column that ties each stripped SMILES to its source row lets you search on the parent and still report the supplied form. Overwriting the source column loses the salt, hydrate or counterion for good.

### Do tautomers and stereochemistry need the same treatment?

They are separate canonicalisation steps, and mossflux handles neither. Salt stripping only removes fragments, so tautomer form and stereo marks stay as they were. Standardise them with your toolkit before ingestion.

### How can I tell which rows in my SMILES file are multi-component?

Look for a dot in the SMILES string, because in the [Daylight SMILES rules](https://www.daylight.com/dayhtml/doc/theory/theory.smiles.html) a dot separates components. `CC(=O)[O-].[Na+]` has two components and `CC(=O)O` has one. Filtering for rows that contain a `.` lists every row to strip or review.

## Clean the SMILES file, then search it with mossflux

Start salt stripping before fingerprinting by filtering your file for rows that contain a dot, so you know how many records need a parent. Then pick the routine that fits your data:

- `FragmentParent` with `Uncharger` for mixed sources
- `SaltRemover` for a known counterion list
- the ChEMBL parent routine for data you'll compare against ChEMBL

Write the parent policy you chose into your methods, such as largest fragment or a named salt list. Set aside co-crystals and metal complexes for review instead of forcing a parent.

With the cleaned file ready, point `mossflux search` at your FPS file or `mossflux substruct` at your SMILES file. [Run mossflux on your library](https://mossflux.com/#get) and compare the hit counts with a run on the raw file. The [mossflux docs](https://mossflux.com/docs/) cover the CLI and the server next.

## Sources

[rdkit.Chem.MolStandardize.rdMolStandardize module, RDKit…](https://www.rdkit.org/docs/source/rdkit.Chem.MolStandardize.rdMolStandardize.html) · [ChEMBL Structure Pipeline, GitHub](https://github.com/chembl/ChEMBL_Structure_Pipeline) · [Daylight Theory: SMILES](https://www.daylight.com/dayhtml/doc/theory/theory.smiles.html) · [OpenSMILES specification](http://opensmiles.org/opensmiles.html) · [Design · mossflux docs](https://mossflux.com/docs/design) · [rdkit.Chem.SaltRemover module](https://www.rdkit.org/docs/source/rdkit.Chem.SaltRemover.html) · [An open source chemical structure curation pipeline using…](https://jcheminf.biomedcentral.com/articles/10.1186/s13321-020-00456-1) · [Daylight Theory: SMARTS](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html). Every other source is linked where the article cites it.
