import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';

import { TasksPageComponent } from './tasks-page.component';

describe('TasksPageComponent', () => {
  let controller: HttpTestingController;

  beforeEach(() => {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting()],
    });
    controller = TestBed.inject(HttpTestingController);
  });

  afterEach(() => {
    controller.verify();
  });

  it('loads the tasks on init and renders them', async () => {
    const fixture = TestBed.createComponent(TasksPageComponent);
    const host = fixture.nativeElement as HTMLElement;
    fixture.detectChanges();

    expect(host.textContent).toContain('Loading tasks');
    controller
      .expectOne('/api/tasks')
      .flush([{ id: 1, title: 'First task', priority: 'low', done: false }]);
    await fixture.whenStable();

    expect(host.textContent).toContain('First task');
    expect(host.textContent).toContain('1 open');
  });

  it('shows an alert when loading fails', async () => {
    const fixture = TestBed.createComponent(TasksPageComponent);
    fixture.detectChanges();

    controller.expectOne('/api/tasks').flush(null, { status: 500, statusText: 'Server Error' });
    await fixture.whenStable();

    expect((fixture.nativeElement as HTMLElement).querySelector('[role="alert"]')).not.toBeNull();
  });

  it('posts a new task submitted through the form and lists it', async () => {
    const fixture = TestBed.createComponent(TasksPageComponent);
    const host = fixture.nativeElement as HTMLElement;
    fixture.detectChanges();
    controller.expectOne('/api/tasks').flush([]);
    await fixture.whenStable();

    const input = host.querySelector<HTMLInputElement>('#task-title')!;
    input.value = 'Brand new';
    input.dispatchEvent(new Event('input'));
    host.querySelector('form')?.dispatchEvent(new Event('submit'));

    const post = controller.expectOne('/api/tasks');
    expect(post.request.method).toBe('POST');
    expect(post.request.body).toEqual({ title: 'Brand new', priority: 'medium' });
    post.flush({ id: 5, title: 'Brand new', priority: 'medium', done: false });
    await fixture.whenStable();

    expect(host.querySelector('li')?.textContent).toContain('Brand new');
  });
});
