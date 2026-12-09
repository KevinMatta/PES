// In-memory stand-in for the backend so the app and its flows run without one: `npm run api`.
import { createServer } from 'node:http';

const PORT = 4310;
const tasks = [];
const PRIORITIES = ['low', 'medium', 'high'];

const isValid = (task) =>
  typeof task?.title === 'string' &&
  task.title.trim() !== '' &&
  task.title.length <= 100 &&
  PRIORITIES.includes(task.priority);

async function readJson(request) {
  let text = '';
  for await (const chunk of request) {
    text += chunk;
    if (text.length > 10_000) {
      return null;
    }
  }
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}

async function route(request) {
  const [, id] = /^\/api\/tasks(?:\/(\d+))?$/.exec(request.url) ?? [null, null];
  if (id === null) {
    return [404, { title: 'Not found' }];
  }
  if (id === undefined && request.method === 'GET') {
    return [200, tasks];
  }
  const body = await readJson(request);
  if (id === undefined && request.method === 'POST') {
    if (!isValid(body)) {
      return [400, { title: 'Invalid task' }];
    }
    tasks.push({ id: tasks.length + 1, title: body.title, priority: body.priority, done: false });
    return [201, tasks.at(-1)];
  }
  const task = tasks.find((candidate) => candidate.id === Number(id));
  if (!task || request.method !== 'PATCH' || typeof body?.done !== 'boolean') {
    return task ? [400, { title: 'Invalid update' }] : [404, { title: 'Not found' }];
  }
  task.done = body.done;
  return [200, task];
}

createServer(async (request, response) => {
  const [status, body] = await route(request);
  response.writeHead(status, { 'Content-Type': 'application/json' });
  response.end(JSON.stringify(body));
}).listen(PORT, 'localhost');
