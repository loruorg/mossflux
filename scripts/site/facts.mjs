// site/facts.json: what mossflux is, its price and how to start, in the same
// words everywhere. The site build reads it, and three Markdown files repeat
// its key facts under "## Key facts".
// After a change: node scripts/site/facts.mjs
import fs from 'node:fs';
import path from 'node:path';

const ROOT = path.resolve(import.meta.dirname, '../..');
export const facts = JSON.parse(fs.readFileSync(path.join(ROOT, 'site/facts.json'), 'utf8'));
// {{product.version}} in a page: the version of the CLI crate.
facts.product.version = /^version = "([^"]+)"/m.exec(fs.readFileSync(path.join(ROOT, 'crates/mossflux-cli/Cargo.toml'), 'utf8'))?.[1];

const COPIES = ['README.md', 'docs/README.md', 'crates/mossflux-cli/src/instructions.md'];
const HEADING = '## Key facts\n';

/** @param {string} text plain text or inline Markdown */
function wrap(text, width) {
  const lines = [''];
  for (const word of text.match(/`[^`]*`\S*|\S+/g)) { // a code span stays on one line
    const line = lines.at(-1);
    if (line && line.length + 1 + word.length > width) { lines.push(word); } else { lines[lines.length - 1] = line ? `${line} ${word}` : word; }
  }
  return lines.join('\n  ');
}

export const keyFactsList = () => facts.product.keyFacts.map(([label, text]) => `- ${wrap(`${label}: ${text}`, 78)}`).join('\n');

/** The file with its key facts from facts.json. */
function withKeyFacts(file, text) {
  const start = text.indexOf(HEADING);
  if (start < 0) { throw new Error(`${file}: no "## Key facts" section`); }
  const end = text.indexOf('\n## ', start + HEADING.length);
  return `${text.slice(0, start)}${HEADING}\n${keyFactsList()}\n${end < 0 ? '' : text.slice(end)}`;
}

export function checkKeyFacts() {
  for (const file of COPIES) {
    const text = fs.readFileSync(path.join(ROOT, file), 'utf8');
    if (withKeyFacts(file, text) !== text) { throw new Error(`${file}: the key facts are not those of site/facts.json. Run: node scripts/site/facts.mjs`); }
  }
}

if (import.meta.main) {
  for (const file of COPIES) {
    const p = path.join(ROOT, file);
    fs.writeFileSync(p, withKeyFacts(file, fs.readFileSync(p, 'utf8')));
  }
}
