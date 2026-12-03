import { createHash, timingSafeEqual } from 'node:crypto';
import { HttpProblem } from './problem-details.ts';
import type { App } from './types.ts';

declare module 'fastify' {
  interface FastifyContextConfig {
    /** Set to true on a route to make it reachable without credentials. Default: protected. */
    public?: boolean;
  }
}

/** Decides whether a presented bearer token is valid. Swap for JWT/introspection in real services. */
export type Authenticator = (token: string) => boolean;

function digest(value: string): Buffer {
  return createHash('sha256').update(value).digest();
}

/** Constant-time comparison against a fixed set of tokens (compares fixed-length digests). */
export function staticTokenAuthenticator(tokens: readonly string[]): Authenticator {
  const known = tokens.map(digest);
  return (token) => {
    const presented = digest(token);
    return known.reduce((ok, candidate) => timingSafeEqual(presented, candidate) || ok, false);
  };
}

function bearerToken(header: string | undefined): string | undefined {
  const match = /^Bearer (\S+)$/.exec(header ?? '');
  return match?.[1];
}

/**
 * Deny by default (SEC-005): every route requires a valid bearer token unless it opts out with
 * `config: { public: true }`. Unknown routes are also denied, so the API surface is not probeable.
 */
export function registerAuth(app: App, authenticate: Authenticator): void {
  app.addHook('onRequest', (request) => {
    if (request.routeOptions.config.public === true) {
      return Promise.resolve();
    }
    const token = bearerToken(request.headers.authorization);
    if (token === undefined || !authenticate(token)) {
      return Promise.reject(
        new HttpProblem(401, 'Missing or invalid bearer token.', { 'www-authenticate': 'Bearer' }),
      );
    }
    return Promise.resolve();
  });
}
