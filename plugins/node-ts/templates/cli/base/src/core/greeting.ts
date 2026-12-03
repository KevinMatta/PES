export function greeting(name: string, shout: boolean): string {
  const message = `Hello, ${name.trim()}!`;
  return shout ? message.toUpperCase() : message;
}
