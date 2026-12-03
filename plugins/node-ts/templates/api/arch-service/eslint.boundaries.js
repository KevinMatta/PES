// Module boundaries (ARCH-001) for the service architecture, resolved on real file paths:
// http -> application -> domain; infrastructure -> application, domain; domain depends on nothing.
const SRC = './src';
const layer = (name) => `${SRC}/${name}`;

export const boundaryZones = [
  {
    target: layer('domain'),
    from: [layer('application'), layer('infrastructure'), layer('http'), layer('platform')],
    message: 'domain is the core: it must not import any other layer (ARCH-001).',
  },
  {
    target: layer('application'),
    from: [layer('infrastructure'), layer('http'), layer('platform')],
    message:
      'application depends on domain only. Define a port (interface) here and implement it in infrastructure (ARCH-001).',
  },
  {
    target: layer('infrastructure'),
    from: [layer('http')],
    message: 'infrastructure must not depend on http (ARCH-001).',
  },
  {
    target: layer('http'),
    from: [layer('infrastructure')],
    message:
      'http calls application services; wiring to infrastructure happens only in src/routes.ts (ARCH-001, ARCH-002).',
  },
  {
    target: layer('platform'),
    from: [layer('domain'), layer('application'), layer('infrastructure'), layer('http')],
    message:
      'platform holds cross-cutting technical code and must not depend on the app layers (ARCH-001).',
  },
];
