import { buildApp } from './app.ts';
import { loadConfig } from './platform/config.ts';

// Composition root: the only place that reads the environment and owns the process lifecycle.
const config = loadConfig(process.env);
const app = await buildApp({ config });

let closing = false;
async function shutdown(signal: NodeJS.Signals): Promise<void> {
  if (closing) {
    return;
  }
  closing = true;
  app.log.info({ signal }, 'shutting down');
  try {
    await app.close();
  } catch (error) {
    app.log.error({ err: error }, 'error while closing the server');
    process.exitCode = 1;
  }
}

process.once('SIGTERM', () => void shutdown('SIGTERM'));
process.once('SIGINT', () => void shutdown('SIGINT'));

try {
  await app.listen({ host: config.host, port: config.port });
} catch (error) {
  app.log.fatal({ err: error }, 'failed to start');
  process.exitCode = 1;
}
