export type NotificationKind = 'error' | 'info';

export interface AppNotification {
  readonly id: number;
  readonly kind: NotificationKind;
  readonly message: string;
}

/** Global user notifications (rune-based state). HTTP failures reach it via NotificationBanner. */
class Notifications {
  items = $state<AppNotification[]>([]);
  #nextId = 1;

  notify(kind: NotificationKind, message: string): void {
    this.items.push({ id: this.#nextId++, kind, message });
  }

  dismiss(id: number): void {
    this.items = this.items.filter((item) => item.id !== id);
  }
}

export const notifications = new Notifications();
