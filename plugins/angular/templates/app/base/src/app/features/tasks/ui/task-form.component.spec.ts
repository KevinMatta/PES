import { ComponentFixture, TestBed } from '@angular/core/testing';

import { NewTask } from '../data/task.model';
import { TaskFormComponent } from './task-form.component';

describe('TaskFormComponent', () => {
  let fixture: ComponentFixture<TaskFormComponent>;
  let host: HTMLElement;
  let emitted: NewTask[];

  const titleInput = () => host.querySelector<HTMLInputElement>('#task-title')!;

  async function type(value: string): Promise<void> {
    titleInput().value = value;
    titleInput().dispatchEvent(new Event('input'));
    titleInput().dispatchEvent(new Event('blur'));
    await fixture.whenStable();
  }

  async function submit(): Promise<void> {
    host.querySelector('form')?.dispatchEvent(new Event('submit'));
    await fixture.whenStable();
  }

  beforeEach(async () => {
    fixture = TestBed.createComponent(TaskFormComponent);
    host = fixture.nativeElement as HTMLElement;
    emitted = [];
    fixture.componentInstance.submitted.subscribe((task) => emitted.push(task));
    await fixture.whenStable();
  });

  it('does not emit and explains the problem when the title is blank', async () => {
    await type('   ');
    await submit();

    expect(emitted).toEqual([]);
    expect(host.querySelector('.error')?.textContent).toContain('Enter a title.');
    expect(titleInput().getAttribute('aria-invalid')).toBe('true');
  });

  it('rejects titles that are too short', async () => {
    await type('ab');
    await submit();

    expect(emitted).toEqual([]);
    expect(host.querySelector('.error')?.textContent).toContain('at least 3 characters');
  });

  it('rejects titles that are too long', async () => {
    await type('x'.repeat(81));
    await submit();

    expect(emitted).toEqual([]);
    expect(host.querySelector('.error')?.textContent).toContain('at most 80 characters');
  });

  it('emits the trimmed title with the chosen priority and resets the form', async () => {
    await type('  Write tests  ');
    const select = host.querySelector<HTMLSelectElement>('#task-priority')!;
    select.value = 'high';
    select.dispatchEvent(new Event('change'));
    await submit();

    expect(emitted).toEqual([{ title: 'Write tests', priority: 'high' }]);
    expect(titleInput().value).toBe('');
  });

  it('defaults to medium priority', async () => {
    await type('Plan sprint');
    await submit();

    expect(emitted[0]?.priority).toBe('medium');
  });
});
