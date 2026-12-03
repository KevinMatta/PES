import type { ReactNode } from 'react';

interface EmptyStateProps {
  readonly title: string;
  readonly children?: ReactNode;
}

/** Presentational placeholder for lists without items. Knows nothing about features or core. */
export function EmptyState({ title, children }: EmptyStateProps) {
  return (
    <section aria-label={title}>
      <h2>{title}</h2>
      {children}
    </section>
  );
}
