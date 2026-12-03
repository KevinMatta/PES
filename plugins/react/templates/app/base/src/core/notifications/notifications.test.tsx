import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { request } from '../http/http-client';
import { NotificationBanner } from './NotificationBanner';
import { NotificationProvider, useNotifications } from './notification-context';

function Trigger() {
  const { notify } = useNotifications();
  return (
    <button
      type="button"
      onClick={() => {
        notify('info', 'Saved');
      }}
    >
      Notify
    </button>
  );
}

function renderBanner() {
  return render(
    <NotificationProvider>
      <Trigger />
      <NotificationBanner />
    </NotificationProvider>,
  );
}

describe('NotificationBanner', () => {
  it('shows a notification and dismisses it', async () => {
    const user = userEvent.setup();
    renderBanner();

    await user.click(screen.getByRole('button', { name: 'Notify' }));
    expect(screen.getByRole('status')).toHaveTextContent('Saved');

    await user.click(screen.getByRole('button', { name: 'Dismiss' }));
    expect(screen.queryByRole('status')).not.toBeInTheDocument();
  });

  it('announces failed HTTP requests as alerts', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('{}', { status: 500 })));
    renderBanner();

    await expect(request('/boom', () => 1)).rejects.toThrow();

    expect(await screen.findByRole('alert')).toHaveTextContent(/server failed/i);
  });
});
