import { HttpErrorResponse, HttpInterceptorFn } from '@angular/common/http';
import { inject } from '@angular/core';
import { catchError, throwError } from 'rxjs';

import { NotificationService } from '../notifications/notification.service';

const STATUS_MESSAGES: Readonly<Record<number, string>> = {
  0: 'Cannot reach the server. Check your connection and try again.',
  401: 'Your session has expired. Sign in again.',
  403: 'You are not allowed to do that.',
  404: 'The requested resource was not found.',
};

/** Maps an HTTP failure to a message that is safe to show to the user. */
export function toUserMessage(error: HttpErrorResponse): string {
  const known = STATUS_MESSAGES[error.status];
  if (known !== undefined) {
    return known;
  }
  if (error.status >= 500) {
    return 'The server failed to process the request. Try again later.';
  }
  return 'The request could not be completed.';
}

/**
 * Global HTTP error handling: every failed request is reported once to the user and
 * re-thrown so callers can still react (for example to reset local state).
 */
export const httpErrorInterceptor: HttpInterceptorFn = (request, next) => {
  const notifications = inject(NotificationService);

  return next(request).pipe(
    catchError((error: unknown) => {
      if (error instanceof HttpErrorResponse) {
        notifications.error(toUserMessage(error));
      }
      return throwError(() => error);
    }),
  );
};
