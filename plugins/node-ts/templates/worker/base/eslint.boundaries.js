// Module boundaries (ARCH-001) for the handler-pipeline architecture, resolved on real file paths:
// handlers and the pipeline never know the queue adapter; the queue port knows nothing about them.
export const boundaryZones = [
  {
    target: './src/queue',
    from: ['./src/pipeline', './src/handlers', './src/worker.ts'],
    message:
      'The queue abstraction must not depend on the pipeline, handlers or worker (ARCH-001).',
  },
  {
    target: './src/pipeline',
    from: ['./src/handlers', './src/worker.ts', './src/main.ts'],
    message:
      'The pipeline is generic middleware: it must not import handlers, the worker or main (ARCH-001).',
  },
  {
    target: './src/handlers',
    from: ['./src/worker.ts', './src/main.ts', './src/queue/in-memory-queue.ts'],
    message:
      'Handlers contain business logic only: no queue adapters, no worker loop, no main (ARCH-001, ARCH-002).',
  },
];
