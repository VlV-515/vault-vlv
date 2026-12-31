<script lang="ts">
  import { FolderInput, ListChecks, RotateCcw, ShieldX, Star, Trash } from '@lucide/svelte';
  import { app } from '../lib/app.svelte';
  import { many, t } from '../lib/i18n.svelte';
  import { moveMenu } from '../lib/menus';

  const rows = $derived((app.view?.rows ?? []).filter((row) => app.chosen.includes(row.id)));
  const ids = $derived(rows.map((row) => row.id));
  const favorites = $derived(rows.length > 0 && rows.every((row) => row.favorite));
</script>

<div class="chosen" data-tauri-drag-region>
  <ListChecks size={34} />
  <h2>{rows.length ? many(rows.length, 'chosenOne', 'chosenMany') : t('choose')}</h2>
  {#if rows.length}
    <div class="actions card">
      {#if app.place.kind === 'deleted'}
        <button onclick={() => app.restore(ids)}><RotateCcw size={17} />{t('restore')}</button>
        <button class="wrong" onclick={() => app.erase(rows)}><ShieldX size={17} />{t('erase')}</button>
      {:else}
        <button onclick={() => app.favorite(ids, !favorites)}><Star size={17} />{t(favorites ? 'unfavorite' : 'favorite')}</button>
        <button onclick={(event) => moveMenu(event.currentTarget, ids)}><FolderInput size={17} />{t('move')}</button>
        <button class="wrong" onclick={() => app.remove(ids)}><Trash size={17} />{t('delete')}</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .chosen { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 12px; height: 100%; padding: 24px; text-align: center; }
  .chosen > :global(svg) { color: var(--accent-ink); }
  h2 { font-size: 18px; color: var(--strong); }
  .actions { width: 300px; max-width: 100%; margin-top: 6px; overflow: hidden; }
  .actions button { display: flex; align-items: center; gap: 12px; width: 100%; height: 44px; padding: 0 16px; border-radius: 0; }
  .actions button + button { border-top: 1px solid var(--line); }
  .actions button:hover { background: var(--raised); }
  .actions button:focus-visible { outline-offset: -2px; }
</style>
