// Content pages: site/content/{section}/{slug}.md is served at /{section}/{slug},
// site/content/{section}/index.md at /{section}/ (it lists its pages), and
// site/content/{slug}.md at /{slug}.
//
// Front matter:
//   title        search title, up to 60 characters with " · mossflux"
//   description  search description, 110 to 160 characters
//   h1           heading on the page (default: title)
//   label        short name in breadcrumbs and lists (default: h1)
//   order        place in the list of the section (default: by label)
//   faq          [{ question, answer }]
//   related      [address], shown at the end with the title of each page
//   schema       more JSON-LD nodes
//   article      true: also an Article in the JSON-LD
//   terms        true: each H2 with its first paragraph is a defined term in the JSON-LD
//   script       a file in site/ that the page loads
//
// {{a.b.c}} in the text or the front matter is a value from site/facts.json, and
// {{> name}} is a part that the build makes (`parts` in build.mjs).
// A link to an address that does not exist stops the build (check.mjs).
import fs from 'node:fs';
import path from 'node:path';
import YAML from 'yaml';
import { escapeLinks } from './links.ts';
import { article, breadcrumbs, definedTerms, faqPage, jsonLd, seoTitle, webPage } from './schema.mjs';

const DIR = 'site/content';

/** Reads the pages. Their HTML comes later, because a page can link to any other page. */
export function loadPages({ root, facts, parts }) {
  const fill = (text, src) => text.replace(/\{\{\s*([\w.-]+)\s*\}\}/g, (_, key) => {
    const value = key.split('.').reduce((o, k) => o?.[k], facts);
    if (value == null || typeof value === 'object') { throw new Error(`${src}: site/facts.json has no value ${key}`); }
    return String(value);
  });
  const dir = path.join(root, DIR);
  if (!fs.existsSync(dir)) { return []; }
  return fs.readdirSync(dir, { recursive: true }).filter((f) => f.endsWith('.md')).sort().map((f) => {
    const src = `${DIR}/${f.split(path.sep).join('/')}`;
    const raw = fill(fs.readFileSync(path.join(root, src), 'utf8'), src);
    const fm = /^---\n([\s\S]*?)\n---\n/.exec(raw);
    if (!fm) { throw new Error(`${src}: no front matter`); }
    const data = YAML.parse(fm[1]);
    for (const key of ['title', 'description']) {
      if (!data[key]) { throw new Error(`${src}: no ${key}`); }
    }
    const url = `/${f.split(path.sep).join('/').replace(/\.md$/, '')}`.replace(/\/index$/, '/');
    const section = /^\/([^/]+)\//.exec(url)?.[1] ?? '';
    const h1 = data.h1 ?? data.title;
    const body = raw.slice(fm[0].length).trim().replace(/^\{\{> ([\w-]+)\}\}$/gm, (_, name) => {
      if (!parts[name]) { throw new Error(`${src}: no part ${name}`); }
      return parts[name]();
    });
    return { ...data, src, url, section, hub: url.endsWith('/'), h1, label: data.label ?? h1, body };
  });
}

/**
 * Writes the pages and returns [{ url, title, description, date, section, markdown }].
 * `titles` maps the address of any page of the site to its title.
 */
export function buildPages(pages, { write, esc, plain, head, topbar, footer, crumbs, css, script, renderPage, updated, shareImage, titles }) {
  const hubs = new Map(pages.filter((p) => p.hub).map((p) => [p.section, p]));
  const inSection = (hub) => pages.filter((p) => p.section === hub.section && !p.hub)
    .sort((a, b) => (a.order ?? 99) - (b.order ?? 99) || a.label.localeCompare(b.label));
  const list = (items) => `<ul class="posts">${items.map((p) => `<li class="post"><h2 class="pt"><a href="${p.url}">${esc(p.h1)}</a></h2><p class="pd">${esc(p.summary ?? p.description)}</p></li>`).join('')}</ul>`;

  return pages.map((page) => {
    const { section, url, h1, description } = page;
    if (section && !hubs.has(section)) { throw new Error(`${page.src}: ${DIR}/${section}/index.md does not exist`); }
    const faq = (page.faq ?? []).map((f) => ({ question: f.question, md: f.answer, html: renderPage({ src: page.src, url }, f.answer).body.trim() }));
    const related = (page.related ?? []).map((to) => {
      const title = titles.get(to.split('#')[0]);
      if (!title) { throw new Error(`${page.src}: related page ${to} does not exist`); }
      return [to, title];
    });
    const markdown = [
      `# ${h1}`, page.body,
      ...(page.hub ? [inSection(page).map((p) => `- [${p.h1}](${p.url}): ${escapeLinks(p.summary ?? p.description)}`).join('\n')] : []),
      ...(faq.length ? ['## FAQ', ...faq.map((f) => `### ${f.question}\n\n${f.md}`)] : []),
      ...(related.length ? ['## Related', related.map(([to, t]) => `- [${t}](${to})`).join('\n')] : []),
    ].join('\n\n');
    const { body, toc } = renderPage({ src: page.src, url }, `# ${h1}\n\n${page.body}`);
    const date = updated(page.src);
    const trail = [['mossflux', '/'], ...(section && !page.hub ? [[hubs.get(section).label, `/${section}/`]] : []), [page.label, url]];
    const image = shareImage({ title: h1, description }, section, `/og${page.hub ? `/${section}/index` : url}.jpg`);
    const title = seoTitle(page.title);

    write(page.hub ? `${url}index.html` : `${url}.html`, `${head({ title, description, url, image, type: page.article ? 'article' : 'website' })}
<style>${css['blog.css']}</style>
${jsonLd(
    webPage({ type: page.hub ? 'CollectionPage' : 'WebPage', url, title: h1, description, date, image, trail }),
    breadcrumbs(trail),
    page.article && article({ url, title: h1, description, date, image }),
    faq.length && faqPage(url, faq),
    page.terms && definedTerms(url, h1, [...body.matchAll(/<h2 id="([^"]+)">[\s\S]*?<\/h2>\s*<p>([\s\S]*?)<\/p>/g)].map(([, id, html]) => ({
      id, name: toc.find((t) => t.id === id).text, description: plain(html),
    }))),
    ...(page.schema ?? []),
  )}
${script ? `<script src="${script('docs.js')}" defer></script>\n` : ''}${page.script ? `<script src="${script(page.script)}" defer></script>\n` : ''}</head>
<body>
${topbar(url)}
<main id="main" class="blog content${page.terms ? ' glossary' : ''}" tabindex="-1">
  ${crumbs(trail)}
  <article class="prose">
${body}${faq.length ? `<section class="faq" aria-labelledby="faq"><h2 id="faq"><a class="h" href="#faq">FAQ</a></h2>\n${faq.map((f) => `<h3>${esc(f.question)}</h3>\n${f.html}`).join('\n')}</section>\n` : ''}
  </article>
${page.hub ? list(inSection(page)) : ''}
${related.length ? `<section class="more" aria-labelledby="more-h"><h2 id="more-h">Related</h2><ul class="links">${related.map(([to, t]) => `<li><a href="${esc(to)}">${esc(t)}</a></li>`).join('')}</ul></section>` : ''}
  <p class="upd">Updated ${date}</p>
</main>
${footer}
</body>
</html>
`);
    // A tool's Markdown copy comes from its HTML, without the form.
    return { url, title: h1, description, date, section, markdown: page.script ? undefined : markdown };
  });
}
