import assert from 'node:assert/strict';
import { test } from 'node:test';
import { type Page, forReader, rank, sameWords } from './readers.ts';

const PAGES: Page[] = [
  { path: '/', title: 'mossflux', description: 'Home.' },
  { path: '/pricing', title: 'Pricing', description: 'Free.' },
  { path: '/docs/', title: 'Get started', description: 'Start.' },
  { path: '/docs/api', title: 'API', description: 'REST, gRPC and MCP.' },
  { path: '/docs/deploy', title: 'Deploy', description: 'Docker & Kubernetes.' },
  { path: '/blog/smiles-vs-smarts-difference', title: 'What is the difference between SMILES and SMARTS?', description: 'A post.' },
  { path: '/compare/rdkit', title: 'mossflux vs RDKit', description: 'A comparison.' },
  { path: '/alternatives/rdkit', title: 'RDKit alternatives', description: 'A list.' },
  { path: '/blog/smarts-recursion-examples', title: 'SMARTS recursion examples', description: 'A post.' },
];
const HTML = { 'content-type': 'text/html' };
const FILES: Record<string, () => Response> = {
  '/pages.json': () => Response.json({ pages: PAGES }),
  '/docs/api': () => new Response('<h1>API</h1>', { headers: HTML }),
  '/docs/api.md': () => new Response('# API', { headers: { 'content-type': 'text/markdown; charset=utf-8' } }),
  '/docs/index.md': () => new Response('# Get started', { headers: { 'content-type': 'text/markdown; charset=utf-8' } }),
};
const assets = {
  fetch: async (request: Request) => FILES[new URL(request.url).pathname]?.()
    ?? new Response('<main><div id="closest"></div></main>', { status: 404, headers: HTML }),
};
async function read(path: string, accept: string, method = 'GET') {
  const request = new Request(`https://mossflux.com${path}`, { method, headers: { accept } });
  return forReader(request, await assets.fetch(request), assets);
}

test('a browser gets the page, a Markdown reader gets the copy', async () => {
  assert.equal(await (await read('/docs/api', 'text/html,*/*')).text(), '<h1>API</h1>');
  const copy = await read('/docs/api', 'text/markdown, text/html;q=0.9');
  assert.equal(await copy.text(), '# API');
  assert.equal(copy.headers.get('vary'), 'Accept');
  assert.equal(copy.headers.get('link'), '<https://mossflux.com/docs/api>; rel="canonical"');
});

test('a copy names its page', async () => {
  assert.equal((await read('/docs/index.md', '*/*')).headers.get('link'), '<https://mossflux.com/docs/>; rel="canonical"');
});

test('a wrong address lists the closest pages', async () => {
  const text = await (await read('/docs/smarts-examples-list', '*/*')).text();
  assert.match(text, /^# Page not found/);
  assert.match(text, /- \[SMARTS recursion examples\]\(https:\/\/mossflux\.com\/blog\/smarts-recursion-examples\.md\)/);
  const page = await read('/docs/smarts-examples-list', 'text/html');
  assert.equal(page.status, 404);
  assert.match(await page.text(), /<a href="\/blog\/smarts-recursion-examples">/);
});

test('an address with the words of one page goes to it', async () => {
  const moved = await read('/smarts-smiles-vs-difference?ref=x', 'text/html');
  assert.equal(moved.status, 301);
  assert.equal(moved.headers.get('location'), '/blog/smiles-vs-smarts-difference?ref=x');
  assert.equal((await read('/api.md', '*/*')).headers.get('location'), '/docs/api.md');
  assert.equal(sameWords('/docs/', PAGES), null);
  for (const path of ['/vs/rdkit', '/mossflux-vs-rdkit', '/compare/mossflux-vs-rdkit']) { assert.equal(sameWords(path, PAGES)?.path, '/compare/rdkit'); }
  assert.equal(sameWords('/rdkit', PAGES), null);
});

test('a missing file and a POST pass unchanged', async () => {
  assert.match(await (await read('/logo.png', '*/*')).text(), /id="closest"/);
  assert.match(await (await read('/nope', '*/*', 'POST')).text(), /id="closest"/);
});

test('an address that is like no page has no list', () => {
  assert.deepEqual(rank('/wp-login', PAGES), []);
});
