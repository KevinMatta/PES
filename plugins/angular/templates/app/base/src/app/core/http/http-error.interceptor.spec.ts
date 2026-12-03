import { HttpClient, provideHttpClient, withInterceptors } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';

import { NotificationService } from '../notifications/notification.service';
import { httpErrorInterceptor } from './http-error.interceptor';

describe('httpErrorInterceptor', () => {
  let http: HttpClient;
  let controller: HttpTestingController;
  let notifications: NotificationService;

  beforeEach(() => {
    TestBed.configureTestingModule({
      providers: [
        provideHttpClient(withInterceptors([httpErrorInterceptor])),
        provideHttpClientTesting(),
      ],
    });
    http = TestBed.inject(HttpClient);
    controller = TestBed.inject(HttpTestingController);
    notifications = TestBed.inject(NotificationService);
  });

  afterEach(() => {
    controller.verify();
  });

  it('does not notify for successful requests', () => {
    let body: unknown;
    http.get('/api/ok').subscribe((value) => (body = value));

    controller.expectOne('/api/ok').flush({ fine: true });

    expect(body).toEqual({ fine: true });
    expect(notifications.notifications()).toEqual([]);
  });

  it('notifies once with a friendly message and re-throws the original error', () => {
    let status: number | undefined;
    http
      .get('/api/boom')
      .subscribe({ error: (error: { status: number }) => (status = error.status) });

    controller
      .expectOne('/api/boom')
      .flush('stack trace', { status: 500, statusText: 'Server Error' });

    expect(status).toBe(500);
    const messages = notifications.notifications().map((n) => n.message);
    expect(messages).toEqual(['The server failed to process the request. Try again later.']);
  });

  it('reports network failures (status 0) as connectivity problems', () => {
    http.get('/api/down').subscribe({ error: () => undefined });

    controller.expectOne('/api/down').error(new ProgressEvent('error'));

    expect(notifications.notifications()[0]?.message).toContain('Cannot reach the server');
  });

  it('maps 404 to a not-found message', () => {
    http.get('/api/missing').subscribe({ error: () => undefined });

    controller.expectOne('/api/missing').flush(null, { status: 404, statusText: 'Not Found' });

    expect(notifications.notifications()[0]?.message).toBe('The requested resource was not found.');
  });
});
