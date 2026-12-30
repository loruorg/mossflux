/** The address of a page's Markdown copy, for the build and for the Worker. */
export const markdownPath = (url: string): string => (url.endsWith('/') ? `${url}index.md` : `${url}.md`);

/** Plain text for a Markdown line. The SMARTS "[CX3](=[OX1])" must not read as a link. */
export const escapeLinks = (text: string): string => text.replace(/\]\(/g, ']\\(');
