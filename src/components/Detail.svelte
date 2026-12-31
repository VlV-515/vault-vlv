<script lang="ts">
  import { Copy, Download, Ellipsis, ExternalLink, Eye, EyeOff, LockKeyhole, Paperclip, Pencil, Repeat2, RotateCcw, Star, Trash } from '@lucide/svelte';
  import { api } from '../lib/api';
  import { app } from '../lib/app.svelte';
  import { day, exact, many, size, t } from '../lib/i18n.svelte';
  import { fieldLabel } from '../lib/kinds';
  import { itemMenu } from '../lib/menus';
  import type { Part, Shown, ShownField } from '../lib/types';
  import Badge from './Badge.svelte';
  import Strength from './Strength.svelte';

  let { item }: { item: Shown } = $props();
  const { row } = $derived(item);
  const folder = $derived(app.view?.folders.find((one) => one.id === row.folder)?.name);
  /** What the user asked to see. A change of the item hides it again. */
  let seen = $state<Record<string, string>>({});
  // svelte-ignore state_referenced_locally
  let updated = row.updated;
  $effect(() => {
    if (row.updated !== updated) [seen, updated] = [{}, row.updated];
  });

  const key = (part: Part) => `${part.kind}:${'id' in part ? part.id : ''}`;
  async function toggle(part: Part) {
    const at = key(part);
    if (at in seen) return void delete seen[at];
    const value = await app.guard(row.id, () => api.secret(row.id, part));
    if (value !== null) seen[at] = value;
  }
  const partOf = (field: ShownField): Part => ({ kind: 'field', id: field.id });
  const nameOf = (id: string) => {
    const field = item.fields.find((one) => one.id === id);
    return field ? fieldLabel(field) : t('fieldOther');
  };
  const isSeen = (value: string | null | undefined) => value !== null && value !== undefined;
  const notes: Part = { kind: 'notes' };
  const note = $derived(item.notes ?? seen[key(notes)]);

  async function addFile() {
    if (!(await app.guard(row.id, () => api.addFile(row.id)))) return;
    await app.reload();
    app.say(t('fileAdded'));
  }
  async function saveFile(id: string) {
    if (await app.guard(row.id, () => api.saveFile(row.id, id))) app.say(t('fileSaved'));
  }
  const removeFile = (id: string, name: string) =>
    app.ask({ title: t('removeFileTitle', { name }), text: t('removeFileText'), action: t('delete'), run: async () => {
      if (await app.guard(row.id, async () => (await api.removeFile(row.id, id), true))) await app.reload();
    } });
</script>

{#snippet line(label: string, part: Part, value: string | null | undefined, secret: boolean, under = '', link = false)}
  <div class="line">
    <button class="value grow" title={t('copyField', { name: label })} onclick={() => app.copy(row.id, part)}>
      <small>{label}</small>
      <span class={{ mono: secret }}>{#if isSeen(value)}{value}{:else}<span aria-label={t('hidden')}>••••••••••</span>{/if}</span>
      {#if under}<small>{under}</small>{/if}
    </button>
    {#if link && part.kind === 'field'}<button class="square" aria-label={t('openSite')} title={t('openSite')} onclick={() => app.run(() => api.openSite(row.id, part.id))}><ExternalLink size={17} /></button>{/if}
    {#if secret}<button class="square" aria-label={t(isSeen(value) ? 'hideField' : 'showField', { name: label })} title={t(isSeen(value) ? 'hideField' : 'showField', { name: label })} onclick={() => toggle(part)}>{#if isSeen(value)}<EyeOff size={17} />{:else}<Eye size={17} />{/if}</button>{/if}
    <button class="square" aria-label={t('copyField', { name: label })} title={t('copyField', { name: label })} onclick={() => app.copy(row.id, part)}><Copy size={17} /></button>
  </div>
{/snippet}

<article aria-labelledby="item-title">
  <header data-tauri-drag-region>
    <Badge kind={row.kind} big />
    <div class="grow">
      <h1 id="item-title">{row.title}</h1>
      <p class="muted">{t(`one.${row.kind}`)}{folder ? ` · ${folder}` : ''}</p>
    </div>
    <div class="actions">
      {#if !row.deleted}
        <button class="square" aria-pressed={row.favorite} aria-label={t(row.favorite ? 'unfavorite' : 'favorite')} title={t(row.favorite ? 'unfavorite' : 'favorite')} onclick={() => app.favorite([row.id], !row.favorite)}><Star size={18} fill={row.favorite ? 'currentColor' : 'none'} /></button>
        <button class="square" aria-label={t('edit')} title={t('edit')} onclick={app.edit}><Pencil size={18} /></button>
      {/if}
      <button class="square" aria-label={t('more')} title={t('more')} onclick={(event) => itemMenu(event.currentTarget, row)}><Ellipsis size={18} /></button>
    </div>
  </header>

  {#if row.deleted}
    <div class="gone card"><span class="grow">{t('isDeleted', { date: day(row.deleted + 30 * 86_400_000) })}</span><button class="primary wide" onclick={() => app.restore([row.id])}><RotateCcw size={16} />{t('restore')}</button></div>
  {/if}
  {#if row.guarded}<p class="guard small muted"><LockKeyhole size={15} />{t('isGuarded')}</p>{/if}

  {#if item.fields.length}
    <div class="card">
      {#each item.fields as field (field.id)}
        {@render line(fieldLabel(field), partOf(field), field.value ?? seen[key(partOf(field))], field.kind === 'secret', '', field.kind === 'url')}
      {/each}
    </div>
  {/if}
  {#if item.strength !== null}
    <div class="health">
      <Strength score={item.strength} />
      {#if item.reused}<button class="small wrong again" onclick={() => app.open('report')}><Repeat2 size={15} />{many(item.reused, 'reusedOne', 'reusedMany')}</button>{:else}<span class="small muted">{t('notReused')}</span>{/if}
    </div>
  {/if}

  {#if note !== '' || row.kind === 'note'}
    <h2>{t(row.kind === 'note' ? 'noteText' : 'notes')}</h2>
    <div class="card note">
      <p class="grow can-select">{#if note === undefined}<span aria-label={t('hidden')}>••••••••••</span>{:else}{note}{/if}</p>
      {#if row.guarded}<button class="square" aria-label={t(note === undefined ? 'show' : 'hide')} title={t(note === undefined ? 'show' : 'hide')} onclick={() => toggle(notes)}>{#if note === undefined}<Eye size={17} />{:else}<EyeOff size={17} />{/if}</button>{/if}
      <button class="square" aria-label={t('copy')} title={t('copy')} onclick={() => app.copy(row.id, notes)}><Copy size={17} /></button>
    </div>
  {/if}

  {#if item.files.length || !row.deleted}
    <h2>{t('files')}</h2>
    <div class="card">
      {#each item.files as file (file.id)}
        <div class="line">
          <button class="value grow" title={t('saveFile', { name: file.name })} onclick={() => saveFile(file.id)}><span class="cut">{file.name}</span><small>{size(file.size)}</small></button>
          <button class="square" aria-label={t('saveFile', { name: file.name })} title={t('saveFile', { name: file.name })} onclick={() => saveFile(file.id)}><Download size={17} /></button>
          {#if !row.deleted}<button class="square" aria-label={t('removeFile', { name: file.name })} title={t('removeFile', { name: file.name })} onclick={() => removeFile(file.id, file.name)}><Trash size={17} /></button>{/if}
        </div>
      {/each}
      {#if !row.deleted}<button class="attach" onclick={addFile}><Paperclip size={17} /><span class="grow">{t('addFile')}<small>{t('addFileText')}</small></span></button>{/if}
    </div>
  {/if}

  {#if item.old.length}
    <details>
      <summary>{t('previous')} <span class="muted">{item.old.length}</span></summary>
      <div class="card">
        {#each item.old as old, i (i)}{@render line(old.name === 'notes' ? t('notes') : old.name || old.label ? fieldLabel(old) : nameOf(old.field), { kind: 'old', id: i }, seen[`old:${i}`], true, t('until', { date: exact(old.until) }))}{/each}
      </div>
    </details>
  {/if}
  <p class="dates small muted">{t('dates', { updated: exact(row.updated), created: day(item.created) })}</p>
</article>

<style>
  article { height: 100%; padding: 28px 36px 40px; overflow-y: auto; }
  article > :global(*) { max-width: 720px; }
  header { display: flex; align-items: center; gap: 14px; margin-bottom: 20px; }
  h1 { margin: 0; font-size: 22px; line-height: 1.25; color: var(--strong); overflow-wrap: anywhere; }
  h2 { margin: 22px 0 8px; font-size: 13px; color: var(--muted); }
  .actions { display: flex; flex: none; }
  .line { display: flex; align-items: center; gap: 2px; min-height: 58px; padding-right: 9px; }
  .line + .line, .line + .attach { border-top: 1px solid var(--line); }
  .line + .attach { border-top-left-radius: 0; border-top-right-radius: 0; }
  .value { align-self: stretch; display: flex; flex-direction: column; justify-content: center; padding: 8px 8px 8px 15px; border-radius: 11px; color: var(--strong); overflow-wrap: anywhere; white-space: pre-wrap; }
  .value:hover { background: var(--raised); }
  .value:focus-visible, .attach:focus-visible { outline-offset: -2px; }
  small { display: block; color: var(--muted); font-size: 12px; font-weight: 400; }
  .health { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 18px; margin-top: 12px; }
  .again { display: flex; align-items: center; gap: 7px; }
  .again:hover { text-decoration: underline; }
  .guard { display: flex; align-items: center; gap: 7px; margin: -6px 0 12px; }
  .gone { display: flex; align-items: center; gap: 14px; margin-bottom: 18px; padding: 12px 14px; }
  .note { display: flex; align-items: flex-start; gap: 2px; padding: 9px; }
  .note p { padding: 5px 6px; color: var(--strong); overflow-wrap: anywhere; white-space: pre-wrap; -webkit-user-select: text; user-select: text; }
  .attach { display: flex; align-items: center; gap: 12px; width: 100%; min-height: 56px; padding: 8px 15px; border-radius: 11px; color: var(--accent-ink); font-weight: 600; }
  .attach:hover { background: var(--raised); }
  details { margin-top: 20px; }
  summary { width: fit-content; margin-bottom: 8px; font-size: 13px; font-weight: 600; cursor: pointer; }
  .dates { margin-top: 22px; }
  @media (max-width: 960px) { article { padding: 22px 20px 32px; } }
</style>
