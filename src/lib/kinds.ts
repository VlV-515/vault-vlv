/** What each kind of item has. The names match the ones that `import.rs` writes. */
import { BadgeCheck, BookUser, CreditCard, IdCard, KeyRound, Landmark, Server, StickyNote, Wifi } from '@lucide/svelte';
import type { Key } from './i18n.svelte';
import { messages, t } from './i18n.svelte';
import type { Draft, Field, FieldKind, Kind } from './types';

type Template = Record<string, FieldKind>;

export const kinds = {
  login: { icon: KeyRound, color: 'var(--blue)', fields: { username: 'text', password: 'secret', website: 'url' } },
  note: { icon: StickyNote, color: 'var(--green)', fields: {} },
  card: { icon: CreditCard, color: 'var(--clay)', fields: { holder: 'text', number: 'secret', expires: 'text', code: 'secret', pin: 'secret', brand: 'text' } },
  bank: { icon: Landmark, color: 'var(--clay)', fields: { bank: 'text', holder: 'text', account: 'secret', iban: 'secret', swift: 'text', pin: 'secret' } },
  identity: { icon: IdCard, color: 'var(--violet)', fields: { name: 'text', email: 'text', phone: 'text', address: 'long', birthday: 'text' } },
  wifi: { icon: Wifi, color: 'var(--teal)', fields: { network: 'text', password: 'secret', security: 'text' } },
  license: { icon: BadgeCheck, color: 'var(--violet)', fields: { product: 'text', key: 'secret', owner: 'text', email: 'text', version: 'text' } },
  server: { icon: Server, color: 'var(--teal)', fields: { host: 'text', username: 'text', password: 'secret' } },
  document: { icon: BookUser, color: 'var(--violet)', fields: { name: 'text', number: 'secret', country: 'text', issued: 'text', expires: 'text' } },
} satisfies Record<Kind, { icon: unknown; color: string; fields: Template }>;

export const order = Object.keys(kinds) as Kind[];

/** The name of a known field, or what the user called it. */
export function fieldLabel(field: Pick<Field, 'name' | 'label'>): string {
  const key = `field.${field.name}`;
  return field.name && key in messages ? t(key as Key) : field.label || t('fieldOther');
}

/** A new item, or an old one with the fields that its kind has and it does not. */
export function complete(draft: Draft): Draft {
  const has = (name: string) => draft.fields.some((field) => field.name === name);
  const missing = Object.entries(kinds[draft.kind].fields as Template).filter(([name]) => !has(name));
  return { ...draft, fields: [...draft.fields, ...missing.map(([name, kind]) => ({ id: crypto.randomUUID(), name, label: '', kind, value: '' }))] };
}

export const blank = (kind: Kind, folder: string | null, favorite: boolean): Draft =>
  complete({ id: null, kind, title: '', folder, favorite, guarded: false, fields: [], notes: '' });

/** Without what was left empty. */
export const tidy = (draft: Draft): Draft => ({ ...draft, fields: draft.fields.filter((field) => field.value.trim() || (!field.name && field.label.trim())) });
