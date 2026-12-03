import { mount } from '@vue/test-utils';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { nextTick } from 'vue';

import { request } from '../http/http-client';
import NotificationBanner from './NotificationBanner.vue';
import { useNotifications } from './notifications';

afterEach(() => {
  const { notifications, dismiss } = useNotifications();
  notifications.value.map((item) => item.id).forEach(dismiss);
});

describe('NotificationBanner', () => {
  it('shows a notification and dismisses it', async () => {
    const wrapper = mount(NotificationBanner);

    useNotifications().notify('info', 'Saved');
    await nextTick();
    expect(wrapper.get('[role="status"]').text()).toContain('Saved');

    await wrapper.get('button').trigger('click');
    expect(wrapper.find('[role="status"]').exists()).toBe(false);
    wrapper.unmount();
  });

  it('announces failed HTTP requests as alerts', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('{}', { status: 500 })));
    const wrapper = mount(NotificationBanner);

    await expect(request('/boom', () => 1)).rejects.toThrow();
    await nextTick();

    expect(wrapper.get('[role="alert"]').text()).toMatch(/server failed/i);
    wrapper.unmount();
  });
});
