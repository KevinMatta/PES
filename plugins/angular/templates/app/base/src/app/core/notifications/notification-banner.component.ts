import { Component, inject } from '@angular/core';

import { NotificationService } from './notification.service';

/** Renders the global notifications. Lives in the app shell. */
@Component({
  selector: 'app-notification-banner',
  templateUrl: './notification-banner.component.html',
  styleUrl: './notification-banner.component.css',
})
export class NotificationBannerComponent {
  protected readonly service = inject(NotificationService);
}
