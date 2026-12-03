import { readonly, ref } from 'vue';

export type NotificationKind = 'error' | 'info';

export interface AppNotification {
  readonly id: number;
  readonly kind: NotificationKind;
  readonly message: string;
}

const items = ref<AppNotification[]>([]);
let nextId = 1;

/** Global user notifications. HTTP failures from `core/http` end up here via NotificationBanner. */
export function useNotifications() {
  function notify(kind: NotificationKind, message: string): void {
    items.value.push({ id: nextId++, kind, message });
  }

  function dismiss(id: number): void {
    items.value = items.value.filter((item) => item.id !== id);
  }

  return { notifications: readonly(items), notify, dismiss };
}
