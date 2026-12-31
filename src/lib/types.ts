/** What the Rust side sends and takes. */
export type Language = 'en' | 'es';
export type Theme = 'system' | 'dark' | 'light';
export type Sort = 'title' | 'updated';
export type Kind = 'login' | 'note' | 'card' | 'bank' | 'identity' | 'wifi' | 'license' | 'server' | 'document';
export type FieldKind = 'text' | 'secret' | 'url' | 'long';
export type VaultState = 'new' | 'locked' | 'open' | 'recovered';
export type Page = 'project' | 'sourceforge' | 'author' | 'license';
export type LoginItem = 'on' | 'off' | 'approval';

export interface AppError { code: string; detail: string }
export interface Shortcut { keys: string; label: string }
export interface Settings {
  language: Language;
  theme: Theme;
  sort: Sort;
  /** Minutes. 0 is never. */
  lock_after: number;
  /** Seconds. 0 is always. */
  clear_after: number;
  menu_bar: boolean;
  shortcut: Shortcut | null;
  paste: boolean;
  auto_update: boolean;
  backup: number | null;
  welcomed: boolean;
}

export interface Row {
  id: string;
  kind: Kind;
  title: string;
  subtitle: string;
  folder: string | null;
  favorite: boolean;
  guarded: boolean;
  updated: number;
  deleted: number | null;
}
export interface Folder { id: string; name: string }
export interface View { rows: Row[]; folders: Folder[]; counts: Record<string, number> }
export type Place = { kind: 'all' | 'favorites' | 'deleted' } | { kind: 'kind'; id: Kind } | { kind: 'folder'; id: string };

/** `value` is `null` while it is hidden. */
export interface ShownField { id: string; name: string; label: string; kind: FieldKind; value: string | null }
export interface Shown {
  row: Row;
  fields: ShownField[];
  notes: string | null;
  created: number;
  renewed: number;
  old: { field: string; name: string; label: string; until: number }[];
  files: { id: string; name: string; size: number }[];
  /** From 0 to 4. */
  strength: number | null;
  reused: number;
}
export type Part = { kind: 'field'; id: string } | { kind: 'notes' } | { kind: 'old'; id: number };

export interface Field { id: string; name: string; label: string; kind: FieldKind; value: string }
export interface Draft {
  id: string | null;
  kind: Kind;
  title: string;
  folder: string | null;
  favorite: boolean;
  guarded: boolean;
  fields: Field[];
  notes: string;
}

export type Recipe =
  | { kind: 'letters'; length: number; upper: boolean; digits: boolean; signs: boolean; clear: boolean }
  | { kind: 'words'; count: number; spanish: boolean; separator: string; capitals: boolean; digit: boolean };
export interface Made { value: string; bits: number }
/** `lost`: attachments that could not be read. */
export interface Done { count: number; lost: string[] }
export interface Report { total: number; weak: Row[]; reused: Row[][]; old: Row[] }
export interface Repeat { line: number | null; row: Row; folder: string | null; has: { name: string; label: string }[]; notes: boolean }
/** Items that say the same, or are about the same thing. `best` is the one to keep, if it is clear. */
export interface Repeats { why: 'same' | 'account' | 'number' | 'title'; best: number | null; ones: Repeat[]; copies: number }
export interface Csv { name: string; total: number; kinds: Partial<Record<Kind, number>>; groups: Repeats[]; skipped: number }
export interface BackupInfo { total: number; new: number; newer: number }
export interface Update {
  phase: 'idle' | 'checking' | 'latest' | 'found' | 'downloading' | 'ready' | 'installing' | 'installed';
  version: string | null;
  notes: string;
  percent: number;
  error: AppError | null;
}

export type MenuEvent = 'about' | 'settings' | 'new-item' | 'new-folder' | 'import' | 'backup' | 'search' | 'generator' | 'report' | 'updates' | 'quit';
export interface Events {
  menu: MenuEvent;
  'vault-state': null;
  'settings-changed': null;
  'update-changed': null;
  'open-item': string;
  'quick-shown': null;
}
