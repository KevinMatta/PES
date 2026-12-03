import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { EmptyState } from './EmptyState';

describe('EmptyState', () => {
  it('renders the title as a heading with the hint below it', () => {
    render(<EmptyState title="No tasks yet">Add your first task.</EmptyState>);

    expect(screen.getByRole('heading', { name: 'No tasks yet' })).toBeInTheDocument();
    expect(screen.getByText('Add your first task.')).toBeInTheDocument();
  });
});
