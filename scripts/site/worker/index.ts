/**
 * The Worker in front of the static files of mossflux.com. dist/ answers every
 * request, and `_redirects`, `_headers` and 404.html keep their meaning.
 * `run_worker_first` in wrangler.jsonc names the paths that come through here.
 */
import { countAgent } from './agents.ts';
import { type Assets, forReader } from './readers.ts';

export interface Env {
  ASSETS: Assets;
  /** Secret. Signs the counts for Micaforge. Without it, nothing is counted. */
  MICAFORGE_INGEST_KEY?: string;
}

/**
 * The asset layer moves `/page.html` and `/page/` with a 307. The short address
 * is the canonical one for good, so search engines get a 308. `_redirects` has
 * no 307, so every 307 comes from the asset layer.
 */
function permanentMove(response: Response): Response {
  return response.status === 307 ? new Response(null, { status: 308, headers: response.headers }) : response;
}

export default {
  async fetch(request: Request, env: Env, context: { waitUntil(work: Promise<unknown>): void }): Promise<Response> {
    const startedAt = Date.now();
    // An MCP client that was given the website goes to the server. 308 keeps the POST.
    if (request.method === 'POST' && new URL(request.url).pathname === '/mcp') { return Response.redirect('https://api.mossflux.com/mcp', 308); }
    const response = await forReader(request, permanentMove(await env.ASSETS.fetch(request)), env.ASSETS);
    countAgent(request, response, startedAt, env.MICAFORGE_INGEST_KEY, (work) => context.waitUntil(work));
    return response;
  },
};
