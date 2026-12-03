import { createRawSnippet } from 'svelte';
import { describe, expect, it } from 'vitest';

import { render } from '../../../test/render';
import EmptyState from './EmptyState.svelte';

describe('EmptyState', () => {
  it('renders the title as a heading with the hint below it', () => {
    const children = createRawSnippet(() => ({ render: () => '<p>Add your first task.</p>' }));

    const container = render(EmptyState, { title: 'No tasks yet', children });

    expect(container.querySelector('h2')?.textContent).toBe('No tasks yet');
    expect(container.textContent).toContain('Add your first task.');
  });
});
