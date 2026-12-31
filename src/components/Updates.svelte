<script lang="ts">
  import { version } from '../../package.json';
  import { api } from '../lib/api';
  import { app } from '../lib/app.svelte';
  import { errorText, t } from '../lib/i18n.svelte';
  import Option from './Option.svelte';
  import Switch from './Switch.svelte';

  const update = $derived(app.update);
  const going = $derived(['checking', 'downloading', 'installing', 'installed'].includes(update.phase));
  /** The notes are Markdown, and are shown as plain text. */
  const notes = $derived(update.notes.replace(/^#+ /gm, '').replaceAll('**', ''));
  const status = $derived(update.phase === 'downloading' ? t('updateDownloading', { percent: update.percent }) : going && update.phase !== 'checking' ? t('updateInstalling') : t('updateRestart'));
</script>

<Option title={t('autoUpdate')} text={t('autoUpdateText')}><Switch label={t('autoUpdate')} on={app.settings.auto_update} onchange={(auto_update) => app.set({ auto_update })} /></Option>
<Option title="{t('version')} {version}" text={update.phase === 'latest' ? t('updateNone') : ''}>
  <button class="plain" disabled={going || update.phase === 'ready'} onclick={() => api.checkUpdate()}>{t(update.phase === 'checking' ? 'updateChecking' : 'updateCheck')}</button>
</Option>
{#if update.error}<p class="wrong small" role="alert">{errorText(update.error.code)}</p>{/if}
{#if update.version}
  <section>
    <h3>{t('updateTitle', { version: update.version })}</h3>
    {#if notes}<div class="notes">{notes}</div>{/if}
    <div class="row">
      <div class="grow small muted">{status}{#if update.phase === 'downloading'}<progress max="100" value={update.percent} aria-label={status}></progress>{/if}</div>
      <button class="primary" disabled={going} onclick={() => api.installUpdate()}>{t('updateNow')}</button>
    </div>
  </section>
{/if}

<style>
  .wrong { color: var(--danger); }
  section { margin-top: 8px; padding: 14px; border: 1px solid var(--line); border-radius: 12px; }
  h3 { margin: 0; font-size: 15px; color: var(--strong); }
  .notes { max-height: 130px; margin-top: 8px; overflow-y: auto; white-space: pre-wrap; overflow-wrap: anywhere; -webkit-user-select: text; user-select: text; }
  .row { display: flex; align-items: center; gap: 16px; margin-top: 12px; }
  progress { display: block; width: 100%; accent-color: var(--accent); }
</style>
