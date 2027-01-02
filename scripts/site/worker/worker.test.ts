import assert from 'node:assert/strict';
import { afterEach, mock, test } from 'node:test';
import worker from './index.ts';

const KEY = 'test-key';

/** Serves one request. Returns the answer and the bodies that went to Micaforge. */
async function serve(path: string, userAgent: string, file: Response, key: string | undefined = KEY) {
  const sent: { site_id: number; agent_events: Record<string, unknown>[] }[] = [];
  mock.method(globalThis, 'fetch', async (_url: unknown, init?: RequestInit) => {
    const body = init?.body;
    sent.push(JSON.parse(typeof body === 'string' ? body : new TextDecoder().decode(body as Uint8Array)));
    return new Response(null, { status: 202 });
  });
  const work: Promise<unknown>[] = [];
  const response = await worker.fetch(
    new Request(`https://mossflux.com${path}`, { headers: { 'user-agent': userAgent } }),
    { ASSETS: { fetch: async () => file }, MICAFORGE_INGEST_KEY: key },
    { waitUntil: (p) => work.push(p) },
  );
  await Promise.all(work);
  return { response, sent };
}

afterEach(() => mock.restoreAll());

test('a crawler read is reported without the query', async () => {
  const { sent } = await serve('/?q=CCO&mode=sub', 'GPTBot/1.2', new Response('page', { headers: { 'content-type': 'text/html' } }));
  assert.equal(sent.length, 1);
  assert.equal(sent[0]?.site_id, 62);
  const hit = sent[0]?.agent_events[0];
  assert.equal(hit?.pathname, '/');
  assert.equal(hit?.status, 200);
  assert.ok(!JSON.stringify(sent).includes('CCO'));
});

test('a person is not reported', async () => {
  const { sent } = await serve('/', 'Mozilla/5.0 (Macintosh) AppleWebKit/605 Safari/605', new Response('page'));
  assert.equal(sent.length, 0);
});

test('nothing is reported without the key', async () => {
  const { sent } = await serve('/', 'GPTBot/1.2', new Response('page'), '');
  assert.equal(sent.length, 0);
});

test('the 307 of the asset layer becomes a 308', async () => {
  const { response } = await serve('/privacy/', 'curl/8', new Response(null, { status: 307, headers: { location: '/privacy' } }));
  assert.equal(response.status, 308);
  assert.equal(response.headers.get('location'), '/privacy');
});

test('an MCP request to the website goes to the MCP server', async () => {
  const request = new Request('https://mossflux.com/mcp', { method: 'POST', body: '{}' });
  const response = await worker.fetch(request, { ASSETS: { fetch: async () => new Response('file') } }, { waitUntil: () => {} });
  assert.equal(response.status, 308);
  assert.equal(response.headers.get('location'), 'https://api.mossflux.com/mcp');
});
