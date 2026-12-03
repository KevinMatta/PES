/** True when the string is empty or only whitespace. */
export function isBlank(value: string): boolean {
  return value.trim().length === 0;
}
