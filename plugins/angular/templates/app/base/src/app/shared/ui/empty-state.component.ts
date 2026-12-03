import { Component, input } from '@angular/core';

/** Presentational placeholder for lists without content. */
@Component({
  selector: 'app-empty-state',
  template: ` <p class="empty-state">{{ message() }}</p> `,
  styles: `
    .empty-state {
      padding: var(--space-4);
      text-align: center;
      color: var(--color-muted);
    }
  `,
})
export class EmptyStateComponent {
  readonly message = input.required<string>();
}
