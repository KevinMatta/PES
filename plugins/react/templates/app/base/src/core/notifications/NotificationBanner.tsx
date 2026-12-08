import { useNotifications } from './notification-context';

export function NotificationBanner() {
  const { notifications, dismiss } = useNotifications();

  return (
    <div className="notifications">
      {notifications.map((item) => (
        <div
          key={item.id}
          className="notification"
          role={item.kind === 'error' ? 'alert' : 'status'}
        >
          <span>{item.message}</span>
          <button
            type="button"
            onClick={() => {
              dismiss(item.id);
            }}
          >
            Dismiss
          </button>
        </div>
      ))}
    </div>
  );
}
