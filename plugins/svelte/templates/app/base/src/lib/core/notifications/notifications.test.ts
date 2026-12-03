import { describe, expect, it, vi } from 'vitest';

import { render, tick } from '../../../test/render';
import { request } from '../http/http-client';
import NotificationBanner from './NotificationBanner.svelte';
import { notifications } from './notifications.svelte';

describe('NotificationBanner', () => {
  it('shows a notification and dismisses it', async () => {
    const container = render(NotificationBanner, {});

    notifications.notify('info', 'Saved');
    await tick();
    expect(container.querySelector('[role="status"]')?.textContent).toContain('Saved');

    container.querySelector('button')?.click();
    await tick();
    expect(container.querySelector('[role="status"]')).toBeNull();
  });

  it('announces failed HTTP requests as alerts', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('{}', { status: 500 })));
    const container = render(NotificationBanner, {});
    await tick();

    await expect(request('/boom', () => 1)).rejects.toThrow();
    await tick();

    expect(container.querySelector('[role="alert"]')?.textContent).toMatch(/server failed/i);
  });
});
