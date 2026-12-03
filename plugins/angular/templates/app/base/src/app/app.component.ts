import { Component } from '@angular/core';
import { RouterLink, RouterOutlet } from '@angular/router';

import { NotificationBannerComponent } from './core/notifications/notification-banner.component';

@Component({
  selector: 'app-root',
  imports: [RouterOutlet, RouterLink, NotificationBannerComponent],
  templateUrl: './app.component.html',
  styleUrl: './app.component.css',
})
export class AppComponent {}
