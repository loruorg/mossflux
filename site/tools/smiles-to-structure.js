// Draws SMILES as 2D structures. Everything runs in the browser.
import { $, draw, el, onSubmit, readLines, save } from './lib/ui.js';

const svgText = async (smiles, size) => {
  const svg = await draw(smiles, { ink: '#000', ...size });
  svg.setAttribute('xmlns', 'http://www.w3.org/2000/svg');
  return new XMLSerializer().serializeToString(svg);
};

async function savePng(name, smiles) {
  const width = 1280, height = 880;
  const image = new Image(width, height);
  image.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(await svgText(smiles, { width, height }))}`;
  await image.decode();
  const canvas = el('canvas', { width, height });
  const context = canvas.getContext('2d');
  context.fillStyle = '#fff';
  context.fillRect(0, 0, width, height);
  context.drawImage(image, 0, 0, width, height);
  canvas.toBlob((blob) => save(`${name}.png`, blob));
}

onSubmit($('tool'), async () => {
  const cards = await Promise.all(readLines($('smiles').value, 50).map(async ({ smiles, name }, i) => {
    const file = (name || `structure-${i + 1}`).replace(/[^\w-]+/g, '-');
    const caption = el('figcaption', {}, name || smiles);
    let picture;
    try { picture = await draw(smiles); } catch (e) { return el('figure', {}, el('p', {}, e.message), caption); }
    const svg = el('button', { type: 'button' }, 'SVG');
    svg.onclick = async () => save(`${file}.svg`, await svgText(smiles), 'image/svg+xml');
    const png = el('button', { type: 'button' }, 'PNG');
    png.onclick = () => savePng(file, smiles);
    for (const b of [svg, png]) { b.setAttribute('aria-label', `Download ${b.textContent} of ${name || smiles}`); }
    return el('figure', {}, picture, caption, el('div', { class: 'row' }, svg, png));
  }));
  $('out').replaceChildren(...cards);
});
