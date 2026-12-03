import { TestBed } from '@angular/core/testing';

import { NotificationBannerComponent } from './notification-banner.component';
import { NotificationService } from './notification.service';

describe('NotificationBannerComponent', () => {
  it('shows errors as alerts and removes them when dismissed', async () => {
    const fixture = TestBed.createComponent(NotificationBannerComponent);
    const service = TestBed.inject(NotificationService);
    const host = fixture.nativeElement as HTMLElement;

    service.error('Server unavailable');
    await fixture.whenStable();

    const alert = host.querySelector('[role="alert"]');
    expect(alert?.textContent).toContain('Server unavailable');

    host.querySelector('button')?.click();
    await fixture.whenStable();

    expect(host.querySelector('[role="alert"]')).toBeNull();
  });

  it('shows informational messages as status regions', async () => {
    const fixture = TestBed.createComponent(NotificationBannerComponent);
    TestBed.inject(NotificationService).info('Saved');
    await fixture.whenStable();

    const host = fixture.nativeElement as HTMLElement;
    expect(host.querySelector('[role="status"]')?.textContent).toContain('Saved');
  });
});
