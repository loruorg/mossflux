/**
 * What a page answers to a reader that is not a browser, and what a wrong
 * address answers to everyone.
 *
 * A client that asks for text/markdown gets the page's Markdown copy. An
 * address that names one page in other words, or without its folder, is sent to
 * that page. Any other wrong address gets the closest pages: in the 404 page,
 * or as Markdown for a client that does not ask for HTML (curl, most agents).
 */
import { escapeLinks, markdownPath } from '../links.ts';

export interface Assets { fetch(request: Request): Promise<Response> }

/** One page of pages.json, which scripts/site/markdown.mjs writes. */
export interface Page { path: string; title: string; description: string }

const MOST = 10;
/** Where 404.html leaves room for the list. */
const SLOT = '<div id="closest"></div>';
/** Words that most addresses have, so they tell nothing about the page. */
const COMMON = new Set(['docs', 'blog', 'mossflux', 'page', 'index', 'md', 'html', 'a', 'an', 'the', 'and', 'or', 'of', 'in', 'is', 'to', 'for', 'with', 'how', 'what', 'does']);

const words = (text: string): string[] => [...new Set(text.toLowerCase().split(/[^a-z0-9]+/).filter((w) => w && !COMMON.has(w)))];
const accepts = (request: Request, type: string): boolean => (request.headers.get('accept') ?? '').includes(type);

/** The answer for this reader. `response` is the answer of the static files. */
export async function forReader(request: Request, response: Response, assets: Assets): Promise<Response> {
  if (request.method !== 'GET' && request.method !== 'HEAD') { return response; }
  const url = new URL(request.url);
  if (response.status === 404) { return missing(request, response, url, assets); }
  if (response.status !== 200) { return response; }
  if (url.pathname.endsWith('.md')) { return withHeaders(response, { link: canonical(url, pageOf(url.pathname)) }); }
  if (!accepts(request, 'text/markdown') || !(response.headers.get('content-type') ?? '').startsWith('text/html')) { return response; }
  const copy = await assets.fetch(new Request(new URL(markdownPath(url.pathname), url), { method: request.method }));
  return copy.ok ? withHeaders(copy, { link: canonical(url, url.pathname), vary: 'Accept' }) : response;
}

const pageOf = (path: string): string => path.replace(/\.md$/, '').replace(/\/index$/, '/');
const canonical = (url: URL, path: string): string => `<${url.origin}${path}>; rel="canonical"`;

function withHeaders(response: Response, add: Record<string, string>): Response {
  const headers = new Headers(response.headers);
  for (const [name, value] of Object.entries(add)) { headers.set(name, value); }
  return new Response(response.body, { status: response.status, headers });
}

async function missing(request: Request, response: Response, url: URL, assets: Assets): Promise<Response> {
  // A missing image or script has no page that is like it.
  if (/\.(?!(?:md|html?)$)\w+$/.test(url.pathname)) { return response; }
  const listing = await assets.fetch(new Request(new URL('/pages.json', url)));
  const pages = listing.ok ? ((await listing.json()) as { pages: Page[] }).pages : [];
  const markdown = url.pathname.endsWith('.md');

  const same = sameWords(url.pathname, pages);
  if (same) {
    // For a day only: a page with this address can come later.
    const location = (markdown ? markdownPath(same.path) : same.path) + url.search;
    return new Response(null, { status: 301, headers: { location, 'cache-control': 'public, max-age=86400' } });
  }

  const closest = rank(url.pathname, pages);
  if (markdown || !accepts(request, 'text/html')) {
    const text = [
      '# Page not found',
      `There is no page at ${url.origin}${url.pathname} (status 404).`,
      ...(closest.length ? ['The closest pages:', closest.map((p) => `- [${p.title}](${url.origin}${markdownPath(p.path)}): ${escapeLinks(p.description)}`).join('\n')] : []),
      `How to use mossflux: ${url.origin}/docs/agents.md. All pages: ${url.origin}/llms.txt and ${url.origin}/blog/index.md.`,
    ].join('\n\n');
    return new Response(request.method === 'HEAD' ? null : `${text}\n`, {
      status: 404, headers: { 'content-type': 'text/markdown; charset=utf-8', 'cache-control': 'no-store', vary: 'Accept' },
    });
  }
  if (!closest.length || request.method === 'HEAD') { return response; }
  const page = withHeaders(response, { vary: 'Accept' });
  page.headers.delete('content-length');
  page.headers.delete('etag');
  const list = `<h2>Closest pages</h2><ul>${closest.map((p) => `<li><a href="${escape(p.path)}">${escape(p.title)}</a><span>${escape(p.description)}</span></li>`).join('')}</ul>`;
  return new Response((await response.text()).replace(SLOT, () => list), { status: 404, headers: page.headers });
}

const escape = (text: string): string => text.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
const lastPart = (path: string): string => pageOf(path).replace(/\/$/, '').split('/').at(-1) ?? '';

/** The one page whose address has the same words, in any order and any folder. */
export function sameWords(pathname: string, pages: Page[]): Page | null {
  const key = (path: string) => words(lastPart(path)).sort().join(' ');
  const asked = key(pathname);
  const found = asked ? pages.filter((p) => key(p.path) === asked) : [];
  if (found.length === 1) { return found[0] ?? null; }
  // "/vs/rdkit" and "/mossflux-vs-rdkit" are "/compare/rdkit".
  if (!/(^|[-/])(vs|versus)([-/]|$)/.test(pathname)) { return null; }
  const other = asked.split(' ').filter((w) => w !== 'vs' && w !== 'versus').join(' ');
  return pages.find((p) => p.path.startsWith('/compare/') && key(p.path) === other) ?? null;
}

/** 1 for the same word, less for a shared beginning of four letters or more. */
function likeness(asked: string, word: string): number {
  if (asked === word) { return 1; }
  let shared = 0;
  while (shared < asked.length && asked[shared] === word[shared]) { shared += 1; }
  return shared >= 4 ? shared / Math.max(asked.length, word.length) : 0;
}

/** The pages whose address and title fit the address best. A word that few pages have counts more. */
export function rank(pathname: string, pages: Page[]): Page[] {
  const has = pages.map((p) => words(`${p.path} ${p.title}`));
  const asked = words(pathname).map((word) => {
    const fits = has.map((list) => Math.max(0, ...list.map((w) => likeness(word, w))));
    const many = fits.filter((f) => f > 0).length;
    return { fits, weight: many ? Math.log(1 + pages.length / many) : 0 };
  });
  return pages
    .map((page, i) => ({
      page,
      // Of two equal answers, the shorter text says it more exactly.
      score: asked.reduce((sum, { fits, weight }) => sum + weight * (fits[i] ?? 0), 0) - (has[i]?.length ?? 0) / 1000,
    }))
    .filter(({ score }) => score > 0.3)
    .sort((a, b) => b.score - a.score)
    .slice(0, MOST)
    .map(({ page }) => page);
}
