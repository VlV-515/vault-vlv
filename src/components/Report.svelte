<script lang="ts">
  import { ArrowLeft, ChevronRight, ShieldCheck } from '@lucide/svelte';
  import { api } from '../lib/api';
  import { app } from '../lib/app.svelte';
  import { day, many, t } from '../lib/i18n.svelte';
  import type { Report, Row } from '../lib/types';
  import Badge from './Badge.svelte';

  let report = $state.raw<Report | null>(null);
  $effect(() => {
    // Again after any change of the vault.
    void app.view;
    api.report().then((found) => (report = found), app.fail);
  });
  const good = $derived(report && !report.weak.length && !report.reused.length && !report.old.length);
  const repeated = $derived(report?.reused.reduce((sum, group) => sum + group.length, 0) ?? 0);
</script>

{#snippet group(rows: Row[], when = false)}
  <div class="card">
    {#each rows as row (row.id)}
      <button onclick={() => app.reveal(row.id)}><Badge kind={row.kind} /><span class="grow"><b class="cut">{row.title}</b><small class="cut muted">{when ? day(row.updated) : row.subtitle}</small></span><ChevronRight size={17} /></button>
    {/each}
  </div>
{/snippet}
{#snippet part(title: string, text: string, n: number)}<h2>{title} <span>{n}</span></h2><p class="muted small">{text}</p>{/snippet}

<div class="page">
  <header data-tauri-drag-region><button class="square" aria-label={t('back')} title={t('back')} onclick={() => app.open('items')}><ArrowLeft size={19} /></button><div><h1>{t('report')}</h1><p class="muted">{t('reportText')}</p></div></header>
  {#if report}
    {#if !report.total}<div class="fine card"><ShieldCheck size={30} /><p>{t('reportNone')}</p></div>
    {:else if good}<div class="fine card"><ShieldCheck size={30} /><b>{t('reportGood')}</b><p class="muted">{t('reportGoodText')} {many(report.total, 'checkedOne', 'checkedMany')}</p></div>
    {:else}
      <p>{many(report.total, 'checkedOne', 'checkedMany')}</p>
      {#if report.weak.length}{@render part(t('weak'), t('weakText'), report.weak.length)}{@render group(report.weak)}{/if}
      {#if report.reused.length}
        {@render part(t('reused'), t('reusedText'), repeated)}
        {#each report.reused as rows (rows[0]!.id)}<p class="small same">{t('sameOne', { n: rows.length })}</p>{@render group(rows)}{/each}
      {/if}
      {#if report.old.length}{@render part(t('old'), t('oldText'), report.old.length)}{@render group(report.old)}{/if}
    {/if}
  {/if}
</div>

<style>
  .page { height: 100%; padding: 14px 36px 40px 16px; overflow-y: auto; }
  .page > :global(*) { max-width: 620px; margin-left: 42px; }
  .page > header { margin-left: 0; }
  header { display: flex; gap: 10px; margin-bottom: 14px; }
  h1 { margin: 2px 0 0; font-size: 20px; line-height: 1.3; color: var(--strong); }
  h2 { margin-top: 24px; font-size: 16px; color: var(--strong); }
  h2 span { color: var(--accent-ink); }
  h2 + :global(p) { margin-bottom: 8px; }
  .same { margin-top: 10px; margin-bottom: 6px; }
  .card { overflow: hidden; }
  .card button { display: flex; align-items: center; gap: 12px; width: 100%; height: 56px; padding: 0 14px; border-radius: 0; }
  .card button + button { border-top: 1px solid var(--line); }
  .card button:hover { background: var(--raised); }
  .card button:focus-visible { outline-offset: -2px; }
  b, small { display: block; }
  b { color: var(--strong); font-weight: 600; }
  .fine { display: flex; flex-direction: column; align-items: center; gap: 8px; margin-top: 10px; padding: 36px 24px; text-align: center; }
  .fine > :global(svg) { color: var(--good); }
</style>
