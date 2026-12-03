import { TestBed } from '@angular/core/testing';

import { NotificationService } from './notification.service';

describe('NotificationService', () => {
  let service: NotificationService;

  beforeEach(() => {
    service = TestBed.inject(NotificationService);
  });

  it('starts empty', () => {
    expect(service.notifications()).toEqual([]);
  });

  it('collects errors and infos in order with unique ids', () => {
    service.error('boom');
    service.info('saved');

    const [first, second] = service.notifications();
    expect(first).toMatchObject({ kind: 'error', message: 'boom' });
    expect(second).toMatchObject({ kind: 'info', message: 'saved' });
    expect(first?.id).not.toBe(second?.id);
  });

  it('dismisses only the requested notification', () => {
    service.error('first');
    service.error('second');
    const [first] = service.notifications();

    service.dismiss(first?.id ?? -1);

    expect(service.notifications().map((n) => n.message)).toEqual(['second']);
  });
});
