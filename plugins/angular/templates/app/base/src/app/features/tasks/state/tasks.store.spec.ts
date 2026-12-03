import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';

import { Task } from '../data/task.model';
import { TasksStore } from './tasks.store';

const A: Task = { id: 1, title: 'A', priority: 'low', done: false };
const B: Task = { id: 2, title: 'B', priority: 'high', done: true };

describe('TasksStore', () => {
  let store: TasksStore;
  let controller: HttpTestingController;

  beforeEach(() => {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting()],
    });
    store = TestBed.inject(TasksStore);
    controller = TestBed.inject(HttpTestingController);
  });

  afterEach(() => {
    controller.verify();
  });

  function loadWith(tasks: Task[]): void {
    store.load();
    controller.expectOne('/api/tasks').flush(tasks);
  }

  it('is idle and empty before loading', () => {
    expect(store.status()).toBe('idle');
    expect(store.tasks()).toEqual([]);
  });

  it('loads tasks and exposes derived counts', () => {
    store.load();
    expect(store.status()).toBe('loading');

    controller.expectOne('/api/tasks').flush([A, B]);

    expect(store.status()).toBe('ready');
    expect(store.tasks()).toEqual([A, B]);
    expect(store.openCount()).toBe(1);
  });

  it('marks the load as failed and keeps the list empty on HTTP errors', () => {
    store.load();

    controller.expectOne('/api/tasks').flush(null, { status: 500, statusText: 'Server Error' });

    expect(store.status()).toBe('failed');
    expect(store.tasks()).toEqual([]);
  });

  it('appends the task returned by the server when adding', () => {
    loadWith([]);

    store.add({ title: 'A', priority: 'low' });
    controller.expectOne('/api/tasks').flush(A);

    expect(store.tasks()).toEqual([A]);
  });

  it('leaves the list unchanged when adding fails', () => {
    loadWith([A]);

    store.add({ title: 'B', priority: 'high' });
    controller.expectOne('/api/tasks').flush(null, { status: 400, statusText: 'Bad Request' });

    expect(store.tasks()).toEqual([A]);
  });

  it('replaces a task with the server response when toggling', () => {
    loadWith([A, B]);

    store.toggle(1);
    const request = controller.expectOne('/api/tasks/1');
    expect(request.request.body).toEqual({ done: true });
    request.flush({ ...A, done: true });

    expect(store.tasks()[0]?.done).toBe(true);
    expect(store.openCount()).toBe(0);
  });

  it('ignores toggling a task that does not exist', () => {
    store.toggle(99);

    controller.expectNone('/api/tasks/99');
    expect(store.tasks()).toEqual([]);
  });
});
