import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { TaskList } from './TaskList';

const tasks = [
  { id: 1, title: 'Write tests', priority: 'high', done: false },
  { id: 2, title: 'Ship it', priority: 'low', done: true },
] as const;

describe('TaskList', () => {
  it('renders a labelled checkbox per task', () => {
    render(<TaskList tasks={tasks} onToggle={vi.fn()} />);

    expect(screen.getAllByRole('listitem')).toHaveLength(2);
    expect(screen.getByRole('checkbox', { name: /Write tests/ })).not.toBeChecked();
    expect(screen.getByRole('checkbox', { name: /Ship it/ })).toBeChecked();
  });

  it('reports the new completion state', async () => {
    const onToggle = vi.fn();
    const user = userEvent.setup();
    render(<TaskList tasks={tasks} onToggle={onToggle} />);

    await user.click(screen.getByRole('checkbox', { name: /Write tests/ }));

    expect(onToggle).toHaveBeenCalledWith(1, true);
  });
});
