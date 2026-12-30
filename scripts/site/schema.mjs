// Structured data (JSON-LD). Every page prints one graph. The site, the maker
// and the program are single nodes that the pages point to by @id. The blog
// articles use the same @id values in their own schema_json.
export const ORIGIN = 'https://mossflux.com';
const REPO = 'https://github.com/loruorg/mossflux';
const ref = (id) => ({ '@id': `${ORIGIN}/#${id}` });

const ORGANIZATION = {
  '@type': 'Organization', ...ref('organization'), name: 'mossflux', legalName: 'Internet Technology Services LLC', url: `${ORIGIN}/`,
  logo: { '@type': 'ImageObject', url: `${ORIGIN}/apple-touch-icon.png`, width: 180, height: 180 },
  email: 'contact@mossflux.com',
  sameAs: [REPO, 'https://hub.docker.com/r/loruorg/mossflux', 'https://crates.io/crates/mossflux-cli'],
};
const WEBSITE = {
  '@type': 'WebSite', ...ref('website'), name: 'mossflux', url: `${ORIGIN}/`, inLanguage: 'en', publisher: ref('organization'),
};

/** The program, for the home page and the pricing page. */
export const software = ({ version, description }) => ({
  '@type': 'SoftwareApplication', ...ref('software'), name: 'mossflux', url: `${ORIGIN}/`, description,
  applicationCategory: 'DeveloperApplication', applicationSubCategory: 'Cheminformatics',
  operatingSystem: 'Linux, macOS, Docker', softwareVersion: version,
  isAccessibleForFree: true, offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
  license: ['https://spdx.org/licenses/MIT.html', 'https://spdx.org/licenses/Apache-2.0.html'],
  downloadUrl: 'https://hub.docker.com/r/loruorg/mossflux', softwareHelp: `${ORIGIN}/docs/`,
  image: `${ORIGIN}/og.jpg`, author: ref('organization'), publisher: ref('organization'),
});

/** The code, for the home page. */
export const sourceCode = {
  '@type': 'SoftwareSourceCode', ...ref('code'), name: 'mossflux', codeRepository: REPO, programmingLanguage: 'Rust',
  license: 'https://spdx.org/licenses/MIT.html', targetProduct: ref('software'),
};

/** A breadcrumb trail: [[name, address], ...], from the home page to this page. */
export const breadcrumbs = (trail) => ({
  '@type': 'BreadcrumbList', '@id': `${ORIGIN}${trail.at(-1)[1]}#breadcrumbs`,
  itemListElement: trail.map(([name, url], i) => ({ '@type': 'ListItem', position: i + 1, name, item: ORIGIN + url })),
});

export const webPage = ({ type = 'WebPage', url, title, description, date, image, trail, ...more }) => ({
  '@type': type, '@id': `${ORIGIN}${url}#webpage`, url: ORIGIN + url, name: title, description, inLanguage: 'en',
  isPartOf: ref('website'), ...(date ? { dateModified: date } : {}),
  ...(image ? { primaryImageOfPage: { '@type': 'ImageObject', url: ORIGIN + image } } : {}),
  ...(trail ? { breadcrumb: { '@id': `${ORIGIN}${trail.at(-1)[1]}#breadcrumbs` } } : {}), ...more,
});

export const article = ({ type = 'Article', url, title, description, date, published, image }) => ({
  '@type': type, '@id': `${ORIGIN}${url}#article`, headline: title, description, url: ORIGIN + url, inLanguage: 'en',
  ...(published ? { datePublished: published } : {}), dateModified: date, image: ORIGIN + image,
  author: ref('organization'), publisher: ref('organization'), about: ref('software'), mainEntityOfPage: { '@id': `${ORIGIN}${url}#webpage` },
});

/** faq: [{ question, html }] */
export const faqPage = (url, faq) => ({
  '@type': 'FAQPage', '@id': `${ORIGIN}${url}#faq`, isPartOf: { '@id': `${ORIGIN}${url}#webpage` },
  mainEntity: faq.map((f) => ({ '@type': 'Question', name: f.question, acceptedAnswer: { '@type': 'Answer', text: f.html } })),
});

/** terms: [{ id, name, description }] */
export const definedTerms = (url, name, terms) => ({
  '@type': 'DefinedTermSet', '@id': `${ORIGIN}${url}#terms`, name, url: ORIGIN + url,
  hasDefinedTerm: terms.map((t) => ({ '@type': 'DefinedTerm', '@id': `${ORIGIN}${url}#${t.id}`, name: t.name, description: t.description, url: `${ORIGIN}${url}#${t.id}` })),
});

export const jsonLd = (...nodes) => `<script type="application/ld+json">${
  JSON.stringify({ '@context': 'https://schema.org', '@graph': [WEBSITE, ORGANIZATION, ...nodes.filter(Boolean)] }).replace(/</g, '\\u003c')}</script>`;

/** A page title for the search results: the name of the site goes last, and only when there is room. */
export const seoTitle = (t) => (/mossflux/i.test(t) || t.length > 49 ? t : `${t} · mossflux`);
