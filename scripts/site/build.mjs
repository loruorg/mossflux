// Builds mossflux.com into dist/: the static site from site/, one HTML page and
// the blog (blog.mjs), a Markdown copy of each page (markdown.mjs), llms.txt,
// sitemap, _headers and share images.
// Run: npm install --prefix scripts/site && node scripts/site/build.mjs
// --no-images draws no new share images: a fast build to check pages.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { Marked, Renderer } from 'marked';
import GithubSlugger from 'github-slugger';
import { createHighlighter } from 'shiki';
import * as esbuild from 'esbuild';
import { buildBlog, readPosts } from './blog.mjs';
import { checkSite } from './check.mjs';
import { buildPages, loadPages } from './pages.mjs';
import { smartsCsv, smartsFile, smartsTables } from './smarts.mjs';
import { ORIGIN, article, breadcrumbs, faqPage, jsonLd, seoTitle, software, sourceCode, webPage } from './schema.mjs';
import { checkKeyFacts, facts, keyFactsList } from './facts.mjs';
import { homeParts } from './home.mjs';
import { writeMarkdown } from './markdown.mjs';
import { markdownPath } from './links.ts';

const ROOT = path.resolve(import.meta.dirname, '../..');
const SITE = path.join(ROOT, 'site');
const DIST = path.join(ROOT, 'dist');
const OUT = `${DIST}.tmp-${process.pid}`; // swapped into dist/ when complete
const CACHE = path.join(import.meta.dirname, '.cache');
const REPO = 'https://github.com/loruorg/mossflux';
// Cookieless visit counts. The page address can hold a molecule (?q= of the demo)
// and hits link to their compound, so the query and link clicks are not sent.
const ANALYTICS = '<script defer data-site="62" data-strip-query="true" data-spa="false" data-outbound="false" data-downloads="false" src="https://api.micaforge.com/mf.js"></script>';

// Sidebar order. Each page: [source file, slug, sidebar label].
const NAV = [
  ['Start', [['docs/README.md', '', 'Get started'], ['docs/cli.md', 'cli', 'CLI'], ['crates/mossflux-cli/src/instructions.md', 'agents', 'Coding agents']]],
  ['Server', [['docs/api.md', 'api', 'API'], ['docs/deploy.md', 'deploy', 'Deploy']]],
  ['Integrations', [['docs/integrations/README.md', 'integrations', 'All integrations'], ['docs/integrations/python.md', 'integrations/python', 'Python'], ['docs/integrations/datawarrior.md', 'integrations/datawarrior', 'DataWarrior'], ['docs/integrations/duckdb.md', 'integrations/duckdb', 'DuckDB']]],
  ['Internals', [['docs/design.md', 'design', 'Design'], ['docs/correctness.md', 'correctness', 'Correctness'], ['docs/benchmarks.md', 'benchmarks', 'Benchmarks']]],
  ['Project', [['docs/development.md', 'development', 'Development'], ['SECURITY.md', 'security', 'Security']]],
];
const PAGES = NAV.flatMap(([group, items]) => items.map(([src, slug, label]) => ({
  group, src, slug, label,
  url: slug ? `/docs/${slug}` : '/docs/',
  md: markdownPath(slug ? `/docs/${slug}` : '/docs/'),
})));
// Search titles and descriptions of the docs. A page that is not here uses its
// H1 and its first paragraph.
const SEARCH = {
  '/docs/': ['mossflux docs: install and run your first search', 'Search ChEMBL 37 with one curl call, serve your own SMILES file with Docker, or install the command line with one command. Commands and real output for each.'],
  '/docs/cli': ['mossflux CLI: search SMILES and FPS files', 'Every mossflux command and flag: similarity over chemfp FPS files, SMARTS substructure, exact structure and formula search over SMILES files, and the server.'],
  '/docs/api': ['Molecular search API: REST, gRPC and MCP · mossflux', 'Request fields, answers and limits of the mossflux API: similarity, SMARTS substructure, exact structure and formula search over REST, gRPC and MCP.'],
  '/docs/deploy': ['Deploy mossflux with Docker or Kubernetes', 'Run the mossflux server with Docker, Docker Compose or Kubernetes: the image, every setting, the memory per molecule and notes for production.'],
  '/docs/integrations': ['mossflux integrations: Python, DataWarrior, DuckDB', 'Use mossflux in Python with RDKit and pandas, in DataWarrior, in DuckDB with SQL, from AI agents over MCP, and from any language over REST.'],
  '/docs/integrations/python': ['Molecular search in Python with RDKit and pandas', 'Install the mossflux Python package and search SMILES, RDKit molecules and pandas columns by substructure, similarity, exact structure or formula.'],
  '/docs/integrations/datawarrior': ['DataWarrior plugin for ChEMBL and your own library', 'Install the mossflux plugin for DataWarrior, draw a structure, and open the hits from ChEMBL 37 or your own compound library in a new window.'],
  '/docs/integrations/duckdb': ['Molecule search in DuckDB: SMARTS and similarity', 'SQL functions for SMARTS substructure, Tanimoto similarity, exact structure and molecular formula in DuckDB, with examples over Parquet files.'],
  '/docs/design': ['How mossflux searches: index, screen and matcher', 'How the mossflux engines work: popcount-sorted fingerprints, BitBound pruning, an inverted bitmap, a path screen, a census of features and a VF2 matcher.'],
  '/docs/correctness': ['How mossflux proves its answers are exact', 'The rules that keep every mossflux answer equal to a brute-force scan, the tests that check them, and how to run the full gates on ChEMBL.'],
  '/docs/benchmarks': ['mossflux benchmarks: RDKit, FPSim2 and Arthor', 'Similarity and substructure search speed on ChEMBL 37 against RDKit and FPSim2, and against the published Arthor figures. Machine, data and method for each.'],
  '/docs/development': ['Build and test mossflux from source', 'Build, test and lint the mossflux Rust workspace, get the ChEMBL 37 datasets, and build the website. With the traps that cost time.'],
};
// Standalone pages. The body is site/pages/{slug}.html, or .md. Change the date with the text.
const STANDALONE = [
  { slug: 'pricing', title: 'Pricing', date: '2026-12-30', ext: 'md', undated: true, description: 'mossflux is free and open source, with no account and no paid plan. Limits of the public demo, and the memory your own server needs.' },
  { slug: 'privacy', title: 'Privacy Policy', date: '2026-12-30', description: 'What data mossflux.com, the demo and the public API collect, why, who else gets it, and your rights.' },
  { slug: 'terms', title: 'Terms of Service', date: '2026-12-30', description: 'The terms for mossflux.com, the demo and the public API: use, licenses, warranty and liability.' },
  { slug: 'contact', title: 'Contact', date: '2026-12-28', description: 'Email address, bug reports and security reports for mossflux.' },
].map((p) => ({ ...p, url: `/${p.slug}`, src: `pages/${p.slug}.${p.ext ?? 'html'}` }));
const BY_SRC = new Map(PAGES.map((p) => [p.src, p]));
const anchors = []; // [source, /docs/page#id] for every in-docs link, checked after rendering
const LANGS = { sh: 'shellscript', bash: 'shellscript', shell: 'shellscript', json: 'json', yaml: 'yaml', toml: 'toml', rust: 'rust', proto: 'proto', powershell: 'powershell' };

const esc = (s) => String(s).replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
const hash = (buf) => crypto.createHash('sha256').update(buf).digest('hex').slice(0, 10);
const read = (p) => fs.readFileSync(p, 'utf8');
const write = (rel, data) => {
  const p = path.join(OUT, rel);
  fs.mkdirSync(path.dirname(p), { recursive: true });
  fs.writeFileSync(p, data);
};
const plain = (html) => html.replace(/<[^>]+>/g, '')
  .replace(/&#(\d+);/g, (_, n) => String.fromCharCode(+n))
  .replace(/&(amp|lt|gt|quot);/g, (_, e) => ({ amp: '&', lt: '<', gt: '>', quot: '"' })[e]);

// Last commit date of a file; today if it has uncommitted changes.
function updated(src) {
  const git = (...a) => execFileSync('git', a, { cwd: ROOT, encoding: 'utf8' }).trim();
  try {
    if (git('status', '--porcelain', '--', src)) { return new Date().toISOString().slice(0, 10); }
    return git('log', '-1', '--format=%cs', '--', src) || new Date().toISOString().slice(0, 10);
  } catch { return new Date().toISOString().slice(0, 10); }
}

// A link in a source file: a doc page, a repo file on GitHub, or unchanged.
function resolveLink(href, src, asMarkdown) {
  if (/^([a-z]+:|#|\/)/i.test(href)) { return href; }
  const [file, frag] = href.split('#');
  const target = path.posix.normalize(path.posix.join(path.posix.dirname(src), file));
  const page = BY_SRC.get(target);
  const tail = frag ? `#${frag}` : '';
  if (page) { return asMarkdown ? ORIGIN + page.md + tail : page.url + tail; }
  if (!fs.existsSync(path.join(ROOT, target))) { throw new Error(`${src}: broken link ${href}`); }
  const kind = fs.statSync(path.join(ROOT, target)).isDirectory() ? 'tree' : 'blob';
  return `${REPO}/${kind}/main/${target}${tail}`;
}

// The Markdown copy: the source with every relative link made absolute.
function markdownCopy(md, src) {
  let fenced = false;
  return md.split('\n').map((line) => {
    if (/^\s*(```|~~~)/.test(line)) { fenced = !fenced; }
    if (fenced) { return line; }
    // A code span can hold a SMARTS such as [CX3](=O), which looks like a link.
    return line.split(/(`[^`]*`)/).map((part, i) => (i % 2 ? part : part.replace(/\]\(([^)\s]+)\)/g, (_, h) => `](${resolveLink(h, src, true)})`))).join('');
  }).join('\n');
}

// ------------------------------------------------------------------ assets

fs.mkdirSync(OUT, { recursive: true });
process.on('exit', () => fs.rmSync(OUT, { recursive: true, force: true }));

const assets = new Map(); // site-relative path -> /assets/name.hash.ext
function emit(rel, data) {
  const ext = path.extname(rel);
  const url = `/assets/${path.basename(rel, ext)}.${hash(data)}${ext}`;
  write(url, data);
  assets.set(rel, url);
  return url;
}
const swap = (text) => {
  for (const [rel, url] of assets) { text = text.replaceAll(`"${rel}"`, `"${url}"`).replaceAll(`'${rel}'`, `'${url}'`); }
  return text;
};
for (const f of fs.readdirSync(path.join(SITE, 'fonts')).filter((f) => f.endsWith('.woff2'))) {
  emit(`fonts/${f}`, fs.readFileSync(path.join(SITE, 'fonts', f)));
}
emit('vendor/smiles-drawer.min.js', fs.readFileSync(path.join(SITE, 'vendor/smiles-drawer.min.js')));
// CSS is small, so each page inlines it: no render-blocking request.
const css = {};
for (const [f, ...more] of [['site.css', 'foot.css'], ['docs.css', 'foot.css'], ['blog.css']]) {
  css[f] = (await esbuild.transform(swap([f, ...more].map((name) => read(path.join(SITE, name))).join('\n')), { loader: 'css', minify: true })).code.trim();
}
for (const f of ['app.js', 'docs.js']) {
  emit(f, (await esbuild.transform(swap(read(path.join(SITE, f))), { loader: 'js', minify: true })).code);
}
for (const f of fs.readdirSync(path.join(SITE, 'tools')).filter((f) => f.endsWith('.js'))) {
  const out = await esbuild.build({ entryPoints: [path.join(SITE, 'tools', f)], bundle: true, minify: true, format: 'iife', write: false });
  emit(`tools/${f}`, swap(out.outputFiles[0].text));
}

// Everything else in site/ is copied as is.
const handled = new Set([...assets.keys(), ...Object.keys(css), 'index.html', 'foot.css', 'content', 'tools', 'facts.json', 'smarts-patterns.json', ...STANDALONE.map((p) => p.src)]);
(function copy(dir) {
  for (const e of fs.readdirSync(path.join(SITE, dir), { withFileTypes: true })) {
    const rel = path.posix.join(dir, e.name);
    if (e.name.startsWith('.') || handled.has(rel)) { continue; }
    if (e.isDirectory()) { copy(rel); } else { write(rel, fs.readFileSync(path.join(SITE, rel))); }
  }
})('');
const program = software({ version: /^version = "(.+)"/m.exec(read(path.join(ROOT, 'crates/mossflux-cli/Cargo.toml')))[1], description: facts.product.summary });
const parts = homeParts((text) => new Marked().parseInline(text));
const home = swap(read(path.join(SITE, 'index.html'))).replace(/<!-- ([\w ]+) -->/g, (all, name) => parts[name] ?? all);
if (!home.includes('<link rel="stylesheet" href="site.css">')) { throw new Error('site/index.html: no site.css link to inline'); }
if (!home.includes('<!-- json-ld -->')) { throw new Error('site/index.html: no place for the JSON-LD'); }

// ------------------------------------------------------------------ docs

const THEME = {
  name: 'mossflux',
  type: 'dark',
  colors: { 'editor.background': '#0b0b0b', 'editor.foreground': '#d6d6d6' },
  tokenColors: [
    { scope: ['comment', 'punctuation.definition.comment'], settings: { foreground: '#8c8c8c', fontStyle: 'italic' } },
    { scope: ['string', 'punctuation.definition.string', 'string.unquoted'], settings: { foreground: '#b9e0c9' } },
    { scope: ['constant.numeric', 'constant.language'], settings: { foreground: '#f0d5a8' } },
    { scope: ['support.type.property-name', 'entity.name.tag', 'meta.mapping.key'], settings: { foreground: '#ffffff' } },
    { scope: ['entity.name.function', 'support.function.builtin', 'entity.name.command', 'keyword'], settings: { foreground: '#ffffff' } },
    { scope: ['constant.other.option', 'variable', 'variable.other'], settings: { foreground: '#bcd3f0' } },
    { scope: ['punctuation', 'keyword.operator'], settings: { foreground: '#a3a3a3' } },
  ],
};
const shiki = await createHighlighter({ themes: [THEME], langs: [...new Set(Object.values(LANGS))] });

function renderPage(page, md = read(path.join(ROOT, page.src))) {
  const slugger = new GithubSlugger();
  const toc = [];
  const ids = new Set();
  let title = '';
  let section = '';
  const marked = new Marked({
    gfm: true,
    renderer: {
      heading({ tokens, depth }) {
        const inner = this.parser.parseInline(tokens);
        if (depth === 1) { title = plain(inner); return `<h1>${inner}</h1>\n`; }
        const id = slugger.slug(plain(inner));
        ids.add(id);
        section = plain(inner);
        if (depth <= 3) { toc.push({ depth, id, text: plain(inner) }); }
        return `<h${depth} id="${id}"><a class="h" href="#${id}">${inner}</a></h${depth}>\n`;
      },
      link({ href, title: t, tokens }) {
        const url = resolveLink(href, page.src, false);
        if (url.startsWith('/docs/') || url.startsWith('#')) { anchors.push([page.src, url.startsWith('#') ? page.url + url : url]); }
        return `<a href="${esc(url)}"${t ? ` title="${esc(t)}"` : ''}>${this.parser.parseInline(tokens)}</a>`;
      },
      code({ text, lang }) {
        const l = LANGS[(lang || '').trim()] || 'text';
        const html = shiki.codeToHtml(text.replace(/\n$/, ''), { lang: l, theme: 'mossflux' })
          .replace(/^<pre[^>]*>/, `<pre class="code${l === 'text' ? ' out' : ''}">`);
        return `<div class="cb">${html}</div>\n`;
      },
      table(token) {
        const label = section || title;
        return `<div class="table" role="region" aria-label="${esc(label)} table">${Renderer.prototype.table.call(this, token)}</div>\n`;
      },
    },
  });
  const html = marked.parse(md);
  const first = marked.lexer(md).find((t) => t.type === 'paragraph');
  const description = first ? plain(marked.parseInline(first.text)).replace(/\s+/g, ' ').trim() : title;
  return { ...page, title, toc, ids, description, body: html, date: updated(page.src) };
}
const renderFile = (page) => ({ ...renderPage(page), markdown: markdownCopy(read(path.join(ROOT, page.src)), page.src) });

checkKeyFacts();
const docs = PAGES.map(renderFile);
const standalone = STANDALONE.map((p) => (p.ext === 'md'
  ? { ...renderFile({ ...p, src: `site/${p.src}` }), ...p }
  : { ...p, body: read(path.join(SITE, p.src)).trim() }));
for (const [src, url] of anchors) {
  const [p, id] = url.split('#');
  const d = docs.find((x) => x.url === p);
  if (!d || (id && !d.ids.has(id))) { throw new Error(`${src}: link to missing page or heading ${url}`); }
}
for (const d of docs) {
  if (!d.title) { throw new Error(`${d.src}: no H1`); }
  if (d.description.length > 200) { console.warn(`warn: ${d.src}: first paragraph is ${d.description.length} chars (meta description)`); }
}

// ------------------------------------------------------------------ share images

// One 1200x630 image per page, drawn by headless Chrome with the site fonts.
// Cached by content in scripts/site/.cache; without Chrome, pages use /og.jpg.
const CHROME = !process.argv.includes('--no-images') && [process.env.CHROME, '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/usr/bin/google-chrome', '/usr/bin/google-chrome-stable', '/usr/bin/chromium'].find((p) => p && fs.existsSync(p));
function shareImage(d, label = 'docs', url = `/og/${d.slug || 'docs'}.jpg`) {
  if (!CHROME) { return '/og.jpg'; }
  const font = (f) => `file://${path.join(SITE, 'fonts', f)}`;
  const html = `<!doctype html><meta charset="utf-8"><style>
@font-face { font-family: Erode; src: url("${font('Erode-Variable.woff2')}"); font-weight: 300 700; }
@font-face { font-family: Tabular; src: url("${font('Tabular-Regular.woff2')}"); }
html, body { margin: 0; width: 1200px; height: 630px; background: #000; color: #fff; overflow: hidden; }
body { position: relative; font-family: -apple-system, "Helvetica Neue", sans-serif; }
.bg { position: absolute; top: 0; right: -60px; width: 600px; height: 630px; opacity: 0.42;
  background: url("file://${path.join(SITE, 'og.jpg')}") -600px 0 / 1200px 630px; -webkit-mask: linear-gradient(90deg, transparent, #000 45%); }
.in { position: absolute; inset: 64px 80px; display: flex; flex-direction: column; }
.logo { display: flex; align-items: center; gap: 12px; font: 600 30px Erode; }
.logo i { width: 16px; height: 16px; border: 3px solid #fff; border-radius: 50%; }
.logo span { font: 22px Tabular; color: rgba(255,255,255,.6); margin-left: 6px; }
h1 { font: 600 ${d.title.length > 70 ? 56 : d.title.length > 40 ? 68 : d.title.length > 14 ? 100 : 128}px/0.95 Erode; letter-spacing: -0.04em; margin: auto 0 26px; max-width: 900px; }
p { font-size: 30px; line-height: 1.35; color: rgba(255,255,255,.72); margin: 0; max-width: 940px;
  display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
</style><div class="bg"></div><div class="in"><div class="logo"><i></i>mossflux<span>${label}</span></div>
<h1>${esc(d.title)}</h1><p>${esc(d.description)}</p></div>`;
  const key = hash(html + hash(fs.readFileSync(path.join(SITE, 'og.jpg'))));
  const jpg = path.join(CACHE, 'og', `${key}.jpg`);
  if (!fs.existsSync(jpg)) {
    fs.mkdirSync(path.dirname(jpg), { recursive: true });
    const tmp = fs.mkdtempSync(path.join(CACHE, 'tmp-'));
    fs.writeFileSync(path.join(tmp, 'og.html'), html);
    // Chrome writes JPEG for a .jpg name. Linux CI runners have no usable sandbox; the page is our own.
    try {
      execFileSync(CHROME, ['--headless', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1',
        ...(process.platform === 'linux' ? ['--no-sandbox'] : []),
        '--window-size=1200,630', '--virtual-time-budget=3000', `--user-data-dir=${path.join(tmp, 'profile')}`,
        `--screenshot=${jpg}`, `file://${path.join(tmp, 'og.html')}`], { stdio: 'ignore', timeout: 60_000 });
    } catch (e) { console.warn(`warn: ${url}: Chrome failed (${e.message.split('\n')[0]}); using /og.jpg`); }
    fs.rmSync(tmp, { recursive: true, force: true });
  }
  if (!fs.existsSync(jpg)) { return '/og.jpg'; }
  write(url, fs.readFileSync(jpg));
  return url;
}

// ------------------------------------------------------------------ templates

const absUrl = (u) => (/^https?:\/\//i.test(u) ? u : ORIGIN + u);
const head = ({ title, description, url, image, type = 'article', md = url === '/404' ? '' : markdownPath(url), imageAlt = title, imageSize = true }) => `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<title>${esc(title)}</title>
<meta name="description" content="${esc(description)}">
<link rel="canonical" href="${ORIGIN}${url}">
${md ? `<link rel="alternate" type="text/markdown" href="${md}" title="Markdown">\n` : ''}<meta name="robots" content="max-image-preview:large">
<meta name="color-scheme" content="dark">
<meta name="theme-color" content="#000000">
<meta property="og:type" content="${type}">
<meta property="og:site_name" content="mossflux">
<meta property="og:url" content="${ORIGIN}${url}">
<meta property="og:title" content="${esc(title)}">
<meta property="og:description" content="${esc(description)}">
<meta property="og:image" content="${esc(absUrl(image))}">
${imageSize ? '<meta property="og:image:width" content="1200">\n<meta property="og:image:height" content="630">\n' : ''}<meta property="og:image:alt" content="${esc(imageAlt)}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="${esc(title)}">
<meta name="twitter:description" content="${esc(description)}">
<meta name="twitter:image" content="${esc(absUrl(image))}">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
<link rel="preload" href="${assets.get('fonts/Erode-Variable.woff2')}" as="font" type="font/woff2" crossorigin>
<link rel="preload" href="${assets.get('fonts/Tabular-Regular.woff2')}" as="font" type="font/woff2" crossorigin>
<style>${css['docs.css']}</style>
${ANALYTICS}`;

const LINKS = [['/docs/', 'Docs'], ['/tools/', 'Tools'], ['/blog/', 'Blog']];
const topbar = (url = '') => `<a class="skip" href="#main">Skip to content</a>
<header class="top">
  <a class="logo" href="/"><span class="mark" aria-hidden="true"></span>mossflux</a>
  <nav aria-label="Site">
    ${LINKS.map(([to, label]) => `<a href="${to}"${url.startsWith(to) ? ' aria-current="true"' : ''}>${label}</a>`).join('\n    ')}
    <a href="/#demo">Demo</a>
    <a class="pill" href="${REPO}">GitHub</a>
  </nav>
</header>`;

const sidebar = (cur) => NAV.map(([group, items]) => `<p class="g">${group}</p><ul>${items.map(([src, slug, label]) => {
  const p = BY_SRC.get(src);
  return `<li><a href="${p.url}"${p === cur ? ' aria-current="page"' : ''}>${label}</a></li>`;
}).join('')}</ul>`).join('');

// The parents of a page, as links. The page itself follows as the H1.
const crumbs = (trail) => `<nav class="crumb" aria-label="Breadcrumb"><ol>${trail.slice(0, -1).map(([name, url]) => `<li><a href="${url}">${esc(name)}</a></li>`).join('')}</ol></nav>`;

// An address that is not a page yet is left out.
const FOOTER = [
  ['Product', [['/docs/', 'Docs'], ['/docs/api', 'API'], ['/pricing', 'Pricing'], ['/docs/integrations', 'Integrations'], ['/docs/agents', 'For AI agents'], ['/docs/benchmarks', 'Benchmarks'], ['/use-cases/', 'Use cases'], ['/compare/', 'Comparisons']]],
  ['Learn', [['/blog/', 'Blog'], ['/glossary', 'Glossary'], ['/smarts-patterns', 'SMARTS patterns'], ['/tools/', 'Free tools']]],
  ['Project', [['/about', 'About'], ['/contact', 'Contact'], ['/privacy', 'Privacy'], ['/terms', 'Terms'], ['/llms.txt', 'llms.txt'], [REPO, 'GitHub']]],
];
const footerFor = (known) => `<footer class="foot">
  <p>mossflux is free and open source, MIT or Apache-2.0. Demo data: ChEMBL 37, CC BY-SA 3.0.</p>
  <nav aria-label="Footer">${FOOTER.map(([group, links]) => `<div><p>${group}</p><ul>${links.filter(([to]) => !/^\/[^.]*$/.test(to) || known.has(to)).map(([to, label]) =>
    `<li><a href="${to}">${label}</a></li>`).join('')}</ul></div>`).join('')}</nav>
</footer>`;

function docPage(d, i) {
  const prev = docs[i - 1], next = docs[i + 1];
  const image = shareImage(d);
  const [pageTitle, description] = SEARCH[d.url] ?? [seoTitle(d.title), d.description];
  const trail = [['mossflux', '/'], ['Docs', '/docs/'], ...(d.slug ? [[d.label, d.url]] : [])];
  const about = { url: d.url, title: d.title, description, date: d.date, image };
  const [h1, ...rest] = d.body.split(/(?<=<\/h1>\n)/);
  const toc = d.toc.length > 1 ? `<aside class="toc" aria-labelledby="toc-h"><p class="g" id="toc-h">On this page</p><ul>${d.toc.map((t) =>
    `<li class="d${t.depth}"><a href="#${t.id}">${esc(t.text)}</a></li>`).join('')}</ul></aside>` : '<div class="toc"></div>';
  return `${head({ title: pageTitle, description, url: d.url, image })}
${jsonLd(webPage({ ...about, trail }), breadcrumbs(trail), article({ ...about, type: 'TechArticle' }))}
<script src="${assets.get('docs.js')}" defer></script>
</head>
<body>
${topbar('/docs/')}
<div class="wrap">
  <nav class="side" aria-label="Docs">${sidebar(d)}</nav>
  <main id="main" tabindex="-1">
    <details class="mnav"><summary>${esc(d.label)}<span>Menu</span></summary><nav aria-label="Docs">${sidebar(d)}</nav></details>
    ${crumbs(trail)}
    <article class="prose">
${h1}<div class="acts"><button type="button" class="act wait" data-copy-md="${d.md}">Copy page</button><a class="act" href="${d.md}">Markdown</a><a class="act" href="${REPO}/edit/main/${d.src}">Edit</a></div>
${rest.join('')}
    </article>
    <nav class="pn" aria-label="Previous and next page">${prev ? `<a class="prev" href="${prev.url}"><span>Previous</span>${esc(prev.label)}</a>` : '<span></span>'}${next ? `<a class="next" href="${next.url}"><span>Next</span>${esc(next.label)}</a>` : '<span></span>'}</nav>
    <p class="upd">Updated ${d.date}</p>
  </main>
  ${toc}
</div>
${footer}
</body>
</html>
`;
}

// Every address of the site, for the footer and for titles of related pages.
const content = loadPages({ root: ROOT, facts, parts: { 'smarts-tables': smartsTables } });
const posts = readPosts(ROOT);
const titles = new Map([...docs.map((d) => [d.url, d.title]), ...STANDALONE.map((p) => [p.url, p.title]),
  ['/blog/', 'Blog'], ...posts.map((p) => [p.url, p.title]), ...content.map((p) => [p.url, p.h1])]);
const footer = footerFor(titles);

write('index.html', home.replace('<!-- json-ld -->', () => jsonLd(
  webPage({ url: '/', title: 'mossflux', description: /<meta name="description" content="([^"]*)"/.exec(home)[1], date: updated('site/index.html'), image: '/og.jpg', about: { '@id': `${ORIGIN}/#software` } }),
  program,
  sourceCode, faqPage('/', facts.product.faq.map(([question, answer]) => ({ question, html: new Marked().parseInline(answer) }))))).replace('<link rel="stylesheet" href="site.css">', () => `<style>${css['site.css']}</style>\n${ANALYTICS}`).replace('<!-- footer -->', () => footer));


docs.forEach((d, i) => {
  write(`${d.url === '/docs/' ? '/docs/index' : d.url}.html`, docPage(d, i));
});

write('404.html', `${head({ title: 'Page not found · mossflux', description: 'This page does not exist.', url: '/404', image: '/og.jpg', type: 'website' })}
<meta name="robots" content="noindex">
</head>
<body>
${topbar()}
<main id="main" class="lost" tabindex="-1">
  <h1>Page not found.</h1>
  <p>This page does not exist. Try the <a href="/docs/">docs</a> or the <a href="/">home page</a>.</p>
  <div id="closest"></div>
</main>
${footer}
</body>
</html>
`);

for (const p of standalone) {
  write(`${p.slug}.html`, `${head({ title: `${p.title} · mossflux`, description: p.description, url: p.url, image: '/og.jpg', type: 'website' })}
${jsonLd(webPage({ type: p.slug === 'contact' ? 'ContactPage' : 'WebPage', url: p.url, title: p.title, description: p.description, date: p.date }), p.slug === 'pricing' && program)}
</head>
<body>
${topbar()}
<main id="main" class="page" tabindex="-1">
  <article class="prose">
${p.body}
  </article>
${p.undated ? '' : `  <p class="upd">Last updated ${p.date}</p>\n`}</main>
${footer}
</body>
</html>
`);
}

const contentPages = buildPages(content, { write, esc, plain, head, topbar, footer, crumbs, css, script: (rel) => assets.get(rel), renderPage, updated, shareImage, titles });

write('smarts-patterns.txt', smartsFile);
write('smarts-patterns.csv', smartsCsv);

const blog = await buildBlog({ ROOT, posts, titles, write, esc, plain, head, topbar, footer, crumbs, css, assets, shiki, shareImage });

// ------------------------------------------------------------------ indexes

const copies = writeMarkdown(OUT, {
  origin: ORIGIN, write,
  sources: new Map([...docs, ...standalone, ...contentPages].filter((p) => p.markdown).map((p) => [p.url, p.markdown]).concat(blog.sources)),
});
const pageAt = (url) => copies.find((p) => p.url === url) ?? (() => { throw new Error(`llms.txt: no page ${url}`); })();
const firstSentence = (text) => /^.*?[.](?=\s|$)/.exec(text)?.[0] ?? text;
const llmsLink = (url, label) => {
  const p = pageAt(url);
  return `- [${label ?? p.title}](${ORIGIN}${markdownPath(url)}): ${firstSentence(p.description)}`;
};
write('llms.txt', `# mossflux

> ${facts.product.summary}

${keyFactsList()}

Every page has a Markdown copy at its address plus .md. All the docs in one file: ${ORIGIN}/llms-full.txt

## Start

${[llmsLink('/docs/agents', 'For coding agents'), llmsLink('/docs/', 'Get started'), llmsLink('/pricing')].join('\n')}

## Use

${['/docs/api', '/docs/cli', '/docs/deploy'].map((u) => llmsLink(u)).join('\n')}
- [OpenAPI](${ORIGIN}/openapi.json): the REST API as an OpenAPI 3.1 file.

## Optional

${['/docs/benchmarks', '/docs/correctness', '/docs/design', '/docs/security', '/docs/development'].map((u) => llmsLink(u)).join('\n')}
${['/tools/', '/smarts-patterns', '/glossary', '/compare/'].map((u) => llmsLink(u)).join('\n')}
- [Blog](${ORIGIN}/blog/index.md): ${blog.count} articles on molecular similarity, SMARTS and running mossflux.
- [Source](${REPO})
`);
write('llms-full.txt', [...docs, ...standalone].filter((p) => p.markdown).map((d) => `<!-- ${ORIGIN}${d.url} -->\n\n${d.markdown.trim()}\n`).join('\n\n'));

const urls = [{ url: '/', date: updated('site/index.html') }, ...docs, ...STANDALONE, ...contentPages, ...blog.urls];
write('sitemap.xml', `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${urls.map((u) => `  <url><loc>${ORIGIN}${u.url}</loc><lastmod>${u.date}</lastmod></url>`).join('\n')}
</urlset>
`);

write('_headers', `/*
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), microphone=(), geolocation=(), interest-cohort=()
  Content-Security-Policy: default-src 'self'; script-src 'self' https://api.micaforge.com; style-src 'self' 'unsafe-inline'; img-src 'self' data: https:; font-src 'self'; connect-src 'self' https://api.mossflux.com https://api.micaforge.com http://localhost:* http://127.0.0.1:*; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'

/assets/*
  Cache-Control: public, max-age=31536000, immutable

/*.md
  Content-Type: text/markdown; charset=utf-8

/blog/rss.xml
  Content-Type: application/rss+xml; charset=utf-8

/llms.txt
  Content-Type: text/plain; charset=utf-8

/llms-full.txt
  Content-Type: text/plain; charset=utf-8

/install.*
  Content-Type: text/plain; charset=utf-8
`);

// Removed pages, and addresses that assistants make up for a page with another name.
const MADE_UP = Object.entries({
  '/docs/': ['/start', '/quickstart', '/getting-started', '/install', '/documentation', '/docs/quickstart', '/docs/getting-started', '/docs/get-started', '/docs/install', '/docs/installation', '/docs/cli/install', '/installation', '/download', '/features'],
  '/docs/api': ['/api', '/api-reference', '/docs/rest', '/docs/rest-api', '/docs/api-reference', '/docs/grpc'],
  '/docs/api#mcp': ['/mcp', '/docs/mcp'],
  '/docs/agents': ['/agents', '/skill', '/skills', '/docs/ai', '/docs/ai-agents', '/docs/llms'],
  '/docs/cli': ['/cli', '/docs/command-line'],
  '/docs/deploy': ['/deploy', '/docs/docker', '/docs/kubernetes', '/docs/self-hosting', '/docs/configuration'],
  '/docs/benchmarks': ['/benchmarks', '/performance'],
  '/terms': ['/license', '/licence', '/docs/license'],
  '/openapi.json': ['/docs/openapi.json', '/api/openapi.json', '/swagger.json', '/openapi'],
  '/pricing': ['/plans', '/price', '/docs/pricing'],
  '/#demo': ['/demo'],
  '/#faq': ['/faq', '/docs/faq'],
  '/llms.txt': ['/docs/llms.txt', '/.well-known/llms.txt'],
}).flatMap(([to, from]) => from.map((f) => [f, to]));
const redirects = `/docs/changelog /docs/ 301
/docs/changelog/ /docs/ 301
/docs/changelog.md /docs/index.md 301
/docs.md /docs/index.md 301
/blog.md /blog/index.md 301
/home.md /index.md 301
/agents.md /docs/agents.md 301
/skill.md /docs/agents.md 301
/changelog https://github.com/loruorg/mossflux/releases 301
${MADE_UP.map(([from, to]) => `${from} ${to} 301`).join('\n')}
`;
write('_redirects', redirects);

checkSite(OUT, { origin: ORIGIN, redirects: new Map(redirects.trim().split('\n').map((l) => l.split(' ').slice(0, 2))) });

fs.rmSync(DIST, { recursive: true, force: true });
fs.renameSync(OUT, DIST);
console.log(`built dist/: ${docs.length} doc pages, ${contentPages.length} content pages, ${blog.count} blog posts, ${assets.size} hashed assets`);
