export interface Item {
  readonly id: string;
  readonly name: string;
  readonly quantity: number;
  readonly createdAt: Date;
}

export interface NewItem {
  readonly name: string;
  readonly quantity: number;
}

/** Business rule: item names are unique ignoring case and surrounding whitespace. */
export function nameKey(name: string): string {
  return name.trim().toLowerCase();
}

export class DuplicateItemError extends Error {
  constructor(name: string) {
    super(`An item named "${name}" already exists.`);
    this.name = 'DuplicateItemError';
  }
}
