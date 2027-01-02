// Shared by the tool pages: the API, structure drawings and small DOM helpers.
const API = 'https://api.mossflux.com';

export const $ = (id) => document.getElementById(id);
export const number = (n, digits = 0) => n.toLocaleString('en-US', { minimumFractionDigits: digits, maximumFractionDigits: digits });

/** el('td', { class: 'n' }, 'text', child) */
export function el(name, attrs = {}, ...children) {
  const node = document.createElement(name);
  for (const [k, v] of Object.entries(attrs)) { node.setAttribute(k, v); }
  node.append(...children);
  return node;
}

/** Asks the mossflux demo server. The error message is one that a reader can act on. */
export async function ask(path, body) {
  let response;
  try {
    response = await fetch(API + path, {
      method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body), signal: AbortSignal.timeout(20000),
    });
  } catch { throw new Error('The mossflux server does not answer. Try again in a minute.'); }
  const answer = await response.json().catch(() => ({}));
  if (response.status === 503) { throw new Error('The mossflux server is starting. Try again in 2 minutes.'); }
  if (!response.ok) { throw new Error(answer.error ?? `The server answered ${response.status}.`); }
  return answer;
}

let drawer;
const loadDrawer = () => (drawer ??= new Promise((resolve, reject) => {
  const script = el('script', { src: 'vendor/smiles-drawer.min.js' });
  script.onload = () => resolve(window.SmilesDrawer);
  script.onerror = () => { drawer = undefined; reject(new Error('The drawing code did not load. Reload the page.')); };
  document.head.append(script);
}));

const ATOMS = ['C', 'O', 'N', 'F', 'CL', 'BR', 'I', 'P', 'S', 'B', 'SI', 'H'];
const theme = (ink) => ({ ...Object.fromEntries(ATOMS.map((k) => [k, ink])), BACKGROUND: 'none' });

/** The drawing code draws a ring that never closes as a chain, so look for one first. */
function checkRings(smiles) {
  const open = new Set();
  for (const [ring] of smiles.replace(/\[[^\]]*\]/g, '').matchAll(/%\d\d|\d/g)) {
    if (!open.delete(ring)) { open.add(ring); }
  }
  if (open.size) { throw new Error(`Ring ${[...open].join(', ')} opens but does not close.`); }
}

/** Draws a SMILES as an SVG element. Rejects with the reason when it cannot. */
export async function draw(smiles, { ink = '#fff', width = 320, height = 220 } = {}) {
  checkRings(smiles);
  const lib = await loadDrawer();
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('role', 'img');
  svg.setAttribute('aria-label', `Structure of ${smiles}`);
  svg.setAttribute('width', width);
  svg.setAttribute('height', height);
  const art = new lib.SvgDrawer({ width, height, bondThickness: 1.2, bondLength: 18, shortBondLength: 0.82, padding: 12, compactDrawing: false, themes: { ink: theme(ink) } });
  await new Promise((resolve, reject) => {
    lib.parse(smiles, (tree) => { try { art.draw(tree, svg, 'ink', false); resolve(); } catch (e) { reject(e); } },
      (e) => reject(new Error(`This SMILES does not parse${e?.location ? ` near character ${e.location.start.offset + 1}` : ''}.`)));
  });
  return svg;
}

export function save(name, data, type) {
  const url = URL.createObjectURL(data instanceof Blob ? data : new Blob([data], { type }));
  el('a', { href: url, download: name }).click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

/** Runs `work` on submit and once at the start. Shows its error under the form. */
export function onSubmit(form, work) {
  const error = form.querySelector('[role=alert]');
  const run = async () => {
    error.hidden = true;
    form.setAttribute('aria-busy', 'true');
    try { await work(); } catch (e) { error.textContent = e.message; error.hidden = false; }
    form.removeAttribute('aria-busy');
  };
  form.addEventListener('submit', (e) => { e.preventDefault(); run(); });
  form.querySelectorAll('[data-example]').forEach((b) => b.addEventListener('click', () => {
    for (const [id, value] of Object.entries(JSON.parse(b.dataset.example))) { $(id).value = value; }
    run();
  }));
  run();
}

/** The non-empty lines of a text box: "SMILES" or "SMILES name" on each. */
export function readLines(text, max) {
  const lines = text.split('\n').map((l) => l.trim()).filter(Boolean).map((l) => {
    const [, smiles, name] = /^(\S+)\s*(.*)$/.exec(l);
    return { smiles, name };
  });
  if (!lines.length) { throw new Error('Type a SMILES first.'); }
  if (lines.length > max) { throw new Error(`Use ${max} lines or fewer. You have ${lines.length}.`); }
  return lines;
}

export const csv = (rows) => rows.map((row) => row.map((v) => (/[",\n]/.test(v) ? `"${String(v).replace(/"/g, '""')}"` : v)).join(',')).join('\r\n');
