import { messages } from './texts';
import type { Language as Code, Kind } from './types';

export { messages };
export type Key = keyof typeof messages;

class Language {
  current = $state<Code>('en');
}
export const language = new Language();
const locale = () => (language.current === 'es' ? 'es-MX' : 'en-US');

export function t(key: Key, values: Record<string, string | number> = {}): string {
  const text = messages[key][language.current === 'es' ? 1 : 0]!;
  return text.replace(/\{(\w+)\}/g, (hole, name) => String(values[name] ?? hole));
}

/** One of two texts, by how many there are. */
export const many = (n: number, one: Key, more: Key) => t(n === 1 ? one : more, { n });
export const errorText = (code: string) => t(`error.${code}` in messages ? (`error.${code}` as Key) : 'error.unknown');
export const kindText = (kind: Kind) => t(`kind.${kind}`);
export const strengthText = (score: number) => t(`strength.${Math.max(0, Math.min(4, score)) as 0 | 1 | 2 | 3 | 4}`);
export const day = (time: number) => new Date(time).toLocaleDateString(locale(), { day: 'numeric', month: 'short', year: 'numeric' });
export const exact = (time: number) => new Date(time).toLocaleString(locale(), { day: 'numeric', month: 'long', year: 'numeric', hour: 'numeric', minute: '2-digit' });

export function size(bytes: number): string {
  const [value, unit] = bytes < 1000 ? [bytes, 'byte'] : bytes < 1_000_000 ? [bytes / 1000, 'kilobyte'] : [bytes / 1_000_000, 'megabyte'];
  return value.toLocaleString(locale(), { style: 'unit', unit, maximumFractionDigits: 1 });
}
