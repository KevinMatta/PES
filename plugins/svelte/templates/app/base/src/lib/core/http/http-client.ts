import { API_BASE_URL } from '../config/api-base-url';

export type HttpMethod = 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';

export interface RequestOptions {
  readonly method?: HttpMethod;
  readonly body?: unknown;
  readonly signal?: AbortSignal;
}

/** Failure of an API call. `status` is 0 when the server could not be reached. */
export class ApiError extends Error {
  readonly status: number;

  constructor(status: number, message: string) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
  }
}

const STATUS_MESSAGES: Readonly<Record<number, string>> = {
  0: 'Cannot reach the server. Check your connection and try again.',
  401: 'Your session has expired. Sign in again.',
  403: 'You are not allowed to do that.',
  404: 'The requested resource was not found.',
};

/** Maps an HTTP status to a message that is safe to show to the user. */
export function toUserMessage(status: number): string {
  const known = STATUS_MESSAGES[status];
  if (known !== undefined) {
    return known;
  }
  if (status >= 500) {
    return 'The server failed to process the request. Try again later.';
  }
  return 'The request could not be completed.';
}

type ErrorListener = (error: ApiError) => void;
const listeners = new Set<ErrorListener>();

/**
 * Global HTTP error handling (FE-005): every failed request is reported once to all listeners
 * (the notification provider) and still thrown so callers can react, for example by resetting state.
 */
export function onApiError(listener: ErrorListener): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function fail(status: number): never {
  const error = new ApiError(status, toUserMessage(status));
  listeners.forEach((listener) => {
    listener(error);
  });
  throw error;
}

async function send(path: string, options: RequestOptions): Promise<Response> {
  const hasBody = options.body !== undefined;
  try {
    return await fetch(`${API_BASE_URL}${path}`, {
      method: options.method ?? 'GET',
      headers: hasBody ? { 'Content-Type': 'application/json' } : undefined,
      body: hasBody ? JSON.stringify(options.body) : null,
      signal: options.signal ?? null,
    });
  } catch (error) {
    if (error instanceof DOMException && error.name === 'AbortError') {
      throw error;
    }
    return fail(0);
  }
}

/**
 * Typed request: the JSON response is `unknown` until `parse` (a type guard or schema) accepts it,
 * so the declared type `T` is checked at runtime rather than trusted (FE-006).
 */
export async function request<T>(
  path: string,
  parse: (data: unknown) => T,
  options: RequestOptions = {},
): Promise<T> {
  const response = await send(path, options);
  if (!response.ok) {
    return fail(response.status);
  }
  try {
    return parse(await response.json());
  } catch {
    return fail(502);
  }
}
