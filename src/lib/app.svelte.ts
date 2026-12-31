/** What the window shows, and everything that can be done in it. */
import type { MenuAt } from '../components/Menu.svelte';
import { api, asError } from './api';
import { errorText, language, many, t } from './i18n.svelte';
import { blank, complete, tidy } from './kinds';
import type { AppError, Draft, Kind, Part, Place, Row, Settings, Shown, Update, VaultState, View } from './types';

export interface Question { title: string; text: string; action: string; run: () => unknown; back?: Dialog; calm?: boolean }
export type Tab = 'general' | 'security' | 'quick' | 'files' | 'updates' | 'about';
export type Dialog =
  | { kind: 'ask'; question: Question }
  | { kind: 'folder'; id: string | null; name: string; then?: (id: string) => unknown }
  | { kind: 'settings'; tab: Tab }
  | { kind: 'confirm'; id: string; answer: (ok: boolean) => void }
  | { kind: 'password' }
  | { kind: 'import' }
  | { kind: 'restore' };
export type Screen = 'items' | 'generator' | 'report';

const month = 30 * 86_400_000;
const nothing: Update = { phase: 'idle', version: null, notes: '', percent: 0, error: null };

class App {
  settings = $state.raw({} as Settings);
  state = $state<VaultState | null>(null);
  /** Shown once, right after it is made. */
  recovery = $state<{ key: string; changed: boolean } | null>(null);
  view = $state.raw<View | null>(null);
  place = $state.raw<Place>({ kind: 'all' });
  search = $state('');
  screen = $state<Screen>('items');
  item = $state.raw<Shown | null>(null);
  draft = $state<Draft | null>(null);
  choosing = $state(false);
  chosen = $state.raw<string[]>([]);
  dialog = $state.raw<Dialog | null>(null);
  menu = $state.raw<MenuAt | null>(null);
  toast = $state.raw<{ text: string; undo?: () => unknown } | null>(null);
  error = $state.raw<AppError | null>(null);
  broken = $state.raw<AppError | null>(null);
  update = $state.raw<Update>(nothing);

  /** Something half written waits, sealed, for the vault to open. */
  waiting = false;
  /** It closed while the recovery key was in sight. */
  #missed = false;
  #before = '';
  #timer = 0;
  #keeping = 0;
  #touched = 0;
  #asked = 0;

  start = async () => {
    this.broken = null;
    try {
      this.#use(await api.settings());
      if (!this.settings.welcomed) this.#use(await api.welcome(navigator.language.startsWith('es') ? 'es' : 'en'));
      await this.look();
      await this.loadUpdate();
    } catch (error) {
      this.broken = asError(error);
    }
  };

  #use(settings: Settings) {
    this.settings = settings;
    language.current = settings.language;
    document.documentElement.lang = settings.language;
    this.systemThemeChanged();
  }
  systemThemeChanged = () => (document.documentElement.dataset.theme = themeOf(this.settings));
  set = async (change: Partial<Settings>) => {
    const old = this.settings;
    this.error = null;
    this.#use({ ...old, ...change });
    try {
      await api.saveSettings(this.settings);
      if (change.sort) await this.refresh();
    } catch (error) {
      this.#use(old);
      this.fail(error);
    }
  };
  loadUpdate = async () => {
    this.update = await api.updateStatus();
    if (this.update.phase === 'installed') this.exit(api.restart);
  };

  /** The vault opened or closed, here or in the quick panel. */
  look = async () => {
    let state: VaultState;
    try {
      state = await api.state();
    } catch (error) {
      this.broken = asError(error);
      return;
    }
    if (state === this.state) return;
    if (state === 'locked' && this.recovery) [this.recovery, this.#missed] = [null, true];
    if (state !== 'open') this.#forget();
    if (state === 'open') {
      this.waiting = false;
      await this.refresh();
      const draft = await api.draft().catch(() => null);
      if (draft) {
        if (draft.id) await this.#load(draft.id);
        this.#edit(draft, '');
      } else if (this.view?.rows[0]) await this.#load(this.view.rows[0].id);
    }
    this.state = state;
    if (state === 'open' && this.#missed) {
      this.#missed = false;
      if (!this.recovery) this.ask({ title: t('recoveryMissedTitle'), text: t('recoveryMissed'), action: t('change'), calm: true, run: () => this.leave(() => (this.dialog = { kind: 'password' })) });
    }
  };
  /** Nothing of the vault stays in the window while it is closed. */
  #forget() {
    clearTimeout(this.#keeping);
    if (this.dirty) this.waiting = true;
    if (this.dialog?.kind === 'confirm') this.dialog.answer(false);
    [this.view, this.item, this.draft, this.dialog, this.menu, this.toast, this.error] = [null, null, null, null, null, null, null];
    [this.choosing, this.chosen, this.search, this.screen, this.place, this.#before] = [false, [], '', 'items', { kind: 'all' }, ''];
  }
  lock = async () => {
    await this.keep();
    await api.lock();
  };

  refresh = async () => {
    const turn = ++this.#asked;
    const view = await api.view(this.place, this.search);
    if (turn !== this.#asked) return;
    this.view = view;
    this.chosen = this.chosen.filter((id) => view.rows.some((row) => row.id === id));
  };
  /** Runs something and shows what went wrong. `null` if it did, or if the user said no. */
  run = async <T>(work: () => Promise<T>): Promise<T | null> => {
    this.error = null;
    try {
      return await work();
    } catch (error) {
      this.fail(error);
      return null;
    }
  };
  fail = (error: unknown) => {
    const failure = asError(error);
    if (failure.code === 'locked') return void this.look();
    this.error = failure;
  };
  /** After a backup: what could not be saved needs time to be read. */
  sayDone = (text: string, lost: string[]) => (lost.length ? this.say(t('lostFiles', { names: lost.join(', ') }), undefined, 30_000) : this.say(text));
  say = (text: string, undo?: () => unknown, time = undo ? 7000 : 3500) => {
    clearTimeout(this.#timer);
    this.toast = { text, undo };
    this.#timer = window.setTimeout(() => (this.toast = null), time);
  };

  /** Runs `then` now, or after the user agrees to lose what was not saved. */
  leave = (then: () => unknown) => {
    if (!this.dirty) {
      this.#close();
      return then();
    }
    this.ask({ title: t('discardTitle'), text: t('discardText'), action: t('discard'), run: () => { this.#close(); return then(); } });
  };
  get dirty() {
    return !!this.draft && JSON.stringify(tidy(this.draft)) !== this.#before;
  }
  #close() {
    clearTimeout(this.#keeping);
    if (this.draft) api.keepDraft(null).catch(() => {});
    this.draft = null;
  }
  ask = (question: Question) => (this.dialog = { kind: 'ask', question: { back: this.dialog ?? undefined, ...question } });

  go = (place: Place) => this.leave(async () => {
    [this.place, this.screen, this.choosing, this.chosen] = [place, 'items', false, []];
    await this.run(this.refresh);
    const first = this.view?.rows[0];
    if (!this.view?.rows.some((row) => row.id === this.item?.row.id)) await (first ? this.#load(first.id) : (this.item = null));
  });
  open = (screen: Screen) => this.leave(() => (this.screen = screen));
  find = async (text: string) => {
    this.search = text;
    this.screen = 'items';
    await this.run(this.refresh);
  };
  select = (id: string) => this.leave(() => this.#load(id));
  /** From the report or the quick panel: shows it wherever it is. */
  reveal = (id: string) => this.leave(async () => {
    if (this.state !== 'open') return;
    [this.screen, this.search, this.choosing] = ['items', '', false];
    if (!this.view?.rows.some((row) => row.id === id)) this.place = { kind: 'all' };
    await this.run(this.refresh);
    await this.#load(id);
  });
  async #load(id: string) {
    const item = await this.run(() => api.item(id));
    if (item) this.item = item;
  }
  /** After a change. */
  reload = async () => {
    await this.run(this.refresh);
    const id = this.item?.row.id;
    if (!id) return;
    this.item = await api.item(id).catch(() => null);
  };

  /** Asks for the master password if the item is guarded, and tries again. */
  guard = async <T>(id: string, work: () => Promise<T>): Promise<T | null> => {
    this.error = null;
    try {
      return await work();
    } catch (error) {
      if (asError(error).code !== 'confirm') return this.fail(error), null;
      const ok = await new Promise<boolean>((answer) => (this.dialog = { kind: 'confirm', id, answer }));
      return ok ? this.run(work) : null;
    }
  };
  copy = async (id: string, part: Part) => {
    const done = await this.guard(id, async () => (await api.copy(id, part), true));
    if (done) this.sayCopied();
  };
  copyText = async (text: string) => {
    if (await this.run(async () => (await api.copyText(text), true))) this.sayCopied();
  };
  sayCopied = () => this.say(this.settings.clear_after ? t('copiedFor', { n: this.settings.clear_after }) : t('copied'));

  create = (kind: Kind) => this.leave(() => {
    this.screen = 'items';
    [this.choosing, this.chosen] = [false, []];
    this.#edit(blank(kind, this.place.kind === 'folder' ? this.place.id : null, this.place.kind === 'favorites'));
  });
  edit = async () => {
    const id = this.item?.row.id;
    if (!id || this.item?.row.deleted) return;
    const draft = await this.guard(id, () => api.edit(id));
    if (draft) this.#edit(complete(draft));
  };
  #edit(draft: Draft, before = JSON.stringify(tidy(draft))) {
    this.#before = before;
    this.draft = draft;
  }
  /** Seals what is being written, in case the vault closes by itself. */
  keep = async () => {
    clearTimeout(this.#keeping);
    if (this.dirty) await api.keepDraft($state.snapshot(this.draft)).catch(() => {});
  };
  written = () => {
    clearTimeout(this.#keeping);
    this.#keeping = window.setTimeout(this.keep, 400);
  };
  save = async (): Promise<boolean> => {
    const { draft } = this;
    if (!draft) return true;
    clearTimeout(this.#keeping);
    const plain = tidy($state.snapshot(draft));
    const work = () => api.save(plain);
    const id = await (draft.id ? this.guard(draft.id, work) : this.run(work));
    if (!id) return false;
    this.draft = null;
    await this.run(this.refresh);
    // What was just saved has to be in sight.
    if (!this.view?.rows.some((row) => row.id === id)) {
      [this.place, this.search] = [{ kind: 'all' }, ''];
      await this.run(this.refresh);
    }
    await this.#load(id);
    this.say(t('saved'));
    return true;
  };

  /** Returns what went wrong, to say it beside the name. */
  saveFolder = async (id: string | null, name: string): Promise<{ id: string } | { error: string }> => {
    try {
      const saved = await api.saveFolder(id, name);
      await this.run(this.refresh);
      return { id: saved };
    } catch (error) {
      return { error: errorText(asError(error).code) };
    }
  };
  deleteFolder = async (id: string) => {
    if (this.draft?.folder === id) this.draft.folder = null;
    if (this.place.kind === 'folder' && this.place.id === id) this.place = { kind: 'all' };
    await this.#change(() => api.deleteFolder(id));
  };
  favorite = (ids: string[], on: boolean) => this.#change(() => api.favorite(ids, on));
  move = (ids: string[], folder: string | null) => this.#change(() => api.move(ids, folder));
  remove = (ids: string[]) => this.#away(ids, api.remove, many(ids.length, 'deletedOne', 'deletedMany'), () => api.restore(ids));
  restore = (ids: string[]) => this.#away(ids, api.restore, many(ids.length, 'restoredOne', 'restoredMany'));
  erase = (rows: Row[]) => {
    const ids = rows.map((row) => row.id);
    const title = rows.length === 1 ? t('eraseTitle', { name: rows[0]!.title }) : t('eraseMany', { n: rows.length });
    this.ask({ title, text: t('eraseText'), action: t('erase'), run: () => this.#away(ids, api.erase) });
  };
  async #change(work: () => Promise<unknown>) {
    await this.run(work);
    await this.reload();
  }
  /** They leave the list, and the next one takes the place of the open one. */
  async #away(ids: string[], work: (ids: string[]) => Promise<void>, text?: string, undo?: () => Promise<void>) {
    const rows = this.view?.rows ?? [];
    const at = rows.findIndex((row) => row.id === this.item?.row.id);
    const next = rows.slice(at).concat(rows.slice(0, at).reverse()).find((row) => !ids.includes(row.id));
    if (!(await this.run(async () => (await work(ids), true)))) return;
    [this.choosing, this.chosen] = [false, []];
    await this.run(this.refresh);
    if (this.item && ids.includes(this.item.row.id)) await (next ? this.#load(next.id) : (this.item = null));
    if (text) this.say(text, undo && (async () => { await this.run(undo); await this.run(this.refresh); if (ids[0]) await this.#load(ids[0]); }));
  }

  get backupDue() {
    return !!this.view?.counts.all && Date.now() - (this.settings.backup ?? 0) > month;
  }
  backup = async () => {
    const date = new Date();
    const name = [date.getFullYear(), date.getMonth() + 1, date.getDate()].map((n) => String(n).padStart(2, '0')).join('-');
    const done = await this.run(() => api.exportBackup(`Vault vlv ${name}`));
    if (!done) return;
    this.#use(done.settings);
    this.sayDone(t('backupDone'), done.lost);
  };

  /** The user is here: the vault stays open. */
  here = () => {
    if (this.state !== 'open' || Date.now() - this.#touched < 10_000) return;
    this.#touched = Date.now();
    api.touch().catch(() => {});
  };
  quit = async () => {
    await api.leaving(this.dirty || this.waiting);
    this.exit(api.quit);
  };
  /** The app closes: also asks for what waits behind the lock. */
  exit = (then: () => unknown) => {
    if (!this.waiting) return this.leave(then);
    this.ask({ title: t('discardTitle'), text: t('discardText'), action: t('discard'), run: then });
  };
  errorText = () => (this.error ? errorText(this.error.code) : '');
}

export function themeOf({ theme }: Settings): string {
  return theme === 'system' ? (matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark') : theme;
}

export const app = new App();
