<script lang="ts">
  import { app } from '../lib/app.svelte';
  import { t } from '../lib/i18n.svelte';

  let { id, name: old, then }: { id: string | null; name: string; then?: (id: string) => unknown } = $props();
  let dialog: HTMLDialogElement;
  // svelte-ignore state_referenced_locally
  let name = $state(old);
  let error = $state('');
  $effect(() => dialog.showModal());

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    const next = then;
    const result = await app.saveFolder(id, name);
    if ('error' in result) return void (error = result.error);
    app.dialog = null;
    next?.(result.id);
  }
</script>

<dialog class="box" bind:this={dialog} aria-labelledby="folder-title" oncancel={(event) => { event.preventDefault(); app.dialog = null; }}>
  <form onsubmit={submit}>
    <h2 id="folder-title">{t(id ? 'editFolder' : 'newFolder')}</h2>
    <label for="folder-name">{t('name')}</label>
    <!-- svelte-ignore a11y_autofocus -->
    <input id="folder-name" class="field" maxlength="80" autocomplete="off" autofocus bind:value={name} aria-invalid={!!error} aria-describedby="folder-error" oninput={() => (error = '')} />
    {#if error}<p id="folder-error" class="small wrong" role="alert">{error}</p>{/if}
    <div class="buttons">
      <button type="button" class="plain" onclick={() => (app.dialog = null)}>{t('cancel')}</button>
      <button class="primary" disabled={!name.trim()}>{t('save')}</button>
    </div>
  </form>
</dialog>

<style>
  label { display: block; margin: 16px 0 6px; font-weight: 600; }
  p { margin-top: 6px; }
</style>
