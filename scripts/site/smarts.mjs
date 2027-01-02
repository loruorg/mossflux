// The SMARTS patterns of site/smarts-patterns.json as Markdown tables, as a
// query file for `mossflux substruct --smarts-file`, and as CSV.
import fs from 'node:fs';
import path from 'node:path';

const data = JSON.parse(fs.readFileSync(path.resolve(import.meta.dirname, '../../site/smarts-patterns.json'), 'utf8'));
const all = data.groups.flatMap((g) => g.patterns.map((p) => ({ ...p, group: g.name })));
const share = (n) => `${(100 * n / data.total).toFixed(n / data.total < 0.001 ? 3 : 1)}%`;
const demo = (p) => `/?q=${encodeURIComponent(p.smarts).replace(/[()]/g, (c) => `%${c.charCodeAt(0).toString(16)}`)}&mode=sub#demo`;

export const smartsTables = () => data.groups.map((g) => [
  `## ${g.name}`,
  ['| Group | SMARTS | In ChEMBL 37 | Matches | Does not match |', '| --- | --- | --- | --- | --- |',
    ...g.patterns.map((p) => `| ${p.name} | \`${p.smarts}\` | [${p.count.toLocaleString('en-US')}](${demo(p)}) (${share(p.count)}) | \`${p.hit}\` | \`${p.miss}\` |`)].join('\n'),
  g.patterns.filter((p) => p.note).map((p) => `- ${p.name}: ${p.note}`).join('\n'),
].filter(Boolean).join('\n\n')).join('\n\n');

export const smartsFile = `# SMARTS patterns for functional groups and rings, from https://mossflux.com/smarts-patterns
# mossflux substruct --smiles library.smi --smarts-file smarts-patterns.txt --count
${all.map((p) => `# ${p.name}\n${p.smarts}`).join('\n')}
`;

const cell = (v) => (/[",]/.test(v) ? `"${v.replace(/"/g, '""')}"` : v);
export const smartsCsv = [['group', 'name', 'smarts', 'matches', 'does_not_match', 'chembl_37_compounds'],
  ...all.map((p) => [p.group, p.name, p.smarts, p.hit, p.miss, String(p.count)])].map((r) => r.map(cell).join(',')).join('\n');
