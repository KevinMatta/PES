import { flushPromises, mount } from '@vue/test-utils';
import { describe, expect, it, vi } from 'vitest';
import { createMemoryHistory } from 'vue-router';

import App from './App.vue';
import { createAppRouter } from './router';

async function renderAt(path: string) {
  const router = createAppRouter(createMemoryHistory());
  await router.push(path);
  const wrapper = mount(App, { global: { plugins: [router] } });
  await flushPromises();
  return wrapper;
}

describe('router', () => {
  it('lazy loads the tasks page inside the layout', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('[]')));
    const wrapper = await renderAt('/tasks');

    expect(wrapper.get('h1').text()).toBe('Tasks');
    expect(wrapper.find('nav[aria-label="Main"]').exists()).toBe(true);
    expect(wrapper.find('main').exists()).toBe(true);
  });

  it('redirects the start page to the tasks page', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('[]')));
    const wrapper = await renderAt('/');

    expect(wrapper.get('h1').text()).toBe('Tasks');
  });

  it('shows a not found page for unknown paths', async () => {
    const wrapper = await renderAt('/nope');

    expect(wrapper.get('h1').text()).toBe('Page not found');
  });
});
