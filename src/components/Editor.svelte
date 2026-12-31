<script lang="ts">
  import { ArrowLeft, Plus, WandSparkles, X } from '@lucide/svelte';
  import { api } from '../lib/api';
  import { app } from '../lib/app.svelte';
  import { t } from '../lib/i18n.svelte';
  import { fieldLabel } from '../lib/kinds';
  import { under } from './Menu.svelte';
  import type { Draft, Field, FieldKind } from '../lib/types';
  import Badge from './Badge.svelte';
  import Generator from './Generator.svelte';
  import Option from './Option.svelte';
  import Secret from './Secret.svelte';
  import Strength from './Strength.svelte';
  import Switch from './Switch.svelte';

  let { draft }: { draft: Draft } = $props();
  let form: HTMLFormElement;
  let making = $state('');
  let score = $state(0);
  let busy = $state(false);
  const types: FieldKind[] = ['text', 'secret', 'url', 'long'];
  const password = $derived(draft.fields.find((field) => field.name === 'password'));

  $effect(() => {
    const text = password?.value;
    const hints = [draft.title, ...draft.fields.filter((field) => field.kind !== 'secret').map((field) => field.value)];
    if (!text) return;
    const timer = setTimeout(() => api.strength(text, hints).then((found) => (score = found)), 150);
    return () => clearTimeout(timer);
  });
  // Any change is sealed soon after, in case the vault closes by itself.
  $effect(() => {
    JSON.stringify(draft);
    app.written();
  });
  $effect(() => {
    if (!draft.id && !draft.title) form.querySelector<HTMLInputElement>('#title')?.focus();
  });

  async function save(event?: Event) {
    event?.preventDefault();
    if (busy) return;
    busy = true;
    const saved = await app.save();
    busy = false;
    if (!saved && app.error?.code === 'title') form.querySelector<HTMLInputElement>('#title')?.focus();
  }
  function addField(target: EventTarget | null) {
    app.menu = { ...under(target), label: t('fieldKind'), items: types.map((kind) => ({ label: t(`fieldKind.${kind}`), run: () => add(kind) })) };
  }
  function add(kind: FieldKind) {
    const id = crypto.randomUUID();
    draft.fields.push({ id, name: '', label: '', kind, value: '' });
    setTimeout(() => document.getElementById(`label-${id}`)?.focus());
  }
  const remove = (field: Field) => (draft.fields = draft.fields.filter((one) => one.id !== field.id));
  function onkeydown(event: KeyboardEvent) {
    if (app.dialog || app.menu) return;
    if (event.metaKey && (event.key === 's' || event.key === 'Enter')) save(event);
    else if (event.key === 'Escape' && making) making = '';
    else if (event.key === 'Escape') app.leave(() => {});
  }
</script>

<svelte:window {onkeydown} />

<form bind:this={form} onsubmit={save} aria-labelledby="editor-title" autocomplete="off">
  <header data-tauri-drag-region>
    <button type="button" class="square" aria-label={t('back')} title={t('back')} onclick={() => app.leave(() => {})}><ArrowLeft size={19} /></button>
    <h1 id="editor-title" class="grow cut">{draft.id ? t('editTitle') : t('newTitle', { kind: t(`one.${draft.kind}`) })}</h1>
    <button class="primary" disabled={busy} title="⌘S">{t('save')}</button>
  </header>
  <div class="body">
    <div class="top">
      <Badge kind={draft.kind} big />
      <div class="grow"><label for="title">{t('title')}</label><input id="title" class="field" maxlength="200" bind:value={draft.title} aria-invalid={app.error?.code === 'title'} /></div>
    </div>

    {#each draft.fields as field (field.id)}
      <div class="one">
        {#if field.name}<label for="field-{field.id}">{fieldLabel(field)}</label>
        {:else}<div class="own"><input id="label-{field.id}" class="field small" maxlength="80" aria-label={t('fieldName')} placeholder={t('fieldName')} bind:value={field.label} /><button type="button" class="square" aria-label={t('removeField', { name: fieldLabel(field) })} title={t('removeField', { name: fieldLabel(field) })} onclick={() => remove(field)}><X size={16} /></button></div>{/if}
        {#if field.kind === 'secret'}
          <div class="secret">
            <Secret id="field-{field.id}" label={fieldLabel(field)} bind:value={field.value} />
            {#if field.name === 'password' || !field.name}<button type="button" class="square make" aria-expanded={making === field.id} aria-label={t('makePassword')} title={t('makePassword')} onclick={() => (making = making === field.id ? '' : field.id)}><WandSparkles size={17} /></button>{/if}
          </div>
          {#if field.name === 'password' && field.value && making !== field.id}<div class="score"><Strength {score} /></div>{/if}
          {#if making === field.id}<div class="card maker"><Generator onuse={(value) => { field.value = value; making = ''; }} /></div>{/if}
        {:else if field.kind === 'long'}<textarea id="field-{field.id}" class="field" aria-label={fieldLabel(field)} bind:value={field.value}></textarea>
        {:else}<input id="field-{field.id}" class="field" aria-label={fieldLabel(field)} spellcheck="false" autocapitalize="off" placeholder={field.kind === 'url' ? 'example.com' : undefined} bind:value={field.value} />{/if}
      </div>
    {/each}
    <button type="button" class="link wide more" onclick={(event) => addField(event.currentTarget)}><Plus size={16} />{t('addField')}</button>

    <div class="one"><label for="notes">{t(draft.kind === 'note' ? 'noteText' : 'notes')}</label><textarea id="notes" class={['field', draft.kind === 'note' && 'tall']} bind:value={draft.notes}></textarea></div>
    <div class="one">
      <label for="folder">{t('folder')}</label>
      <select id="folder" class="field" bind:value={draft.folder}><option value={null}>{t('noFolder')}</option>{#each app.view?.folders ?? [] as folder (folder.id)}<option value={folder.id}>{folder.name}</option>{/each}</select>
    </div>
    <div class="one"><Option title={t('guarded')} text={t('guardedText')}><Switch label={t('guarded')} on={draft.guarded} onchange={(on) => (draft.guarded = on)} /></Option></div>
  </div>
</form>

<style>
  form { display: flex; flex-direction: column; height: 100%; }
  header { display: flex; align-items: center; gap: 10px; padding: 14px 20px 12px 16px; border-bottom: 1px solid var(--line); }
  h1 { margin: 0; font-size: 17px; color: var(--strong); }
  .body { flex: 1; padding: 20px 36px 40px; overflow-y: auto; }
  .body > :global(*) { max-width: 640px; }
  .top { display: flex; align-items: flex-end; gap: 14px; }
  .top :global(span) { margin-bottom: -4px; }
  .one { margin-top: 16px; }
  label { display: block; margin-bottom: 6px; font-weight: 600; }
  .own { display: flex; align-items: center; gap: 4px; margin-bottom: 6px; }
  .own .field { width: 220px; height: 30px; }
  .secret { display: flex; align-items: center; gap: 6px; }
  .make { width: 36px; height: 36px; background: var(--raised); color: var(--accent-ink); }
  .score { margin-top: 8px; }
  .maker { margin-top: 8px; padding: 14px 16px; }
  .more { justify-content: flex-start; margin-top: 12px; }
  .tall { min-height: 240px; }
  @media (max-width: 960px) { .body { padding: 16px 20px 32px; } }
</style>
