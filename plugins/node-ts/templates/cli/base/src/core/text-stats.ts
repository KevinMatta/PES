export interface TextStats {
  readonly lines: number;
  readonly words: number;
  readonly bytes: number;
}

export function countText(text: string): TextStats {
  const lines = text === '' ? 0 : text.split('\n').length - (text.endsWith('\n') ? 1 : 0);
  const words = text.split(/\s+/).filter((word) => word.length > 0).length;
  return { lines, words, bytes: Buffer.byteLength(text, 'utf8') };
}
