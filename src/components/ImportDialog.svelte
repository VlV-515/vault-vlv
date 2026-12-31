<script lang="ts">
  import { FileUp, TriangleExclamationPoint } from '@lucide/svelte';
  import { api, asError } from '../lib/api';
  import { app } from '../lib/app.svelte';
  import { errorText, kindText, many, t } from '../lib/i18n.svelte';
  import { fieldLabel, kinds, order } from '../lib/kinds';
  import type { Csv, Repeat, Repeats } from '../lib/types';
  import Badge from './Badge.svelte';

  let dialog: HTMLDialogElement;
  let found = $state.raw<Csv | null>(null);
  /** For each group, the one that stays, or `null` for all. */
  let choices = $state<(number | null)[]>([]);
  let count = $state<number | null>(null);
  let error = $state('');
  let busy = $state(false);
  $effect(() => dialog.showModal());
  const came = (one: Repeat) => one.line !== null;
  const staying = ({ ones }: Repeats, choice: number | null) => ones.filter((one, at) => came(one) && (choice === null || choice === at)).length;
  // `copies` also counts the ones that are not shown.
  const total = $derived(found ? found.total - found.groups.reduce((sum, group, at) => sum + group.copies - staying(group, choices[at] ?? null), 0) : 0);
  const left = $derived(found ? found.groups.reduce((sum, group, at) => sum + (group.why === 'same' || choices[at] === null ? 0 : group.ones.length - 1), 0) : 0);
  const about = (one: Repeat) => [t(`one.${one.row.kind}`), came(one) ? t('inFile', { n: one.line! }) : t('inVault'), one.folder].filter(Boolean).join(' · ');
  const has = (one: Repeat) => t('itHas', { list: [...one.has.map(fieldLabel), ...(one.notes ? [t('notes')] : [])].join(', ') });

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
  const choose = () => attempt(async () => {
    found = (await api.chooseCsv()) ?? found;
    choices = found?.groups.map((group) => group.best) ?? [];
  });
  const run = () => attempt(async () => { count = await api.importCsv($state.snapshot(choices)); await app.reload(); });
  const trash = () => attempt(async () => { await api.trashCsv(); app.dialog = null; app.say(t('trashed')); });
  function close() {
    api.forgetCsv();
    app.dialog = null;
  }
</script>

{#snippet icon(Icon: (typeof kinds)[keyof typeof kinds]['icon'])}<Icon size={17} />{/snippet}

<dialog class={['box', { large: !!found?.groups.length && count === null }]} bind:this={dialog} aria-labelledby="import-title" oncancel={(event) => { event.preventDefault(); close(); }}>
  {#if count !== null}
    <h2 id="import-title">{many(count, 'importedTitle', 'importedTitleMany')}</h2>
    <p>{t('importedText')}</p>
    {#if left}<p>{many(left, 'leftOne', 'leftMany')}</p>{/if}
    <p class="warn"><TriangleExclamationPoint size={18} />{t('importWarning')}</p>
    <div class="buttons"><button class="plain" onclick={close}>{t('keepCsv')}</button><button class="primary" disabled={busy} onclick={trash}>{t('trashCsv')}</button></div>
  {:else if found}
    <h2 id="import-title">{t('found', { name: found.name })}</h2>
    <ul>
      {#each order.filter((kind) => found?.kinds[kind]) as kind (kind)}<li>{@render icon(kinds[kind].icon)}<span>{kindText(kind)}</span><b>{found.kinds[kind]}</b></li>{/each}
    </ul>
    {#if found.groups.length}
      <h3>{t('repeatedTitle', { n: found.groups.length })}</h3>
      <p class="small muted">{t('repeatedText')}</p>
      <div class="groups">
        {#each found.groups as group, at (at)}
          <fieldset class="card" aria-label="{group.ones[0]?.row.title}: {t(`why.${group.why}`)}">
            <p class="why small muted" aria-hidden="true">{t(`why.${group.why}`)}</p>
            {#each group.ones as one, place (place)}
              <label>
                <input type="radio" name="repeated-{at}" value={place} bind:group={choices[at]} />
                <Badge kind={one.row.kind} />
                <span class="grow">
                  <span class="name"><b class="cut">{one.row.title}</b>{#if group.best === place}<span class="best">{t('bestOne')}</span>{/if}</span>
                  <small>{about(one)}</small>
                  <small class="muted">{has(one)}</small>
                </span>
              </label>
            {/each}
            <label class="all"><input type="radio" name="repeated-{at}" value={null} bind:group={choices[at]} />{t('keepAll')}</label>
          </fieldset>
        {/each}
      </div>
    {/if}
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
  dialog.large { width: 580px; }
  dialog.large[open] { display: flex; flex-direction: column; overflow: hidden; }
  dialog.large > :global(*) { flex: none; }
  ul { display: flex; flex-wrap: wrap; gap: 6px 18px; margin: 12px 0 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 7px; }
  li :global(svg) { color: var(--muted); }
  li b { color: var(--strong); font-variant-numeric: tabular-nums; }
  h3 { margin-top: 16px; font-size: 15px; color: var(--strong); }
  h3 + p { margin-top: 2px; }
  dialog.large > .groups { flex: 0 1 auto; min-height: 120px; }
  .groups { display: flex; flex-direction: column; gap: 10px; margin-top: 10px; overflow-y: auto; }
  fieldset { flex: none; min-width: 0; margin: 0; padding: 0; overflow: hidden; }
  .why { margin: 0; padding: 9px 14px 5px; }
  label { display: flex; align-items: center; gap: 12px; min-height: 40px; padding: 8px 14px; border-top: 1px solid var(--line); cursor: pointer; }
  label:hover, label:has(input:checked) { background: var(--raised); }
  label > .grow { min-width: 0; }
  input { flex: none; width: 16px; height: 16px; margin: 0; accent-color: var(--accent-ink); }
  .name { display: flex; align-items: center; gap: 8px; min-width: 0; color: var(--strong); }
  .best { flex: none; padding: 1px 7px; border: 1px solid var(--accent-ink); border-radius: 7px; color: var(--accent-ink); font-size: 12px; font-weight: 600; }
  small { display: block; font-size: 13px; overflow-wrap: anywhere; }
</style>
