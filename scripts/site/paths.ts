/** The address of a page's Markdown copy, for the build and for the Worker. */
export const markdownPath = (url: string): string => (url.endsWith('/') ? `${url}index.md` : `${url}.md`);
