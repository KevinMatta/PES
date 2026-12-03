import { mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';

import EmptyState from './EmptyState.vue';

describe('EmptyState', () => {
  it('renders the title as a heading with the hint below it', () => {
    const wrapper = mount(EmptyState, {
      props: { title: 'No tasks yet' },
      slots: { default: 'Add your first task.' },
    });

    expect(wrapper.get('h2').text()).toBe('No tasks yet');
    expect(wrapper.text()).toContain('Add your first task.');
  });
});
