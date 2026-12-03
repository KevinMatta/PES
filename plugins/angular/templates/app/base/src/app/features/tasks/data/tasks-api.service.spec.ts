import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';

import { API_BASE_URL } from '../../../core/config/api-base-url.token';
import { Task } from './task.model';
import { TasksApiService } from './tasks-api.service';

const SAMPLE: Task = { id: 7, title: 'Write docs', priority: 'low', done: false };

describe('TasksApiService', () => {
  let api: TasksApiService;
  let controller: HttpTestingController;

  beforeEach(() => {
    TestBed.configureTestingModule({
      providers: [
        provideHttpClient(),
        provideHttpClientTesting(),
        { provide: API_BASE_URL, useValue: 'https://api.test' },
      ],
    });
    api = TestBed.inject(TasksApiService);
    controller = TestBed.inject(HttpTestingController);
  });

  afterEach(() => {
    controller.verify();
  });

  it('lists tasks with GET /tasks', () => {
    let result: Task[] = [];
    api.list().subscribe((tasks) => (result = tasks));

    const request = controller.expectOne('https://api.test/tasks');
    expect(request.request.method).toBe('GET');
    request.flush([SAMPLE]);

    expect(result).toEqual([SAMPLE]);
  });

  it('creates a task with POST /tasks and the payload as body', () => {
    let created: Task | undefined;
    api.create({ title: 'Write docs', priority: 'low' }).subscribe((task) => (created = task));

    const request = controller.expectOne('https://api.test/tasks');
    expect(request.request.method).toBe('POST');
    expect(request.request.body).toEqual({ title: 'Write docs', priority: 'low' });
    request.flush(SAMPLE);

    expect(created).toEqual(SAMPLE);
  });

  it('updates completion with PATCH /tasks/:id', () => {
    api.setDone(7, true).subscribe();

    const request = controller.expectOne('https://api.test/tasks/7');
    expect(request.request.method).toBe('PATCH');
    expect(request.request.body).toEqual({ done: true });
    request.flush({ ...SAMPLE, done: true });
  });
});
