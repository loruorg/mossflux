// The parts of the home page that come from site/facts.json: the benchmark
// bars, the key facts and the FAQ. Each replaces <!-- name --> in site/index.html.
import { facts } from './facts.mjs';

const capital = (s) => s[0].toUpperCase() + s.slice(1);

/** One bar per row: [name, value] or [name, high, low]. The first row is mossflux. */
function chart({ unit, rows }) {
  const top = rows[0][1];
  const pct = (v) => `${+(v / top * 100).toFixed(2)}%`;
  const num = (v) => (v < 10 ? v.toFixed(2) : v.toFixed(v < 100 ? 1 : 0));
  return `<ul class="bars">${rows.map(([name, high, low], i) => {
    const lead = top / high;
    const end = `${Math.max(0.6, high / top * 100).toFixed(2)}%`;
    const value = low ? `${low}–${high}` : num(high);
    return `<li class="b${i ? '' : ' me'}" style="--i:${i}"><span class="n">${name}</span> <span class="tr"><span class="f" style="--w:${low ? pct(low) : end}"></span>${
      low ? `<span class="r" style="--l:${pct(low)};--rw:${pct(high - low)}"></span>` : ''}<span class="v" style="--w:${end}">${value} ${unit}${
      i ? ` <small>${lead < 10 ? lead.toFixed(1) : Math.round(lead)}× slower</small>` : ''}</span></span></li>`;
  }).join('')}</ul>`;
}

/** @param {(text: string) => string} inline inline Markdown to HTML */
export function homeParts(inline) {
  return {
    ...Object.fromEntries(Object.entries(facts.charts).map(([name, c]) => [`chart ${name}`, chart(c)])),
    'key facts': `<dl class="facts">${facts.product.keyFacts.map(([label, text]) => `<div><dt>${label}</dt><dd>${inline(capital(text))}</dd></div>`).join('')}</dl>`,
    faq: `<div class="qa">${facts.product.faq.map(([q, a]) => `<div><h3>${q}</h3><p>${inline(a)}</p></div>`).join('')}</div>`,
  };
}
