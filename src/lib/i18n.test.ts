import { expect, test } from 'vitest';
import css from '../app.css?inline';
import { day, language, many, messages, size } from './i18n.svelte';
import { blank, complete, fieldLabel, kinds, order, tidy } from './kinds';

test('both languages have every text, with the same values', () => {
  const holes = (text: string) => [...text.matchAll(/\{\w+\}/g)].map(String).sort();
  for (const [key, [english, spanish]] of Object.entries(messages)) {
    expect(english && spanish, key).toBeTruthy();
    expect(holes(spanish!), key).toEqual(holes(english!));
  }
});

test('every field of every kind has a name', () => {
  for (const kind of order) for (const name of Object.keys(kinds[kind].fields)) expect(messages, name).toHaveProperty([`field.${name}`]);
  expect(fieldLabel({ name: '', label: 'Mine' })).toBe('Mine');
});

test('numbers, sizes and dates', () => {
  expect([many(1, 'itemOne', 'itemMany'), many(3, 'itemOne', 'itemMany'), size(1234), size(20)]).toEqual(['1 item', '3 items', '1.2 kB', '20 byte']);
  language.current = 'es';
  expect(day(new Date(2026, 11, 29).getTime())).toBe('29 dic 2026');
  language.current = 'en';
});

test('a draft gets the fields of its kind and leaves without the empty ones', () => {
  const draft = blank('login', null, false);
  expect(draft.fields.map((field) => field.name)).toEqual(['username', 'password', 'website']);
  draft.fields[1]!.value = 'x';
  expect(tidy(draft).fields.map((field) => field.name)).toEqual(['password']);
  expect(complete(tidy(draft)).fields).toHaveLength(3);
});

test('text can be read in both themes', () => {
  const tokens = (from: string) => Object.fromEntries([...css.slice(css.indexOf(from)).split('}')[0]!.matchAll(/--([\w-]+):\s*(#[0-9a-f]{3,6})\b/g)].map(([, name, color]) => [name, color!.length === 4 ? color!.replace(/[0-9a-f]/g, '$&$&') : color!]));
  const light = (color: string) => {
    const [r, g, b] = [1, 3, 5].map((at) => parseInt(color.slice(at, at + 2), 16) / 255).map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
  };
  const contrast = (one: string, other: string) => {
    const [low, high] = [light(one), light(other)].sort((a, b) => a - b);
    return (high! + 0.05) / (low! + 0.05);
  };
  const dark = tokens(':root');
  for (const theme of [dark, { ...dark, ...tokens("[data-theme='light']".replaceAll("'", css.includes("[data-theme='light']") ? "'" : '')) }]) {
    for (const back of ['bg', 'panel', 'raised']) for (const ink of ['ink', 'strong', 'muted', 'accent-ink', 'good', 'danger']) expect(contrast(theme[ink]!, theme[back]!), `${ink} on ${back}`).toBeGreaterThanOrEqual(4.5);
    expect(contrast(theme['on-accent']!, theme.accent!)).toBeGreaterThanOrEqual(4.5);
    expect(contrast(theme['on-danger']!, theme.danger!)).toBeGreaterThanOrEqual(4.5);
    for (const color of ['blue', 'green', 'clay', 'violet', 'teal']) expect(contrast(theme[color]!, theme.panel!)).toBeGreaterThanOrEqual(4.5);
  }
});
