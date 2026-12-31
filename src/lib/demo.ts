/** A fictional vault for `npm run dev`. Nothing is encrypted or saved: reloading starts again.
 * `?new`, `?locked` and `?recovered` open the other screens. Any password of 10 characters works. */
import type { Api } from './api';
import type { Draft, Events, Field, FieldKind, Kind, Place, Repeat, Repeats, Row, Settings, Shown, Update, VaultState } from './types';

interface Item extends Draft { id: string; updated: number; created: number; renewed: number; deleted: number | null; old: { field: string; value: string; until: number }[]; files: Shown['files'] }
const DAY = 86_400_000;
const now = Date.now();
const query = new URLSearchParams(location.search);
const fail = (code: string) => { throw { code, detail: '' }; };
const listeners = new Map<string, Set<(value: never) => void>>();
const emit = <K extends keyof Events>(event: K, value: Events[K]) => listeners.get(event)?.forEach((run) => run(value as never));

let state: VaultState = query.has('new') ? 'new' : query.has('locked') ? 'locked' : query.has('recovered') ? 'recovered' : 'open';
let kept: Draft | null = null;
let granted = '';
let update: Update = { phase: 'idle', version: null, notes: '', percent: 0, error: null };
let settings: Settings = {
  language: query.get('lang') === 'es' ? 'es' : 'en', theme: query.get('theme') === 'light' ? 'light' : 'dark', sort: 'title', lock_after: 5, clear_after: 30, menu_bar: true,
  shortcut: { keys: 'control+alt+KeyV', label: '⌃⌥V' }, paste: false, auto_update: true, backup: null, welcomed: true,
};
const folders = [{ id: 'home', name: 'Home' }, { id: 'trips', name: 'Trips' }, { id: 'work', name: 'Work' }];

const make = (kind: Kind, title: string, folder: string, values: [string, FieldKind, string][], more: Partial<Item> = {}): Item => ({
  id: crypto.randomUUID(), kind, title, folder, favorite: false, guarded: false, notes: '', created: now - 90 * DAY, updated: now - 3 * DAY, renewed: now - 3 * DAY, deleted: null, old: [], files: [],
  fields: values.map(([name, kind, value]) => ({ id: crypto.randomUUID(), name, label: '', kind, value })), ...more,
});
const login = (title: string, folder: string, user: string, password: string, site: string, more?: Partial<Item>) =>
  make('login', title, folder, [['username', 'text', user], ['password', 'secret', password], ['website', 'url', site]], more);
const items: Item[] = [
  login('Luna Mail', 'home', 'ana@example.com', 'Marea-Cobre-71-Nogal', 'mail.example.com', { favorite: true, notes: 'The backup address is luna@example.com', files: [{ id: 'f', name: 'recovery-codes.txt', size: 1240 }] }),
  login('Río Bank', 'home', 'ana.demo', 'vT9#kLm2!qRz4w', 'bank.example.com', { favorite: true, guarded: true }),
  login('Nimbo Drive', 'work', 'ana@example.com', 'p7&Wx!4nQe8sTb', 'drive.example.com', { renewed: now - 500 * DAY }),
  login('Faro Energy', 'home', 'ana-demo', 'faro123', 'energy.example.com'),
  login('Vela Air', 'trips', 'ana@example.com', 'Brisa_44_Lince_Azul', 'air.example.com'),
  login('Costa Hotels', 'trips', 'ana@example.com', 'Brisa_44_Lince_Azul', 'hotels.example.com'),
  make('card', 'Blue card', 'home', [['holder', 'text', 'Ana Demo'], ['number', 'secret', '0000 0000 0000 1234'], ['expires', 'text', '08/29'], ['code', 'secret', '000']], { favorite: true }),
  make('bank', 'Savings', 'home', [['bank', 'text', 'Río Bank'], ['account', 'secret', '0000001234']]),
  make('wifi', 'Home Wi-Fi', 'home', [['network', 'text', 'Casa Demo'], ['password', 'secret', 'lluvia-tren-verde-luz']]),
  make('note', 'Garage code', 'home', [], { notes: '0000, then the green key.' }),
  make('note', 'Recovery codes', 'work', [], { guarded: true, notes: 'DEMO-1111\nDEMO-2222' }),
  make('identity', 'Ana Demo', 'home', [['name', 'text', 'Ana Demo'], ['email', 'text', 'ana@example.com'], ['address', 'long', '1 Fictional Street\nExample City']]),
  make('document', 'Passport', 'trips', [['name', 'text', 'Ana Demo'], ['number', 'secret', 'X0000000'], ['expires', 'text', '2031-03-31']]),
  make('license', 'Pixel Editor', 'work', [['product', 'text', 'Pixel Editor 4'], ['key', 'secret', 'DEMO-AAAA-BBBB']]),
  make('server', 'Test server', 'work', [['host', 'text', 'server.example.com'], ['username', 'text', 'demo'], ['password', 'secret', 'K4!pLz9@wQx2Vn']]),
];
items[0]!.old.push({ field: items[0]!.fields[1]!.id, value: 'Marea-Cobre-71', until: now - 3 * DAY });
if (query.has('empty')) items.length = 0;

const get = (id: string) => items.find((item) => item.id === id) ?? (fail('missing') as never);
const allowed = (id: string) => { const item = get(id); if (item.guarded && granted !== id) fail('confirm'); return item; };
const password = (item: Item) => item.fields.find((field) => field.name === 'password')?.value;
const score = (text: string) => Math.min(4, Math.floor(text.length / 4));
const row = ({ id, kind, title, fields, folder, favorite, guarded, updated, deleted }: Item): Row =>
  ({ id, kind, title, subtitle: fields.find((field) => ['text', 'url'].includes(field.kind) && field.value)?.value ?? '', folder, favorite, guarded, updated, deleted });
const isIn = (item: Item, place: Place) =>
  place.kind === 'deleted' ? !!item.deleted : !item.deleted && (place.kind === 'all' || (place.kind === 'favorites' ? item.favorite : place.kind === 'kind' ? item.kind === place.id : item.folder === (place as { id: string }).id));
const plain = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
const change = (ids: string[], work: (item: Item) => void) => items.filter((item) => ids.includes(item.id)).forEach(work);
const set = (next: VaultState) => { state = next; granted = ''; emit('vault-state', null); };
const check = (text: string) => { if ([...text].length < 10) fail('password'); };
const KEY = 'DEMO1-FICT1-ONAL2-KEY34-ABCDE-FGHJK-45';

function repeats(): Repeats[] {
  const one = (line: number | null, kind: Kind, title: string, folder: string | null, names: string, notes = false): Repeat => ({
    line, folder, notes, has: names.split(' ').filter(Boolean).map((name) => ({ name, label: '' })),
    row: { id: '', kind, title, subtitle: '', folder: null, favorite: false, guarded: false, updated: now, deleted: null },
  });
  return [
    { why: 'number', best: 1, copies: 2, ones: [one(12, 'note', 'My blue card', 'Home', '', true), one(31, 'card', 'Blue card', 'Home', 'holder number code expires')] },
    { why: 'account', best: null, copies: 1, ones: [one(null, 'login', 'Luna Mail', 'Home', 'username password website', true), one(8, 'login', 'Luna', null, 'username password website')] },
    { why: 'same', best: 0, copies: 2, ones: [one(4, 'login', 'Costa Hotels', 'Trips', 'username password website'), one(19, 'login', 'Costa Hotels', 'Trips', 'username password website')] },
  ];
}

export const demo: Api = {
  ready: async () => {},
  on: async (event, run) => {
    const all = listeners.get(event) ?? new Set();
    listeners.set(event, all.add(run as never));
    return () => all.delete(run as never);
  },
  settings: async () => settings,
  saveSettings: async (next) => { settings = next; },
  welcome: async () => settings,
  state: async () => state,
  create: async (text) => { if (text.length < 10) fail('short'); items.length = 0; set('open'); return KEY; },
  unlock: async (text) => { check(text); set('open'); return state; },
  lock: async () => set('locked'),
  touch: async () => {},
  changePassword: async (current, next) => { if (current !== null) check(current); if (next.length < 10) fail('short'); set('open'); return KEY; },
  startOver: async () => { items.length = 0; set('new'); },
  view: async (place, search) => {
    const counts: Record<string, number> = {};
    const count = (key: string) => (counts[key] = (counts[key] ?? 0) + 1);
    for (const item of items) {
      if (item.deleted) { count('deleted'); continue; }
      for (const key of ['all', item.kind, item.favorite && 'favorites', item.folder]) if (key) count(key);
    }
    const words = plain(search).split(/\s+/);
    const says = (item: Item) => words.every((word) => plain([item.title, ...item.fields.filter((field) => field.kind !== 'secret').map((field) => field.value)].join('\n')).includes(word));
    const rows = items.filter((item) => isIn(item, place) && says(item)).map(row);
    rows.sort((a, b) => (settings.sort === 'title' ? plain(a.title).localeCompare(plain(b.title)) : b.updated - a.updated));
    return { rows, folders: folders.map((folder) => ({ ...folder })), counts };
  },
  item: async (id) => {
    const item = get(id);
    const own = password(item);
    return {
      row: row(item), fields: item.fields.map((field) => ({ ...field, value: field.kind === 'secret' ? null : field.value })), notes: item.guarded ? null : item.notes, created: item.created, renewed: item.renewed,
      old: item.old.map(({ field, until }) => ({ field, name: '', label: '', until })), files: item.files.map((file) => ({ ...file })), strength: own ? score(own) : null, reused: own ? items.filter((other) => other !== item && !other.deleted && password(other) === own).length : 0,
    };
  },
  confirm: async (id, text) => { check(text); granted = id; },
  secret: async (id, part) => { const item = allowed(id); return part.kind === 'notes' ? item.notes : part.kind === 'old' ? item.old[part.id]!.value : item.fields.find((field) => field.id === part.id)!.value; },
  copy: async (id) => { allowed(id); },
  copyText: async () => {},
  edit: async (id) => { const { kind, title, folder, favorite, guarded, fields, notes } = allowed(id); return structuredClone({ id, kind, title, folder, favorite, guarded, fields, notes }); },
  save: async (draft) => {
    if (!draft.title.trim()) fail('title');
    if (draft.id) Object.assign(allowed(draft.id), draft, { updated: Date.now() });
    else items.push({ ...draft, id: crypto.randomUUID(), created: Date.now(), updated: Date.now(), renewed: Date.now(), deleted: null, old: [], files: [] });
    kept = null;
    return draft.id ?? items.at(-1)!.id;
  },
  keepDraft: async (draft) => { kept = draft; },
  draft: async () => kept,
  favorite: async (ids, on) => change(ids, (item) => (item.favorite = on)),
  move: async (ids, folder) => change(ids, (item) => (item.folder = folder)),
  remove: async (ids) => change(ids, (item) => (item.deleted = Date.now())),
  restore: async (ids) => change(ids, (item) => (item.deleted = null)),
  erase: async (ids) => { for (const id of ids) items.splice(items.findIndex((item) => item.id === id), 1); },
  saveFolder: async (id, name) => {
    if (!name.trim()) fail('name');
    if (folders.some((folder) => folder.id !== id && plain(folder.name) === plain(name.trim()))) fail('same_name');
    const folder = folders.find((one) => one.id === id);
    if (folder) folder.name = name.trim(); else folders.push({ id: (id = crypto.randomUUID()), name: name.trim() });
    return id!;
  },
  deleteFolder: async (id) => { folders.splice(folders.findIndex((folder) => folder.id === id), 1); items.forEach((item) => { if (item.folder === id) item.folder = null; }); },
  openSite: async () => {},
  generate: async (recipe) => {
    const pick = (from: string[]) => from[crypto.getRandomValues(new Uint32Array(1))[0]! % from.length]!;
    if (recipe.kind === 'words') return { value: Array.from({ length: recipe.count }, () => pick(recipe.spanish ? ['lluvia', 'tren', 'verde', 'luz', 'marea'] : ['river', 'amber', 'cloud', 'stone', 'maple'])).join(recipe.separator), bits: recipe.count * 11 };
    return { value: Array.from({ length: recipe.length }, () => pick([...'abcdefghjkmnpqrstuvwxyz', ...(recipe.upper ? 'ABCDEFGHJKMNPQ' : ''), ...(recipe.digits ? '23456789' : ''), ...(recipe.signs ? '!@#$%&*' : '')])).join(''), bits: recipe.length * 6 };
  },
  strength: async (text) => score(text),
  report: async () => {
    const all = items.filter((item) => !item.deleted && password(item));
    const same = [...new Set(all.map(password))].map((one) => all.filter((item) => password(item) === one)).filter((group) => group.length > 1).map((group) => group.map(row));
    return { total: all.length, weak: all.filter((item) => score(password(item)!) < 3).map(row), reused: same, old: all.filter((item) => now - item.renewed > 365 * DAY).map(row) };
  },
  addFile: async (id) => { get(id).files.push({ id: crypto.randomUUID(), name: 'fictional.pdf', size: 48_000 }); return true; },
  saveFile: async () => true,
  removeFile: async (id, file) => { const item = allowed(id); item.files = item.files.filter((one) => one.id !== file); },
  chooseCsv: async () => ({ name: 'lastpass_export.csv', total: 42, kinds: { login: 36, note: 4, card: 2 }, skipped: 1, groups: repeats() }),
  importCsv: async (choices) => 38 + choices.filter((one) => one === null).length,
  trashCsv: async () => {},
  forgetCsv: async () => {},
  exportBackup: async () => ({ settings: (settings = { ...settings, backup: Date.now() }), lost: [] }),
  chooseBackup: async () => 'Vault vlv 2026-12-01.vaultvlv',
  openBackup: async (text) => { check(text); return { total: 18, new: 2, newer: 1 }; },
  mergeBackup: async () => ({ count: 3, lost: [] }),
  adoptBackup: async (text) => { check(text); set('open'); return { count: items.length, lost: [] }; },
  forgetBackup: async () => {},
  quickReady: async () => {},
  hideQuick: async () => {},
  openInMain: async () => {},
  quickUse: async (id) => { allowed(id); return false; },
  isTrusted: async () => false,
  askForTrust: async () => {},
  loginStatus: async () => 'off',
  setLogin: async (on) => (on ? 'on' : 'off'),
  leaving: async () => {},
  quit: async () => {},
  restart: async () => {},
  updateStatus: async () => update,
  checkUpdate: async () => { update = { ...update, phase: 'found', version: '9.9.9', notes: '## Changes\n- Something fictional' }; emit('update-changed', null); },
  installUpdate: async () => {},
  openPage: async () => {},
};
export type { Field };
