import { createContext, use, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { ReactNode } from 'react';

import { onApiError } from '../http/http-client';

export type NotificationKind = 'error' | 'info';

export interface AppNotification {
  readonly id: number;
  readonly kind: NotificationKind;
  readonly message: string;
}

interface NotificationApi {
  readonly notifications: readonly AppNotification[];
  readonly notify: (kind: NotificationKind, message: string) => void;
  readonly dismiss: (id: number) => void;
}

const NotificationContext = createContext<NotificationApi | null>(null);

/** Global user notifications. HTTP failures from `core/http` end up here automatically. */
export function NotificationProvider({ children }: { readonly children: ReactNode }) {
  const [notifications, setNotifications] = useState<readonly AppNotification[]>([]);
  const nextId = useRef(1);

  const notify = useCallback((kind: NotificationKind, message: string) => {
    const id = nextId.current++;
    setNotifications((current) => [...current, { id, kind, message }]);
  }, []);

  const dismiss = useCallback((id: number) => {
    setNotifications((current) => current.filter((item) => item.id !== id));
  }, []);

  useEffect(
    () =>
      onApiError((error) => {
        notify('error', error.message);
      }),
    [notify],
  );

  const value = useMemo(
    () => ({ notifications, notify, dismiss }),
    [notifications, notify, dismiss],
  );
  return <NotificationContext value={value}>{children}</NotificationContext>;
}

export function useNotifications(): NotificationApi {
  const context = use(NotificationContext);
  if (context === null) {
    throw new Error('useNotifications must be used inside <NotificationProvider>');
  }
  return context;
}
