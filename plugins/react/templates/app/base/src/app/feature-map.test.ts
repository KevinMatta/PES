import { describe, expect, it } from 'vitest';

import featureMap from '../../FEATURES.md?raw';

const pages = Object.keys(import.meta.glob('../features/**/*Page.tsx'));

describe('feature map', () => {
  it('lists every feature that has a page', () => {
    expect(pages.length).toBeGreaterThan(0);
    const missing = pages
      .map((file) => `src/features/${file.split('/')[2] ?? ''}`)
      .filter((folder) => !featureMap.includes(folder));
    expect(missing).toEqual([]);
  });
});
