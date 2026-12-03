/**
 * The only place that calls fetch (lint enforces it). Every outbound call has a timeout and honours
 * the caller's AbortSignal, so a slow dependency or a closed client connection frees resources (PERF-010).
 */
export interface OutboundOptions extends Omit<RequestInit, 'signal'> {
  /** Caller cancellation, e.g. `request.signal` inside a route handler. */
  readonly signal?: AbortSignal;
  readonly timeoutMs?: number;
}

const DEFAULT_TIMEOUT_MS = 5_000;

export async function fetchWithTimeout(
  url: string,
  options: OutboundOptions = {},
): Promise<Response> {
  const { signal, timeoutMs = DEFAULT_TIMEOUT_MS, ...init } = options;
  const timeout = AbortSignal.timeout(timeoutMs);
  return fetch(url, {
    ...init,
    signal: signal === undefined ? timeout : AbortSignal.any([signal, timeout]),
  });
}
