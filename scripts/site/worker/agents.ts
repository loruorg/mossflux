/**
 * Reports page reads by crawlers and AI agents to Micaforge. They do not run
 * the visit counter of the page, so the Worker that answers them is the only
 * witness. People are counted by the page.
 */
import { Micaforge, isAgent } from '@micaforge/sdk-server';

/** Public: every page carries it too (scripts/site/build.mjs). */
const SITE_ID = 62;
const HOST = 'https://api.micaforge.com';

/** Counts the fetch of a known crawler or AI agent, with the status it got. */
export function countAgent(
  request: Request,
  response: Response,
  startedAt: number,
  ingestKey: string | undefined,
  waitUntil: (work: Promise<unknown>) => void,
): void {
  const userAgent = request.headers.get('user-agent') ?? '';
  if (!ingestKey || !isAgent(userAgent)) { return; }
  const url = new URL(request.url);
  // One client for each request: the send must end inside the request that started it.
  const client = new Micaforge({ host: HOST, siteId: SITE_ID, ingestKey, retries: 0, flushOnExit: false, logger: null });
  client.agentHit({
    timestamp: startedAt,
    userAgent,
    method: request.method,
    hostname: url.hostname,
    // The query can hold a molecule (a shared demo link), so it is not sent.
    pathname: url.pathname,
    status: response.status,
    durationMs: Date.now() - startedAt,
    contentType: response.headers.get('content-type') ?? undefined,
    ip: request.headers.get('cf-connecting-ip') ?? undefined,
  });
  waitUntil(client.flush());
}
