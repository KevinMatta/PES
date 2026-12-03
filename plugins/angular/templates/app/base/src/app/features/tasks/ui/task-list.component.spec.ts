import { TestBed } from '@angular/core/testing';

import { Task } from '../data/task.model';
import { TaskListComponent } from './task-list.component';

const TASKS: Task[] = [
  { id: 1, title: 'Ship it', priority: 'high', done: false },
  { id: 2, title: 'Celebrate', priority: 'low', done: true },
];

describe('TaskListComponent', () => {
  it('shows the empty state when there are no tasks', async () => {
    const fixture = TestBed.createComponent(TaskListComponent);
    fixture.componentRef.setInput('tasks', []);
    await fixture.whenStable();

    const host = fixture.nativeElement as HTMLElement;
    expect(host.textContent).toContain('No tasks yet');
    expect(host.querySelectorAll('li')).toHaveLength(0);
  });

  it('renders one row per task with its completion state', async () => {
    const fixture = TestBed.createComponent(TaskListComponent);
    fixture.componentRef.setInput('tasks', TASKS);
    await fixture.whenStable();

    const host = fixture.nativeElement as HTMLElement;
    const checkboxes = host.querySelectorAll<HTMLInputElement>('input[type="checkbox"]');
    expect(host.querySelectorAll('li')).toHaveLength(2);
    expect(Array.from(checkboxes).map((box) => box.checked)).toEqual([false, true]);
  });

  it('emits the task id when a checkbox is toggled', async () => {
    const fixture = TestBed.createComponent(TaskListComponent);
    fixture.componentRef.setInput('tasks', TASKS);
    const toggled: number[] = [];
    fixture.componentInstance.toggled.subscribe((id) => toggled.push(id));
    await fixture.whenStable();

    (fixture.nativeElement as HTMLElement).querySelector<HTMLInputElement>('input')?.click();

    expect(toggled).toEqual([1]);
  });
});
