// The blog: one page per post in blog/{slug}.md, the index (newest first, 20
// per page), one page per topic, an RSS feed, and the URLs for the sitemap.
// Files in blog/{slug}/ (images) are served at /blog/{slug}/.
// Front matter: title, description, publishDate (YYYY-MM-DD), and optionally
// updatedDate, tags, faq [{question, answer}], author, image, image_alt and
// schema_json (escaped JSON-LD, printed as is). Other keys are ignored.
import fs from 'node:fs';
import path from 'node:path';
import { Marked, Renderer } from 'marked';
import markedFootnote from 'marked-footnote';
import GithubSlugger from 'github-slugger';
import { bundledLanguages } from 'shiki';
import YAML from 'yaml';
import { prepareImages } from './images.mjs';
import { ORIGIN, breadcrumbs, jsonLd, seoTitle, webPage } from './schema.mjs';
import { escapeLinks } from './links.ts';

const PER_PAGE = 20;
const WPM = 230;

// Each post belongs to the first topic whose `match` finds something in its
// slug. The last topic takes the rest. New posts need no change here. `pages` are
// linked from every post of the topic.
const TOPICS = [
  { slug: 'search-tools', pages: ['/compare/', '/docs/benchmarks'], label: 'Search tools', title: 'Molecular search tools compared', match: /fpsim2|chemfp-similarity|vs-chemfp|vs-rdkit|alternatives|software|license/,
    description: 'RDKit, chemfp, FPSim2, Arthor and mossflux side by side: what each tool searches, how fast, under which license, and which one fits a job.',
    intro: 'Which program should search your compound library? These articles compare RDKit, chemfp, FPSim2, Arthor and mossflux. The [benchmarks](/docs/benchmarks) have the measured speed, with the machine and the data of each run, and the [comparison pages](/compare/) put the facts in tables.' },
  { slug: 'servers', pages: ['/docs/api', '/docs/deploy'], label: 'APIs and MCP', title: 'Molecular search servers, APIs and MCP', match: /mcp|api|docker|server|service|deployment|self-hosted/,
    description: 'Serve molecular similarity and substructure search over REST, gRPC or MCP: setup, sizing, Docker and Kubernetes, and access for AI agents.',
    intro: 'How to put molecular search behind an address that a web app, a script or an AI agent can call. The [API reference](/docs/api) lists each request field, and [Deploy](/docs/deploy) has the Docker and Kubernetes files.' },
  { slug: 'chembl', pages: ['/tools/molecular-formula-search', '/docs/'], label: 'ChEMBL', title: 'Searching ChEMBL on your own computer', match: /chembl/,
    description: 'Search ChEMBL by similarity, substructure or SMILES on your own machine: the files to download, the memory you need and the commands.',
    intro: 'ChEMBL 37 has 2.9 million compounds, and one SMILES file holds them all. These articles show how to search it locally. To try a search first, use the [demo](/#demo), which runs on the same data.' },
  { slug: 'smarts', pages: ['/smarts-patterns', '/tools/smiles-to-structure'], label: 'SMARTS', title: 'SMARTS and substructure search', match: /smarts|smiles|substructure|subgraph/,
    description: 'Write SMARTS patterns that match what you mean, find functional groups, and keep substructure search exact and inside a deadline.',
    intro: 'How to write a SMARTS pattern that finds the right molecules and no others, and what a substructure search does with it. The [SMARTS patterns page](/smarts-patterns) has 74 tested patterns with their counts in ChEMBL 37.' },
  { slug: 'fingerprints', pages: ['/tools/tanimoto-calculator', '/glossary'], label: 'Fingerprints', title: 'Molecular fingerprints: Morgan, ECFP4 and FPS files', match: /fingerprint|morgan|ecfp|fps/,
    description: 'Morgan and ECFP fingerprints explained: radius, width, folding, salts, FPS files, and why two toolkits give different bits for one molecule.',
    intro: 'A similarity score depends on the fingerprint behind it. These articles explain Morgan and ECFP fingerprints, their settings, and what changes when you move them between programs. Short definitions are in the [glossary](/glossary).' },
  { slug: 'similarity', pages: ['/tools/tanimoto-calculator', '/docs/benchmarks'], label: 'Similarity', title: 'Similarity search and Tanimoto scores', match: /./,
    description: 'Tanimoto, Dice and cosine scores, how to choose a cutoff, and how an index makes similarity search fast without losing a hit.',
    intro: 'What a Tanimoto score says about two molecules, where to put the cutoff, and how a search can skip most of a library and still return every hit. The [Tanimoto calculator](/tools/tanimoto-calculator) scores two molecules in the browser.' },
];

const local = (href) => {
  if (/^([a-z][a-z0-9+.-]*:|#|\/\/|\/)/i.test(href)) { return href; }
  return path.posix.join('/blog/', href).replace(/\.mdx?(?=$|#)/, '');
};

/** The posts, newest first: front matter and Markdown body. */
export function readPosts(ROOT) {
  const dir = path.join(ROOT, 'blog');
  const files = fs.existsSync(dir) ? fs.readdirSync(dir).filter((f) => /^[^._].*\.mdx?$/.test(f)) : [];
  const day = (v, file, key) => {
    if (v instanceof Date) { v = v.toISOString(); }
    const m = /^(\d{4})-(\d{2})-(\d{2})/.exec(String(v ?? '').trim());
    const d = m && new Date(`${m[0]}T00:00:00Z`);
    if (!d || Number.isNaN(d.getTime()) || d.toISOString().slice(0, 10) !== m[0]) { throw new Error(`blog/${file}: ${key} must be YYYY-MM-DD`); }
    return m[0];
  };
  const str = (v) => (typeof v === 'string' ? v.trim() : typeof v === 'number' ? String(v) : '');

  return files.map((file) => {
    const slug = file.replace(/\.mdx?$/, '');
    if (!/^[a-z0-9][a-z0-9._-]*$/i.test(slug) || slug === 'index') { throw new Error(`blog/${file}: the file name is not a usable slug`); }
    const raw = fs.readFileSync(path.join(dir, file), 'utf8').replace(/^\uFEFF/, '').replace(/\r\n?/g, '\n');
    const fm = /^---\n([\s\S]*?)\n---[ \t]*(?:\n|$)/.exec(raw);
    if (!fm) { throw new Error(`blog/${file}: no front matter`); }
    const data = YAML.parse(fm[1]) ?? {};
    const body = raw.slice(fm[0].length);
    const title = str(data.title);
    if (!title) { throw new Error(`blog/${file}: no title`); }
    const tags = (Array.isArray(data.tags) ? data.tags : typeof data.tags === 'string' ? data.tags.split(',') : []).map(str).filter(Boolean);
    const faq = (Array.isArray(data.faq) ? data.faq : [])
      .map((f) => ({ question: str(f?.question), answer: str(f?.answer) }))
      .filter((f) => f.question && f.answer);
    const date = day(data.publishDate, file, 'publishDate');
    const updatedDate = data.updatedDate ? day(data.updatedDate, file, 'updatedDate') : '';
    return {
      file, slug, title, body, tags, faq, date,
      updated: updatedDate > date ? updatedDate : '',
      description: str(data.description),
      author: str(data.author),
      image: str(data.image) ? local(str(data.image)) : '',
      imageAlt: str(data.image_alt),
      schema: str(data.schema_json),
      url: `/blog/${slug}`,
      topic: TOPICS.find((t) => t.match.test(slug)),
    };
  }).sort((a, b) => b.date.localeCompare(a.date) || (b.updated || b.date).localeCompare(a.updated || a.date) || a.title.localeCompare(b.title));
}

export async function buildBlog({ ROOT, posts, titles, write, esc, plain, head, topbar, footer, crumbs, css, assets, shiki, shareImage }) {
  const dir = path.join(ROOT, 'blog');
  const abs = (u) => (/^https?:\/\//i.test(u) ? u : ORIGIN + u);
  const human = (d) => new Date(`${d}T00:00:00Z`).toLocaleDateString('en-US', { year: 'numeric', month: 'long', day: 'numeric', timeZone: 'UTC' });
  const time = (d) => `<time datetime="${d}">${human(d)}</time>`;
  // Inline images need no share image of their own, but the few extra files cost nothing.
  const images = await prepareImages(posts.flatMap((p) => [p.image, ...[...p.body.matchAll(/!\[[^\]]*\]\(([^)\s]+)/g)].map((m) => local(m[1]))]).filter(Boolean), { root: ROOT, write });
  const size = (src) => images.get(src)?.attributes ?? '';

  // Code languages the posts use, loaded once into the shared highlighter.
  const langs = new Set(posts.flatMap((p) => [...p.body.matchAll(/^\s*(?:```|~~~)\s*([\w+#-]+)/gm)].map((m) => m[1].toLowerCase())).filter((l) => bundledLanguages[l]));
  for (const l of langs) { await shiki.loadLanguage(l); }

  // ------------------------------------------------------------------ render

  function markdown(md, slugger) {
    let section = '';
    const marked = new Marked({
      gfm: true,
      renderer: {
        heading({ tokens, depth }) {
          const inner = this.parser.parseInline(tokens);
          const level = Math.max(depth, 2); // the title is the only H1
          const id = slugger.slug(plain(inner));
          section = plain(inner);
          return `<h${level} id="${id}"><a class="h" href="#${id}">${inner}</a></h${level}>\n`;
        },
        link({ raw, href, title: t, tokens }) {
          // A SMARTS branch in the text, such as [CX3](=[OX1]), looks like a link.
          if (!/^(https?:|mailto:|[/#])/i.test(href) && !fs.existsSync(path.join(ROOT, local(href)))) { return esc(raw); }
          return `<a href="${esc(local(href))}"${t ? ` title="${esc(t)}"` : ''}>${this.parser.parseInline(tokens)}</a>`;
        },
        image({ href, title: t, text }) {
          return `<img src="${esc(local(href))}" alt="${esc(text)}"${size(local(href))}${t ? ` title="${esc(t)}"` : ''} loading="lazy" decoding="async">`;
        },
        code({ text, lang }) {
          const l = (lang || '').trim().toLowerCase();
          const html = shiki.codeToHtml(text.replace(/\n$/, ''), { lang: langs.has(l) ? l : 'text', theme: 'mossflux' })
            .replace(/^<pre[^>]*>/, '<pre class="code">');
          return `<div class="cb">${html}</div>\n`;
        },
        table(token) {
          return `<div class="table" role="region" aria-label="${esc(section || 'Post')} table">${Renderer.prototype.table.call(this, token)}</div>\n`;
        },
      },
    }).use(markedFootnote({ description: 'Notes' }));
    return marked.parse(md);
  }

  // A footnote reference with no definition would show as "[^c1]": drop it.
  function dropOrphanRefs(md) {
    const defined = new Set([...md.matchAll(/^\[\^([^\]\s]+)\]:/gm)].map((m) => m[1]));
    let fenced = false;
    return md.split('\n').map((line) => {
      if (/^\s*(```|~~~)/.test(line)) { fenced = !fenced; }
      return fenced ? line : line.replace(/\[\^([^\]\s]+)\](?!:)/g, (all, id) => (defined.has(id) ? all : ''));
    }).join('\n');
  }

  for (const p of posts) {
    const slugger = new GithubSlugger();
    p.html = markdown(dropOrphanRefs(p.body), slugger);
    if (!p.description) {
      const first = new Marked().lexer(p.body).find((t) => t.type === 'paragraph');
      p.description = first ? plain(new Marked().parseInline(first.text)).replace(/\s+/g, ' ').trim().slice(0, 160) : p.title;
    }
    const words = plain(p.html).split(/\s+/).filter(Boolean).length + p.faq.reduce((n, f) => n + `${f.question} ${f.answer}`.split(/\s+/).length, 0);
    p.minutes = Math.max(1, Math.round(words / WPM));
    p.words = words;
    if (p.faq.length) {
      const id = slugger.slug('FAQ');
      for (const f of p.faq) { f.html = markdown(f.answer, slugger).trim(); }
      p.faqHtml = `<section class="faq" aria-labelledby="${id}"><h2 id="${id}"><a class="h" href="#${id}">FAQ</a></h2>\n${p.faq.map((f) =>
        `<h3>${esc(f.question)}</h3>\n${f.html}`).join('\n')}</section>\n`;
    }
  }
  // ------------------------------------------------------------------ pages

  const blogCss = `<style>${css['blog.css']}</style>`;
  const rss = `<link rel="alternate" type="application/rss+xml" title="mossflux blog" href="${ORIGIN}/blog/rss.xml">`;
  const tagList = (tags) => (tags.length ? `<ul class="tags" aria-label="Tags">${tags.map((t) => `<li>${esc(t)}</li>`).join('')}</ul>` : '');
  const ld = (o) => `<script type="application/ld+json">${JSON.stringify(o).replace(/</g, '\\u003c')}</script>`;
  const topicUrl = (t) => `/blog/topics/${t.slug}`;
  const cta = `<aside class="cta" aria-labelledby="cta-h">
  <p class="cta-h" id="cta-h">Exact search at billions of molecules per second</p>
  <p>mossflux runs Tanimoto similarity and SMARTS substructure search in Rust. Every result matches a brute-force scan.</p>
  <p class="cta-a"><a class="btn hi" href="/#demo">Try the demo</a><a class="btn" href="/docs/">Read the docs</a></p>
</aside>`;

  // The next 3 posts of the topic, in a circle, so that old posts get links too.
  function related(p) {
    const same = posts.filter((o) => o.topic === p.topic);
    const at = same.indexOf(p);
    return [...same.slice(at + 1), ...same.slice(0, at)].slice(0, 3);
  }

  // The pages of the post's topic, and the comparison of each program that its address names.
  const useful = (p) => [
    ...[...titles.keys()].filter((url) => /^\/(compare|alternatives)\/./.test(url) && p.slug.split('-').includes(url.split('/')[2])),
    ...p.topic.pages,
  ].map((url) => {
    if (!titles.has(url)) { throw new Error(`blog.mjs: the topic ${p.topic.slug} links to ${url}, which does not exist`); }
    return `<li><a href="${url}">${esc(titles.get(url))}</a></li>`;
  }).join('');

  const card = (p, h = 'h2') => `<li class="post">
  <p class="meta">${time(p.date)}<span>${p.minutes} min read</span></p>
  <${h} class="pt"><a href="${p.url}">${esc(p.title)}</a></${h}>
  <p class="pd">${esc(p.description)}</p>
  ${tagList(p.tags)}
</li>`;

  for (const p of posts) {
    const share = images.get(p.image)?.share || p.image || shareImage(p, 'blog', `/og${p.url}.jpg`);
    const people = p.author ? { '@type': 'Person', name: p.author } : { '@type': 'Organization', name: 'mossflux', url: `${ORIGIN}/` };
    const schema = p.schema
      ? `<script type="application/ld+json">${p.schema.replace(/</g, '\\u003c')}</script>`
      : ld([
        { '@context': 'https://schema.org', '@type': 'BlogPosting', headline: p.title, description: p.description,
          url: ORIGIN + p.url, mainEntityOfPage: ORIGIN + p.url, datePublished: p.date, dateModified: p.updated || p.date,
          image: abs(share), author: people, publisher: { '@type': 'Organization', name: 'mossflux', url: `${ORIGIN}/` },
          ...(p.tags.length ? { keywords: p.tags.join(', ') } : {}), wordCount: p.words, inLanguage: 'en',
          isPartOf: { '@type': 'Blog', name: 'mossflux blog', url: `${ORIGIN}/blog/` } },
        ...(p.faq.length ? [{ '@context': 'https://schema.org', '@type': 'FAQPage', mainEntity: p.faq.map((f) => ({
          '@type': 'Question', name: f.question, acceptedAnswer: { '@type': 'Answer', text: f.html } })) }] : []),
      ]);
    const trail = [['mossflux', '/'], ['Blog', '/blog/'], [p.topic.label, topicUrl(p.topic)], [p.title, p.url]];
    const more = related(p);
    write(`${p.url}.html`, `${head({ title: seoTitle(p.title), description: p.description, url: p.url, image: share,
      imageAlt: p.image ? p.imageAlt || p.title : p.title, imageSize: !p.image || images.has(p.image) })}
${blogCss}
<meta property="article:published_time" content="${p.date}">
${p.updated ? `<meta property="article:modified_time" content="${p.updated}">\n` : ''}${p.tags.map((t) => `<meta property="article:tag" content="${esc(t)}">\n`).join('')}${rss}
${schema}
${ld({ '@context': 'https://schema.org', ...breadcrumbs(trail) })}
<script src="${assets.get('docs.js')}" defer></script>
</head>
<body>
${topbar('/blog/')}
<main id="main" class="blog" tabindex="-1">
  ${crumbs(trail)}
  <article class="prose">
    <h1>${esc(p.title)}</h1>
    <p class="meta">${time(p.date)}${p.updated ? `<span>Updated ${time(p.updated)}</span>` : ''}<span>${p.minutes} min read</span>${p.author ? `<span>By ${esc(p.author)}</span>` : ''}</p>
    ${tagList(p.tags)}
${p.image ? `<figure class="hero"><img src="${esc(p.image)}" alt="${esc(p.imageAlt)}"${size(p.image)} fetchpriority="high" decoding="async"></figure>\n` : ''}${p.html}${p.faqHtml || ''}
  </article>
  ${cta}
${more.length ? `  <section class="more" aria-labelledby="more-h"><h2 id="more-h">More on ${esc(p.topic.label)}</h2><ul class="posts">${more.map((o) => card(o, 'h3')).join('')}</ul><ul class="links">${useful(p)}<li><a href="${topicUrl(p.topic)}">All articles: ${esc(p.topic.title)}</a></li></ul></section>\n` : ''}</main>
${footer}
</body>
</html>
`);
  }

  // Index pages: /blog/, then /blog/page/2 and on.
  const pages = Math.max(1, Math.ceil(posts.length / PER_PAGE));
  const pageUrl = (n) => (n === 1 ? '/blog/' : `/blog/page/${n}`);
  for (let n = 1; n <= pages; n++) {
    const list = posts.slice((n - 1) * PER_PAGE, n * PER_PAGE);
    const title = `Blog: molecular similarity and SMARTS search${n === 1 ? '' : `, page ${n}`} · mossflux`;
    const description = `Articles on molecular similarity search, SMARTS patterns, fingerprints, ChEMBL and chemistry search APIs, with commands you can run.${n === 1 ? '' : ` Page ${n} of ${pages}.`}`;
    const pn = pages > 1 ? `<nav class="pn" aria-label="Pages">${n > 1 ? `<a class="prev" href="${pageUrl(n - 1)}"><span>Previous</span>Newer posts</a>` : '<span></span>'}${n < pages ? `<a class="next" href="${pageUrl(n + 1)}"><span>Next</span>Older posts</a>` : '<span></span>'}</nav>` : '';
    write(n === 1 ? '/blog/index.html' : `${pageUrl(n)}.html`, `${head({ title, description, url: pageUrl(n), image: '/og.jpg', type: 'website' })}
${blogCss}
${posts.length ? '' : '<meta name="robots" content="noindex">\n'}${n > 1 ? `<link rel="prev" href="${ORIGIN}${pageUrl(n - 1)}">\n` : ''}${n < pages ? `<link rel="next" href="${ORIGIN}${pageUrl(n + 1)}">\n` : ''}${rss}
${jsonLd({ '@type': 'Blog', '@id': `${ORIGIN}/blog/#blog`, name: 'mossflux blog', url: `${ORIGIN}/blog/`, description, publisher: { '@id': `${ORIGIN}/#organization` } })}
</head>
<body>
${topbar('/blog/')}
<main id="main" class="blog" tabindex="-1">
  <header class="bh"><h1>Blog${n > 1 ? `<span>Page ${n}</span>` : ''}</h1><a class="act" href="/blog/rss.xml">RSS</a></header>
  <nav class="topics" aria-label="Topics"><ul>${TOPICS.map((t) => `<li><a href="${topicUrl(t)}">${esc(t.title)}</a></li>`).join('')}</ul></nav>
  ${list.length ? `<ul class="posts">${list.map((p) => card(p)).join('')}</ul>` : '<p class="none">No posts yet.</p>'}
  ${pn}
</main>
${footer}
</body>
</html>
`);
  }

  // Topic pages: every post of a topic.
  const topics = TOPICS.map((t) => {
    const list = posts.filter((p) => p.topic === t);
    const date = list.map((p) => p.updated || p.date).sort().at(-1);
    const url = topicUrl(t);
    const trail = [['mossflux', '/'], ['Blog', '/blog/'], [t.label, url]];
    write(`${url}.html`, `${head({ title: seoTitle(t.title), description: t.description, url, image: '/og.jpg', type: 'website' })}
${blogCss}
${jsonLd(webPage({ type: 'CollectionPage', url, title: t.title, description: t.description, date, trail }), breadcrumbs(trail))}
</head>
<body>
${topbar('/blog/')}
<main id="main" class="blog" tabindex="-1">
  ${crumbs(trail)}
  <article class="prose"><h1>${esc(t.title)}</h1>${markdown(t.intro, new GithubSlugger())}</article>
  <ul class="posts">${list.map((p) => card(p)).join('')}</ul>
</main>
${footer}
</body>
</html>
`);
    return { url, date, title: t.title, description: t.description };
  });

  // RSS 2.0, newest 50 posts.
  const rfc822 = (d) => new Date(`${d}T00:00:00Z`).toUTCString();
  const x = (s) => String(s).replace(/[&<>]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' })[c]);
  write('/blog/rss.xml', `<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom">
<channel>
  <title>mossflux blog</title>
  <link>${ORIGIN}/blog/</link>
  <description>Articles on exact molecular similarity and substructure search.</description>
  <language>en</language>
  <atom:link href="${ORIGIN}/blog/rss.xml" rel="self" type="application/rss+xml"/>
${posts.length ? `  <lastBuildDate>${rfc822(posts.map((p) => p.updated || p.date).sort().at(-1))}</lastBuildDate>\n` : ''}${posts.slice(0, 50).map((p) => `  <item>
    <title>${x(p.title)}</title>
    <link>${ORIGIN}${p.url}</link>
    <guid isPermaLink="true">${ORIGIN}${p.url}</guid>
    <pubDate>${rfc822(p.date)}</pubDate>
    <description>${x(p.description)}</description>
${p.tags.map((t) => `    <category>${x(t)}</category>\n`).join('')}  </item>
`).join('')}</channel>
</rss>
`);

  // Images and other files committed next to the posts: blog/{slug}/...
  function copy(rel) {
    for (const e of fs.readdirSync(path.join(dir, rel), { withFileTypes: true })) {
      const r = path.posix.join(rel, e.name);
      if (e.name.startsWith('.')) { continue; }
      if (e.isDirectory()) { copy(r); } else if (rel && !/\.mdx?$/.test(e.name)) { write(`/blog/${r}`, fs.readFileSync(path.join(dir, r))); }
    }
  }
  if (fs.existsSync(dir)) { copy(''); }

  return {
    count: posts.length,
    // The index joins the sitemap only once a post exists.
    urls: posts.length ? [{ url: '/blog/', date: posts.map((p) => p.updated || p.date).sort().at(-1) }, ...topics, ...posts.map((p) => ({ url: p.url, date: p.updated || p.date }))] : [],
    // The Markdown source of each post and index page, for its copy. The first
    // index lists every post.
    sources: [
      ...Array.from({ length: pages }, (_, i) => [pageUrl(i + 1), `# Blog${i ? `, page ${i + 1}` : ''}\n\n${
        (i ? posts.slice(i * PER_PAGE, (i + 1) * PER_PAGE) : posts).map((p) => `- [${p.title}](${p.url}): ${escapeLinks(p.description)}`).join('\n')}`]),
      ...posts.map((p) => [p.url, [
        `# ${p.title}`, escapeLinks(p.description), dropOrphanRefs(p.body).trim(),
        ...(p.faq.length ? ['## FAQ', ...p.faq.map((f) => `### ${f.question}\n\n${f.answer}`)] : []),
      ].join('\n\n')]),
    ],
  };
}
