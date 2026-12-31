/** Calls to the Rust side. In a plain browser (`npm run dev`) a fictional vault answers instead. */
import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { AppError, BackupInfo, Done, Csv, Draft, Events, Language, LoginItem, Made, Page, Part, Place, Recipe, Report, Settings, Shown, Update, VaultState, View } from './types';

const native = {
  /** Shows the window. */
  ready: (): Promise<void> => invoke('ready'),
  on: <K extends keyof Events>(event: K, run: (value: Events[K]) => void): Promise<() => void> => listen<Events[K]>(event, ({ payload }) => run(payload)),
  settings: (): Promise<Settings> => invoke('settings'),
  saveSettings: (settings: Settings): Promise<void> => invoke('save_settings', { settings }),
  welcome: (language: Language): Promise<Settings> => invoke('welcome', { language }),

  state: (): Promise<VaultState> => invoke('vault_state'),
  /** Returns the recovery key, only this time. */
  create: (password: string): Promise<string> => invoke('create_vault', { password }),
  /** With the master password or the recovery key. */
  unlock: (secret: string): Promise<VaultState> => invoke('unlock', { secret }),
  lock: (): Promise<void> => invoke('lock_now'),
  touch: (): Promise<void> => invoke('touch'),
  /** Returns the new recovery key. `current` is not needed after opening with the recovery key. */
  changePassword: (current: string | null, password: string): Promise<string> => invoke('change_password', { current, password }),
  startOver: (): Promise<void> => invoke('start_over'),

  view: (place: Place, search: string): Promise<View> => invoke('view', { place, search }),
  item: (id: string): Promise<Shown> => invoke('show_item', { id }),
  confirm: (id: string, password: string): Promise<void> => invoke('confirm', { id, password }),
  secret: (id: string, part: Part): Promise<string> => invoke('secret', { id, part }),
  copy: (id: string, part: Part): Promise<void> => invoke('copy', { id, part }),
  copyText: (text: string): Promise<void> => invoke('copy_text', { text }),
  edit: (id: string): Promise<Draft> => invoke('edit_item', { id }),
  save: (draft: Draft): Promise<string> => invoke('save_item', { draft }),
  keepDraft: (draft: Draft | null): Promise<void> => invoke('keep_draft', { draft }),
  draft: (): Promise<Draft | null> => invoke('draft'),
  favorite: (ids: string[], on: boolean): Promise<void> => invoke('set_favorite', { ids, on }),
  move: (ids: string[], folder: string | null): Promise<void> => invoke('move_items', { ids, folder }),
  remove: (ids: string[]): Promise<void> => invoke('delete_items', { ids }),
  restore: (ids: string[]): Promise<void> => invoke('restore_items', { ids }),
  /** For good. */
  erase: (ids: string[]): Promise<void> => invoke('erase_items', { ids }),
  saveFolder: (id: string | null, name: string): Promise<string> => invoke('save_folder', { id, name }),
  deleteFolder: (id: string): Promise<void> => invoke('delete_folder', { id }),
  openSite: (id: string, field: string): Promise<void> => invoke('open_site', { id, field }),

  generate: (recipe: Recipe): Promise<Made> => invoke('generate', { recipe }),
  strength: (password: string, hints: string[]): Promise<number> => invoke('strength', { password, hints }),
  report: (): Promise<Report> => invoke('security_report'),

  /** These open the windows of macOS. Nothing comes back if the user cancels. */
  addFile: (id: string): Promise<boolean> => invoke('add_file', { id }),
  saveFile: (id: string, file: string): Promise<boolean> => invoke('save_file', { id, file }),
  removeFile: (id: string, file: string): Promise<void> => invoke('remove_file', { id, file }),
  chooseCsv: (): Promise<Csv | null> => invoke('choose_csv'),
  /** For each group, the one that stays, or `null` for all. */
  importCsv: (choices: (number | null)[]): Promise<number> => invoke('import_csv', { choices }),
  trashCsv: (): Promise<void> => invoke('trash_csv'),
  forgetCsv: (): Promise<void> => invoke('forget_csv'),
  exportBackup: (name: string): Promise<{ settings: Settings; lost: string[] } | null> => invoke('export_backup', { name }),
  chooseBackup: (): Promise<string | null> => invoke('choose_backup'),
  openBackup: (secret: string): Promise<BackupInfo> => invoke('open_backup', { secret }),
  mergeBackup: (): Promise<Done> => invoke('merge_backup'),
  adoptBackup: (secret: string): Promise<Done> => invoke('adopt_backup', { secret }),
  forgetBackup: (): Promise<void> => invoke('forget_backup'),

  /** The panel is drawn, and can be shown. */
  quickReady: (): Promise<void> => invoke('quick_ready'),
  hideQuick: (): Promise<void> => invoke('hide_quick'),
  openInMain: (id: string | null): Promise<void> => invoke('open_in_main', { id }),
  /** Says whether it was written in the app in front. */
  quickUse: (id: string, which: 'main' | 'name'): Promise<boolean> => invoke('quick_use', { id, which }),
  isTrusted: (): Promise<boolean> => invoke('is_trusted'),
  askForTrust: (): Promise<void> => invoke('ask_for_trust'),
  loginStatus: (): Promise<LoginItem> => invoke('login_status'),
  setLogin: (on: boolean): Promise<LoginItem> => invoke('set_login', { on }),
  /** The window heard that the user wants to quit, and says whether it has a question. */
  leaving: (asks: boolean): Promise<void> => invoke('leaving', { asks }),
  quit: (): Promise<void> => invoke('quit'),
  restart: (): Promise<void> => invoke('restart'),
  updateStatus: (): Promise<Update> => invoke('update_status'),
  checkUpdate: (): Promise<void> => invoke('check_update'),
  installUpdate: (): Promise<void> => invoke('install_update'),
  openPage: (page: Page): Promise<void> => invoke('open_page', { page }),
};
export type Api = typeof native;

export const api: Api = import.meta.env.DEV && typeof document !== 'undefined' && !isTauri() ? (await import('./demo')).demo : native;

export function asError(error: unknown): AppError {
  if (error && typeof error === 'object' && 'code' in error) return error as AppError;
  return { code: 'unknown', detail: String(error) };
}
