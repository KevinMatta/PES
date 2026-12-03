import { STATUS_CODES } from 'node:http';
import { hasZodFastifySchemaValidationErrors } from 'fastify-type-provider-zod';
import { z } from 'zod';
import type { FastifyReply, FastifyRequest } from 'fastify';
import type { App } from './types.ts';

/** RFC 9457 problem details body. */
export const ProblemSchema = z.object({
  type: z.string(),
  title: z.string(),
  status: z.number().int(),
  detail: z.string().optional(),
  instance: z.string().optional(),
  requestId: z.string().optional(),
  errors: z.array(z.object({ path: z.string(), message: z.string() })).optional(),
});
export type Problem = z.infer<typeof ProblemSchema>;

/** Throw from any handler or hook to answer with a specific problem response. */
export class HttpProblem extends Error {
  readonly status: number;
  readonly headers: Readonly<Record<string, string>>;

  constructor(status: number, detail: string, headers: Readonly<Record<string, string>> = {}) {
    super(detail);
    this.name = 'HttpProblem';
    this.status = status;
    this.headers = headers;
  }
}

function problem(status: number, request: FastifyRequest, detail?: string): Problem {
  return {
    type: 'about:blank',
    title: STATUS_CODES[status] ?? 'Error',
    status,
    ...(detail === undefined ? {} : { detail }),
    instance: request.url,
    requestId: request.id,
  };
}

function statusOf(error: unknown): number {
  if (error instanceof HttpProblem) {
    return error.status;
  }
  const status = (error as { statusCode?: unknown }).statusCode;
  return typeof status === 'number' && status >= 400 && status < 600 ? status : 500;
}

function toProblem(error: unknown, request: FastifyRequest): Problem {
  if (hasZodFastifySchemaValidationErrors(error)) {
    return {
      ...problem(400, request, 'The request does not match the schema.'),
      errors: error.validation.map((issue) => ({
        path: issue.instancePath,
        message: issue.message ?? 'Invalid value.',
      })),
    };
  }
  const status = statusOf(error);
  // Never leak internals: 5xx responses carry no detail, 4xx carry the (already safe) message.
  const detail = status >= 500 || !(error instanceof Error) ? undefined : error.message;
  return problem(status, request, detail);
}

function send(reply: FastifyReply, body: Problem, headers: Readonly<Record<string, string>>) {
  return reply.status(body.status).headers(headers).type('application/problem+json').send(body);
}

/** Every error and every unknown route answers with application/problem+json (API-002). */
export function registerProblemHandlers(app: App): void {
  app.setErrorHandler((error, request, reply) => {
    const body = toProblem(error, request);
    if (body.status >= 500) {
      request.log.error({ err: error }, 'unhandled error');
    }
    const headers = error instanceof HttpProblem ? error.headers : {};
    return send(reply, body, headers);
  });
  app.setNotFoundHandler((request, reply) =>
    send(reply, problem(404, request, 'Route not found.'), {}),
  );
}
