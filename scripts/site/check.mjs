// Checks the finished site: every internal link and anchor has a target, each
// page has one H1, its own title, description and canonical address, and at
// least one other page links to it. A problem in a blog article is a warning,
// because articles arrive as commits and must still deploy.
import fs from 'node:fs';
import path from 'node:path';

const attr = (tag, name) => new RegExp(`\\s${name}="([^"]*)"`).exec(tag)?.[1];
const decode = (s) => s.replace(/&#(\d+);/g, (_, n) => String.fromCharCode(+n)).replace(/&amp;/g, '&');

export function checkSite(dir, { origin, redirects }) {
  const files = fs.readdirSync(dir, { recursive: true }).map((f) => f.split(path.sep).join('/'));
  const exists = new Set(files.map((f) => `/${f}`));
  const pages = new Map(files.filter((f) => f.endsWith('.html') && f !== '404.html').map((f) => {
    const url = `/${f}`.replace(/\/index\.html$/, '/').replace(/\.html$/, '');
    const html = fs.readFileSync(path.join(dir, f), 'utf8').replace(/<(script|style)\b[^>]*>[\s\S]*?<\/\1>/g, '');
    return [url, { html, ids: new Set([...html.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1])), from: new Set() }];
  }));
  const errors = [], warnings = [];
  const seen = { title: new Map(), description: new Map() };

  for (const [url, p] of pages) {
    const post = /^\/blog\/(?!topics\/|page\/)./.test(url);
    const report = (msg) => (post ? warnings : errors).push(`${url}: ${msg}`);
    const meta = {
      title: decode(/<title>([^<]*)<\/title>/.exec(p.html)?.[1] ?? ''),
      description: decode(/<meta name="description" content="([^"]*)"/.exec(p.html)?.[1] ?? ''),
    };
    for (const [key, value] of Object.entries(meta)) {
      if (!value) { report(`no ${key}`); }
      if (seen[key].has(value)) { report(`the same ${key} as ${seen[key].get(value)}`); }
      seen[key].set(value, url);
    }
    if (meta.title.length > 65) { warnings.push(`${url}: the title has ${meta.title.length} characters`); }
    if (meta.description.length > 165 || meta.description.length < 60) { warnings.push(`${url}: the description has ${meta.description.length} characters`); }
    const h1 = p.html.match(/<h1[\s>]/g)?.length ?? 0;
    if (h1 !== 1) { report(`${h1} H1 headings`); }
    const canonical = /<link rel="canonical" href="([^"]*)"/.exec(p.html)?.[1];
    if (canonical !== origin + url) { report(`canonical address ${canonical}`); }
    for (const [tag] of p.html.matchAll(/<img\b[^>]*>/g)) {
      if (attr(tag, 'alt') === undefined) { report(`an image without alt: ${attr(tag, 'src')}`); }
    }
    for (const [, raw] of p.html.matchAll(/\s(?:href|src)="([^"]+)"/g)) {
      const u = new URL(decode(raw), origin + url);
      if (u.origin !== origin) { continue; }
      const target = pages.get(u.pathname);
      if (target) {
        if (u.pathname !== url) { target.from.add(url); }
        const id = decodeURIComponent(u.hash.slice(1));
        if (id && !target.ids.has(id)) { report(`link to a missing heading ${u.pathname}${u.hash}`); }
      } else if (redirects.has(u.pathname)) {
        report(`link to ${u.pathname}, which redirects to ${redirects.get(u.pathname)}`);
      } else if (!exists.has(u.pathname)) {
        report(`broken link ${u.pathname}`);
      }
    }
  }
  for (const [url, p] of pages) {
    if (url !== '/' && !p.from.size) { errors.push(`${url}: no page links to it`); }
  }
  for (const w of warnings) { console.warn(`warn: ${w}`); }
  if (errors.length) { throw new Error(`the site check failed:\n${errors.join('\n')}`); }
}
