import { createServer } from 'node:http';
import type { Server } from 'node:http';

export interface HealthState {
  draining: boolean;
}

/** Liveness/readiness endpoint (OBS-002): 200 while working, 503 while draining for shutdown. */
export function createHealthServer(state: HealthState): Server {
  return createServer((request, response) => {
    if (request.url !== '/healthz') {
      response.writeHead(404).end();
      return;
    }
    response.writeHead(state.draining ? 503 : 200, { 'content-type': 'application/json' });
    response.end(JSON.stringify({ status: state.draining ? 'draining' : 'ok' }));
  });
}
