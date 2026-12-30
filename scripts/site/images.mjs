// The images of the blog: their size, a smaller copy for narrow columns, and a
// share image. Results are cached by content in scripts/site/.cache.
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import sharp from 'sharp';

const CACHE = path.join(import.meta.dirname, '.cache', 'images');
/** The text column of an article is at most 40rem wide. */
const SMALL = 768;
const SIZES = '(max-width: 720px) calc(100vw - 40px), 640px';

async function cached(input, name, make) {
  const file = path.join(CACHE, `${crypto.createHash('sha256').update(input).digest('hex').slice(0, 20)}-${name}`);
  if (!fs.existsSync(file)) {
    fs.mkdirSync(CACHE, { recursive: true });
    fs.writeFileSync(`${file}.${process.pid}`, await make(sharp(input)));
    fs.renameSync(`${file}.${process.pid}`, file);
  }
  return fs.readFileSync(file);
}

/**
 * Prepares the images at these site addresses.
 * @returns {Promise<Map<string, { attributes: string, share: string }>>} by address: the
 *   attributes of an <img> after src, and the address of a 1200x630 JPEG
 */
export async function prepareImages(urls, { root, write }) {
  const images = new Map();
  for (const url of new Set(urls)) {
    const file = path.join(root, url);
    if (!url.startsWith('/blog/') || !fs.existsSync(file)) { continue; }
    const input = fs.readFileSync(file);
    const { width, height } = await sharp(input).metadata();
    let attributes = ` width="${width}" height="${height}"`;
    const base = url.replace(/\.\w+$/, '');
    if (width > SMALL * 1.2) {
      const small = `${base}-${SMALL}.webp`;
      write(small, await cached(input, `${SMALL}.webp`, (image) => image.resize({ width: SMALL }).webp({ quality: 78 }).toBuffer()));
      attributes += ` srcset="${small} ${SMALL}w, ${url} ${width}w" sizes="${SIZES}"`;
    }
    const share = `/og${base}.jpg`;
    write(share, await cached(input, 'share.jpg', (image) => image.resize(1200, 630, { fit: 'cover' }).jpeg({ quality: 82 }).toBuffer()));
    images.set(url, { attributes, share });
  }
  return images;
}
