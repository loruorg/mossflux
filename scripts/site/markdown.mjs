// The Markdown copy of every page, at its address plus ".md" ("/index.md" for
// the home page, "/docs/index.md" for "/docs/"), and pages.json, the list the
// Worker reads for a wrong address.
//
// Docs and posts pass their Markdown source. For any other page the <main> of
// the built HTML is converted. An element with data-md="skip" stays out.
import fs from 'node:fs';
import path from 'node:path';
import { unified } from 'unified';
import rehypeParse from 'rehype-parse';
import rehypeRemark from 'rehype-remark';
import remarkGfm from 'remark-gfm';
import remarkStringify from 'remark-stringify';
import { select, selectAll } from 'hast-util-select';
import { markdownPath } from './links.ts';

/** An agent reads a page in one piece up to about this size. */
const MAX_BYTES = 50 * 1024;

/** The built pages: [{ url, title, description, tree }]. The 404 page is not one. */
function builtPages(dir) {
  return fs.readdirSync(dir, { recursive: true })
    .filter((f) => f.endsWith('.html') && f !== '404.html')
    .sort()
    .map((f) => {
      const tree = unified().use(rehypeParse).parse(fs.readFileSync(path.join(dir, f), 'utf8'));
      const url = `/${f.split(path.sep).join('/')}`.replace(/(^|\/)index\.html$/, '$1').replace(/\.html$/, '');
      return {
        url, tree,
        title: (select('title', tree)?.children[0]?.value ?? '').replace(/ · mossflux( docs)?$/, ''),
        description: select('meta[name=description]', tree)?.properties.content ?? '',
      };
    });
}

function fromHtml(page) {
  const main = select('main', page.tree);
  if (!main) { throw new Error(`${page.url}: no <main> to make the Markdown copy from`); }
  const drop = new Set(selectAll('[data-md=skip], [aria-hidden=true], script, canvas, form, button, nav', main));
  // A line break between two cells would become text in the first one.
  const gap = (node, c) => /^(table|thead|tbody|tfoot|tr)$/.test(node.tagName ?? '') && c.type === 'text' && !c.value.trim();
  // A heading links to itself on the page.
  const own = (c) => (c.tagName === 'a' && c.properties.className?.includes('h') ? c.children : [c]);
  (function prune(node) {
    node.children = (node.children ?? []).filter((c) => !drop.has(c) && !gap(node, c)).flatMap(own);
    node.children.forEach(prune);
  })(main);
  const text = (node) => node.value ?? (node.children ?? []).map(text).join('');
  // A <dl> of short facts becomes a list of "name: value".
  const handlers = {
    dl: (state, node) => ({
      type: 'list', ordered: false, spread: false,
      children: selectAll('dt', node).map((dt, i) => {
        const children = [{ type: 'text', value: `${text(dt)}: ` }, ...state.all(selectAll('dd', node)[i])];
        return { type: 'listItem', spread: false, children: [{ type: 'paragraph', children }] };
      }),
    }),
  };
  const processor = unified().use(rehypeRemark, { handlers }).use(remarkGfm).use(remarkStringify, { bullet: '-', rule: '-', emphasis: '*' });
  return processor.stringify(processor.runSync({ type: 'root', children: [main] }));
}

/** Makes links absolute, and sends a link to a page to its Markdown copy. */
function relink(md, { origin, url, copies }) {
  const to = (href) => {
    if (!/^[\w/#.]/.test(href)) { return href; } // a SMARTS branch in prose
    if (/^(?!https?:)[a-z][a-z0-9+.-]*:/i.test(href)) { return href; }
    let u;
    try { u = new URL(href, origin + url); } catch { return href; }
    if (u.origin !== origin) { return href; }
    const page = [u.pathname, `${u.pathname}/`, u.pathname.replace(/\/$/, '')].find((p) => copies.has(p));
    return `${origin}${page && !(page === '/' && u.hash) ? markdownPath(page) : u.pathname}${u.search}${u.hash}`;
  };
  let fenced = false;
  return md.split('\n').map((line) => {
    if (/^\s*(```|~~~)/.test(line)) { fenced = !fenced; return line; }
    if (fenced) { return line; }
    return line
      .split(/(`+[^`]*`+)/).map((part, i) => (i % 2 ? part : part
        .replace(/(\]\()([^)\s]+)/g, (_, a, h) => a + to(h))
        .replace(/^(\s*\[[^\]]+\]:\s+)(\S+)/, (_, a, h) => a + to(h)))).join('');
  }).join('\n');
}

/**
 * @param {string} dir the build folder
 * @param {{ origin: string, sources: Map<string, string>, write: (path: string, text: string) => void }} o
 *   sources: page address to its Markdown source, links as in the source
 */
export function writeMarkdown(dir, { origin, sources, write }) {
  const pages = builtPages(dir);
  const copies = new Set(pages.map((p) => p.url));
  for (const page of pages) {
    const md = `${relink(sources.get(page.url) ?? fromHtml(page), { origin, url: page.url, copies }).trim()}\n`;
    const size = Buffer.byteLength(md);
    if (size > MAX_BYTES) { throw new Error(`${page.url}: the Markdown copy has ${size} bytes, above ${MAX_BYTES}. Split the page.`); }
    write(markdownPath(page.url), md);
  }
  // Page 2 of a list answers no address that someone looks for.
  write('pages.json', JSON.stringify({ pages: pages.filter(({ url }) => !/\/page\/\d+$/.test(url)).map(({ url, title, description }) => ({ path: url, title, description })) }));
  return pages.map(({ url, title, description }) => ({ url, title, description }));
}
