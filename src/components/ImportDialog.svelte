<script lang="ts">
  import { FileUp, TriangleExclamationPoint } from '@lucide/svelte';
  import { api, asError } from '../lib/api';
  import { app } from '../lib/app.svelte';
  import { errorText, kindText, many, t } from '../lib/i18n.svelte';
  import { kinds, order } from '../lib/kinds';
  import type { Csv } from '../lib/types';

  let dialog: HTMLDialogElement;
  let found = $state.raw<Csv | null>(null);
  let repeated = $state(false);
  let count = $state<number | null>(null);
  let error = $state('');
  let busy = $state(false);
  $effect(() => dialog.showModal());
  const total = $derived(found ? found.total - (repeated ? 0 : found.same) : 0);

  async function attempt(work: () => Promise<unknown>) {
    if (busy) return;
    [busy, error] = [true, ''];
    try {
      await work();
    } catch (failure) {
      error = errorText(asError(failure).code);
    } finally {
      busy = false;
    }
  }
  const choose = () => attempt(async () => (found = (await api.chooseCsv()) ?? found));
  const run = () => attempt(async () => { count = await api.importCsv(repeated); await app.reload(); });
  const trash = () => attempt(async () => { await api.trashCsv(); app.dialog = null; app.say(t('trashed')); });
  function close() {
    api.forgetCsv();
    app.dialog = null;
  }
</script>

{#snippet icon(Icon: (typeof kinds)[keyof typeof kinds]['icon'])}<Icon size={17} />{/snippet}

<dialog class="box" bind:this={dialog} aria-labelledby="import-title" oncancel={(event) => { event.preventDefault(); close(); }}>
  {#if count !== null}
    <h2 id="import-title">{many(count, 'importedTitle', 'importedTitleMany')}</h2>
    <p>{t('importedText')}</p>
    <p class="warn"><TriangleExclamationPoint size={18} />{t('importWarning')}</p>
    <div class="buttons"><button class="plain" onclick={close}>{t('keepCsv')}</button><button class="primary" disabled={busy} onclick={trash}>{t('trashCsv')}</button></div>
  {:else if found}
    <h2 id="import-title">{t('found', { name: found.name })}</h2>
    <ul class="card">
      {#each order.filter((kind) => found?.kinds[kind]) as kind (kind)}<li>{@render icon(kinds[kind].icon)}<span class="grow">{kindText(kind)}</span><b>{found.kinds[kind]}</b></li>{/each}
    </ul>
    {#if found.same}<label class="same"><input type="checkbox" bind:checked={repeated} /><span>{t('importSame', { n: found.same })}<small class="muted">{t('importSameText')}</small></span></label>{/if}
    {#if found.skipped}<p class="small muted">{many(found.skipped, 'skippedOne', 'skippedMany')}</p>{/if}
    <div class="buttons"><button class="plain" onclick={close}>{t('cancel')}</button><button class="primary" disabled={busy || !total} onclick={run}>{t('importAction', { n: total })}</button></div>
  {:else}
    <h2 id="import-title">{t('importTitle')}</h2>
    <p>{t('importText')}</p>
    <p class="warn"><TriangleExclamationPoint size={18} />{t('importWarning')}</p>
    <div class="buttons"><button class="plain" onclick={close}>{t('cancel')}</button><button class="primary wide" disabled={busy} onclick={choose}><FileUp size={16} />{t('chooseCsv')}</button></div>
  {/if}
  {#if error}<p class="wrong small" role="alert">{error}</p>{/if}
</dialog>

<style>
  h2 { overflow-wrap: anywhere; }
  p { margin-top: 10px; }
  .warn { display: flex; gap: 10px; color: var(--strong); }
  .warn :global(svg) { margin-top: 1px; color: var(--accent-ink); }
  ul { margin: 14px 0 0; padding: 4px 14px; list-style: none; }
  li { display: flex; align-items: center; gap: 11px; height: 36px; }
  li :global(svg) { color: var(--muted); }
  li b { color: var(--strong); font-variant-numeric: tabular-nums; }
  .same { display: flex; align-items: flex-start; gap: 12px; margin-top: 14px; cursor: pointer; }
  small { display: block; font-size: 13px; }
</style>
