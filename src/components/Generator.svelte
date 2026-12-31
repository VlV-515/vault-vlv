<script lang="ts" module>
  import type { Recipe } from '../lib/types';
  /** The last choices stay while the app is open. */
  const letters = $state({ kind: 'letters' as const, length: 20, upper: true, digits: true, signs: true, clear: false });
  const words = $state({ kind: 'words' as const, count: 5, spanish: false, separator: '-', capitals: true, digit: true });
  const chosen = $state<{ kind: Recipe['kind'] | null }>({ kind: null });
</script>

<script lang="ts">
  import { ArrowLeft, Copy, RefreshCw } from '@lucide/svelte';
  import { untrack } from 'svelte';
  import { api } from '../lib/api';
  import { app } from '../lib/app.svelte';
  import { language, strengthText, t } from '../lib/i18n.svelte';
  import type { Made } from '../lib/types';
  import Option from './Option.svelte';
  import Segmented from './Segmented.svelte';
  import Strength from './Strength.svelte';
  import Switch from './Switch.svelte';

  /** With `onuse`, it goes inside the editor. */
  let { onuse }: { onuse?: (value: string) => void } = $props();
  if (chosen.kind === null) [chosen.kind, words.spanish] = ['letters', language.current === 'es'];

  let made = $state.raw<Made>({ value: '', bits: 0 });
  const recipe = $derived<Recipe>(chosen.kind === 'words' ? { ...words } : { ...letters });
  const score = $derived(made.bits >= 75 ? 4 : made.bits >= 55 ? 3 : made.bits >= 36 ? 2 : 1);
  const make = async () => { const next = await app.run(() => api.generate(recipe)); if (next) made = next; };
  $effect(() => {
    void recipe;
    untrack(make);
  });
  const separators = ['-', '.', '_', ' '] as const;
</script>

<div class={{ page: !onuse }}>
  {#if !onuse}
    <header data-tauri-drag-region><button class="square" aria-label={t('back')} title={t('back')} onclick={() => app.open('items')}><ArrowLeft size={19} /></button><div><h1>{t('generator')}</h1><p class="muted">{t('generatorText')}</p></div></header>
  {/if}
  <div class={['result', !onuse && 'card']}>
    <output class="mono grow can-select" aria-label={t('made')}>{made.value}</output>
    <button type="button" class="square" aria-label={t('another')} title={t('another')} onclick={make}><RefreshCw size={17} /></button>
    {#if !onuse}<button type="button" class="square" aria-label={t('copy')} title={t('copy')} onclick={() => app.copyText(made.value)}><Copy size={17} /></button>{/if}
  </div>
  <div class="score"><Strength {score} bits={t('bits', { strength: strengthText(score), n: made.bits })} />{#if onuse}<button type="button" class="primary" onclick={() => onuse(made.value)}>{t('use')}</button>{/if}</div>

  <Segmented label={t('fieldKind')} value={chosen.kind ?? 'letters'} options={[{ value: 'letters', label: t('letters') }, { value: 'words', label: t('words') }]} onchange={(kind) => (chosen.kind = kind)} />
  <div class="options">
    {#if chosen.kind === 'words'}
      <Option title="{t('count')}: {words.count}" id="count"><input id="count" type="range" min="3" max="10" bind:value={words.count} /></Option>
      <Option title={t('wordLanguage')}><Segmented label={t('wordLanguage')} value={words.spanish ? 'es' : 'en'} options={[{ value: 'en', label: 'English' }, { value: 'es', label: 'Español' }]} onchange={(code) => (words.spanish = code === 'es')} /></Option>
      <Option title={t('separator')} id="separator"><select id="separator" class="field" bind:value={words.separator}>{#each separators as one (one)}<option value={one}>{t(`separator.${one}`)}</option>{/each}</select></Option>
      <Option title={t('capitals')}><Switch label={t('capitals')} on={words.capitals} onchange={(on) => (words.capitals = on)} /></Option>
      <Option title={t('digit')}><Switch label={t('digit')} on={words.digit} onchange={(on) => (words.digit = on)} /></Option>
    {:else}
      <Option title="{t('length')}: {letters.length}" id="length"><input id="length" type="range" min="8" max="64" bind:value={letters.length} /></Option>
      <Option title={t('upper')}><Switch label={t('upper')} on={letters.upper} onchange={(on) => (letters.upper = on)} /></Option>
      <Option title={t('digits')}><Switch label={t('digits')} on={letters.digits} onchange={(on) => (letters.digits = on)} /></Option>
      <Option title={t('signs')}><Switch label={t('signs')} on={letters.signs} onchange={(on) => (letters.signs = on)} /></Option>
      <Option title={t('clearLetters')} text={t('clearLettersText')}><Switch label={t('clearLetters')} on={letters.clear} onchange={(on) => (letters.clear = on)} /></Option>
    {/if}
  </div>
</div>

<style>
  .page { height: 100%; padding: 14px 36px 40px 16px; overflow-y: auto; }
  .page > :global(*) { max-width: 620px; margin-left: 42px; }
  .page > header { margin-left: 0; }
  header { display: flex; gap: 10px; margin-bottom: 20px; }
  h1 { margin: 2px 0 0; font-size: 20px; line-height: 1.3; color: var(--strong); }
  .result { display: flex; align-items: center; gap: 2px; min-height: 48px; }
  .result.card { min-height: 76px; padding: 14px 12px 14px 18px; }
  output { color: var(--strong); font-size: 16px; line-height: 1.5; overflow-wrap: anywhere; -webkit-user-select: text; user-select: text; }
  .card output { font-size: 19px; }
  .score { display: flex; align-items: center; justify-content: space-between; min-height: 36px; margin-top: 8px; margin-bottom: 12px; }
  .page :global(.group), div > :global(.group) { width: fit-content; }
  .options { margin-top: 6px; }
  input[type='range'] { width: 230px; max-width: 50%; accent-color: var(--accent); cursor: pointer; }
</style>
