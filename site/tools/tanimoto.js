// Scores two molecules, or two fingerprints in hex. The server makes the
// fingerprints. The scores are computed here from the bits.
import { $, ask, draw, el, number, onSubmit } from './lib/ui.js';

const ones = (byte) => { let n = 0; for (let b = byte; b; b &= b - 1) { n++; } return n; };

function bytesOf(hex, which) {
  const text = hex.trim().toLowerCase();
  if (!text || text.length % 2 || /[^0-9a-f]/.test(text)) { throw new Error(`The ${which} fingerprint must be hex: an even number of the characters 0-9 and a-f.`); }
  return Array.from({ length: text.length / 2 }, (_, i) => parseInt(text.slice(2 * i, 2 * i + 2), 16));
}

onSubmit($('tool'), async () => {
  const input = [$('a').value.trim(), $('b').value.trim()];
  const hex = $('kind').value === 'hex';
  if (input.some((s) => !s)) { throw new Error('Fill in both molecules.'); }
  const prints = hex ? input : (await Promise.all(input.map((smiles) => ask('/v1/molecule', { smiles, fingerprint: true })))).map((m) => m.fingerprint);
  const [x, y] = [bytesOf(prints[0], 'first'), bytesOf(prints[1], 'second')];
  if (x.length !== y.length) { throw new Error(`The fingerprints have different widths: ${x.length * 8} and ${y.length * 8} bits.`); }
  const a = x.reduce((n, v) => n + ones(v), 0), b = y.reduce((n, v) => n + ones(v), 0);
  const c = x.reduce((n, v, i) => n + ones(v & y[i]), 0);
  if (!a && !b) { throw new Error('Both fingerprints are empty, so there is no score.'); }

  $('tanimoto').textContent = number(c / (a + b - c), 4);
  $('dice').textContent = number(2 * c / (a + b), 4);
  $('cosine').textContent = a && b ? number(c / Math.sqrt(a * b), 4) : '0.0000';
  $('sum').textContent = `${c} / (${a} + ${b} - ${c})`;
  $('bits').textContent = `The first has ${a} bits set, the second has ${b}, and ${c} are set in both.`;
  $('result').hidden = false;
  $('drawings').replaceChildren(...(hex ? [] : await Promise.all(input.map((s) => draw(s).catch((e) => el('p', {}, e.message))))));
});
