// Formula, weight and counts of a list of SMILES, from the mossflux server.
import { $, ask, csv, el, number, onSubmit, readLines, save } from './lib/ui.js';

const COLUMNS = [['formula', 'Formula'], ['weight', 'Weight, g/mol'], ['heavy_atoms', 'Heavy atoms'], ['rings', 'Rings'], ['aromatic_atoms', 'Aromatic atoms']];
let rows = [];

onSubmit($('tool'), async () => {
  const lines = readLines($('smiles').value, 100);
  const answers = [];
  // Four at a time: the server is small and shared.
  for (let i = 0; i < lines.length; i += 4) {
    answers.push(...await Promise.all(lines.slice(i, i + 4).map((l) => ask('/v1/molecule', { smiles: l.smiles }).catch((e) => {
      if (lines.length === 1) { throw e; }
      return { error: e.message };
    }))));
  }
  rows = lines.map((l, i) => ({ ...l, ...answers[i] }));
  $('out').replaceChildren(...rows.map((r) => el('tr', {},
    el('td', {}, r.name ? `${r.name} ` : '', el('code', {}, r.smiles)),
    ...(r.error ? [el('td', { colspan: COLUMNS.length }, r.error)] : COLUMNS.map(([key]) => el('td', {}, key === 'weight' ? number(r.weight, 3) : String(r[key])))))));
  $('result').hidden = false;
});

$('csv').addEventListener('click', () => save('molecular-weights.csv', csv([
  ['smiles', 'name', ...COLUMNS.map(([key]) => key), 'error'],
  ...rows.map((r) => [r.smiles, r.name, ...COLUMNS.map(([key]) => r[key] ?? ''), r.error ?? '']),
]), 'text/csv'));
