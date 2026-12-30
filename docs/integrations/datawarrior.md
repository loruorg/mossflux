# Search a compound library in DataWarrior

The mossflux plugin for DataWarrior searches ChEMBL or your own library by a drawn structure and opens the hits in a new window.

## Install

1. Download `mossflux-datawarrior.jar` from the
   [latest release](https://github.com/loruorg/mossflux-datawarrior/releases/latest).
2. Copy it into the `plugin` folder of your [DataWarrior](https://openmolecules.org/datawarrior/) installation: `/opt/datawarrior/plugin` on
   Linux, `C:\Program Files\DataWarrior\plugin` on Windows, `/Applications/DataWarrior.app/plugin` on macOS.
3. Start DataWarrior again. The Database menu has the new item "Search mossflux...".

The plugin needs DataWarrior 6.1.0 or later.

## Search

Draw the structure, select a search type, and click OK.

| Search type | Finds |
| --- | --- |
| Substructure | Molecules that contain the drawing. Atom lists and other query features of the editor count |
| Similar structure | Molecules above a minimum Tanimoto similarity, best first, with the score in a column |
| Exact structure | The molecule itself |
| Molecular formula | `C9H8O4`, a range such as `C6H6O2-4`, or `X` for any halogen |

The hits open with their structure, ID and SMILES, and with DataWarrior's usual views and filters. The window title shows
the exact number of matches, also when you ask for fewer rows. One search returns at most 10,000 rows.

If DataWarrior cannot send a query feature of the drawing, the plugin refuses the search. It never drops the feature.

## Repeat a search

The search is a normal DataWarrior task. Record it in a macro, and the macro runs it again with the same settings.

## Search your own compounds

The plugin starts with the public demo server, which holds ChEMBL 37. For your own library, start a server on a SMILES
file:

```sh
docker run -p 8080:8080 -v "$PWD:/data:ro" loruorg/mossflux serve --db /data/library.smi
```

Then enter `http://localhost:8080` as the server in the dialog. The drawn structure goes only to that server. The
settings of the server are in [Deploy](../deploy.md).

The source is [loruorg/mossflux-datawarrior](https://github.com/loruorg/mossflux-datawarrior), under GPL-3.0-or-later.
