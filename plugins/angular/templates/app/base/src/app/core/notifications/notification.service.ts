import { Injectable, signal } from '@angular/core';

export type NotificationKind = 'error' | 'info';

export interface AppNotification {
  readonly id: number;
  readonly kind: NotificationKind;
  readonly message: string;
}

/** Global, signal-based user notifications (errors raised anywhere in the app end up here). */
@Injectable({ providedIn: 'root' })
export class NotificationService {
  private nextId = 1;
  private readonly items = signal<readonly AppNotification[]>([]);

  readonly notifications = this.items.asReadonly();

  error(message: string): void {
    this.push('error', message);
  }

  info(message: string): void {
    this.push('info', message);
  }

  dismiss(id: number): void {
    this.items.update((current) => current.filter((item) => item.id !== id));
  }

  private push(kind: NotificationKind, message: string): void {
    const item: AppNotification = { id: this.nextId++, kind, message };
    this.items.update((current) => [...current, item]);
  }
}
