// Tells Bing and the other IndexNow search engines which pages a deploy added or
// changed: the URLs of dist/sitemap.xml that the live sitemap did not have, or had
// with an older date. The publisher of the blog posts sends those itself.
//
//   node scripts/site/indexnow.mjs save FILE              before the deploy
//   node scripts/site/indexnow.mjs send FILE [--dry-run]  after the deploy
import fs from 'node:fs';
import path from 'node:path';

const ORIGIN = 'https://mossflux.com';
// Public by design: site/<key>.txt proves that the sender owns the site.
const KEY = 'ec87e99d8ef0b7d40a0b954c95c8332c';

const [command, file, flag] = process.argv.slice(2);
const pages = (xml) => new Map([...xml.matchAll(/<loc>([^<]+)<\/loc><lastmod>([^<]+)<\/lastmod>/g)]
  .map(([, url, day]) => [url, day])
  .filter(([url]) => !url.startsWith(`${ORIGIN}/blog/`)));

if (command === 'save' && file) {
  const res = await fetch(`${ORIGIN}/sitemap.xml`, { signal: AbortSignal.timeout(20_000) });
  if (!res.ok) { throw new Error(`The live sitemap answered HTTP ${res.status}`); }
  fs.writeFileSync(file, await res.text());
} else if (command === 'send' && file) {
  const before = pages(fs.readFileSync(file, 'utf8'));
  const built = pages(fs.readFileSync(path.resolve(import.meta.dirname, '../../dist/sitemap.xml'), 'utf8'));
  const urlList = [...built].filter(([url, day]) => !before.has(url) || day > before.get(url)).map(([url]) => url);
  console.log(`${urlList.length} of ${built.size} pages are new or changed`);
  for (const url of urlList) { console.log(`  ${url}`); }
  if (urlList.length > 0 && flag !== '--dry-run') {
    const res = await fetch('https://api.indexnow.org/indexnow', {
      method: 'POST',
      headers: { 'content-type': 'application/json; charset=utf-8' },
      body: JSON.stringify({ host: new URL(ORIGIN).host, key: KEY, keyLocation: `${ORIGIN}/${KEY}.txt`, urlList }),
      signal: AbortSignal.timeout(20_000),
    });
    if (!res.ok) { throw new Error(`IndexNow answered HTTP ${res.status}`); }
  }
} else {
  throw new Error('Usage: indexnow.mjs save FILE | send FILE [--dry-run]');
}
