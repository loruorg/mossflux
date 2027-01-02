// Molecular formula search in ChEMBL 37 on the mossflux demo server.
import { $, ask, csv, el, number, onSubmit, save } from './lib/ui.js';

const MOST = 1000; // the hit limit of the demo server
let hits = [], formula = '';

onSubmit($('tool'), async () => {
  formula = $('formula').value.trim();
  if (!formula) { throw new Error('Type a formula first.'); }
  const answer = await ask('/v1/formula', { formula, limit: MOST });
  hits = answer.hits;
  $('count').textContent = `${number(answer.count)} of ${number(answer.total)} compounds match ${formula}.${answer.count > 50 ? ' The table shows the first 50.' : ''}`;
  $('out').replaceChildren(...hits.slice(0, 50).map((h) => el('tr', {},
    el('td', {}, el('a', { href: `https://www.ebi.ac.uk/chembl/explore/compound/${encodeURIComponent(h.id)}`, rel: 'noopener' }, h.id)),
    el('td', {}, el('code', {}, h.smiles)))));
  $('table').hidden = !hits.length;
  $('csv').hidden = !hits.length;
  $('csv').textContent = answer.count > MOST ? `Download the first ${number(MOST)} as CSV` : 'Download CSV';
  $('result').hidden = false;
});

$('csv').addEventListener('click', () => save(`${formula.replace(/[^\w-]+/g, '_')}.csv`, csv([['id', 'smiles'], ...hits.map((h) => [h.id, h.smiles])]), 'text/csv'));
