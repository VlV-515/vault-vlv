/** The menus that open under a button. */
import { FolderInput, FolderPlus, Pencil, RotateCcw, ShieldX, Star, Trash } from '@lucide/svelte';
import { under, type Item } from '../components/Menu.svelte';
import { app } from './app.svelte';
import { t } from './i18n.svelte';
import { kinds, order } from './kinds';
import type { Folder, Row, Sort } from './types';

export function newItem(target: EventTarget | null) {
  if (!target) return;
  app.menu = { ...under(target), label: t('add'), items: order.map((kind) => ({ label: t(`one.${kind}`), icon: kinds[kind].icon, run: () => app.create(kind) })) };
}

export function sortMenu(target: EventTarget | null) {
  const sorts: Sort[] = ['title', 'updated'];
  app.menu = { ...under(target), label: t('sort'), items: sorts.map((sort) => ({ label: t(`sort.${sort}`), checked: app.settings.sort === sort, run: () => app.set({ sort }) })) };
}

export function moveMenu(target: EventTarget | null, ids: string[], current?: string | null) {
  const folders = app.view?.folders ?? [];
  const items: (Item | 'line')[] = [
    { label: t('noFolder'), checked: current === null, run: () => app.move(ids, null) },
    ...folders.map((folder) => ({ label: folder.name, checked: current === folder.id, run: () => app.move(ids, folder.id) })),
    'line',
    { label: t('newFolder'), icon: FolderPlus, run: () => (app.dialog = { kind: 'folder', id: null, name: '', then: (id) => app.move(ids, id) }) },
  ];
  app.menu = { ...under(target), label: t('move'), items };
}

export function itemMenu(target: EventTarget | null, row: Row, at?: { x: number; y: number }) {
  const place = at ?? under(target);
  const items: (Item | 'line')[] = row.deleted
    ? [
        { label: t('restore'), icon: RotateCcw, run: () => app.restore([row.id]) },
        { label: t('erase'), icon: ShieldX, danger: true, run: () => app.erase([row]) },
      ]
    : [
        { label: t(row.favorite ? 'unfavorite' : 'favorite'), icon: Star, run: () => app.favorite([row.id], !row.favorite) },
        { label: t('move'), icon: FolderInput, run: () => setTimeout(() => moveAt(place, row)) },
        'line',
        { label: t('delete'), icon: Trash, danger: true, run: () => app.leave(() => app.remove([row.id])) },
      ];
  app.menu = { ...place, label: row.title, items };
}
function moveAt(place: { x: number; y: number }, row: Row) {
  moveMenu(document.body, [row.id], row.folder);
  if (app.menu) app.menu = { ...app.menu, ...place };
}

export function folderMenu(target: EventTarget | null, folder: Folder, at?: { x: number; y: number }) {
  app.menu = {
    ...(at ?? under(target)),
    label: folder.name,
    items: [
      { label: t('editFolder'), icon: Pencil, run: () => (app.dialog = { kind: 'folder', id: folder.id, name: folder.name }) },
      { label: t('deleteFolder'), icon: Trash, danger: true, run: () => app.ask({ title: t('deleteFolderTitle', { name: folder.name }), text: t('deleteFolderText'), action: t('deleteFolder'), run: () => app.deleteFolder(folder.id) }) },
    ],
  };
}
