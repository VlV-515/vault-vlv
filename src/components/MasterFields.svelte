<script lang="ts">
  import { api } from '../lib/api';
  import { errorText, t } from '../lib/i18n.svelte';
  import Password from './Password.svelte';
  import Strength from './Strength.svelte';

  /** A new master password, twice. */
  let { autofocus = true }: { autofocus?: boolean } = $props();
  let password = $state('');
  let again = $state('');
  let wrong = $state({ first: '', second: '' });
  let score = $state(0);

  $effect(() => {
    const now = password;
    if (now) api.strength(now, []).then((found) => { if (now === password) score = found; });
  });
  /** The password, or `null` after saying what is wrong with it. */
  export function check(): string | null {
    wrong = { first: [...password].length < 10 ? errorText('short') : '', second: '' };
    if (!wrong.first && password !== again) wrong.second = t('notSame');
    if (!wrong.first && !wrong.second) return password;
    document.getElementById(wrong.first ? 'master-new' : 'master-again')?.focus();
    return null;
  }
</script>

<div>
  <Password id="master-new" label={t('masterNew')} bind:value={password} {autofocus} fresh error={wrong.first} oninput={() => (wrong.first = '')} />
  <div class="hint">{#if password}<Strength {score} />{:else}<p class="small muted">{t('masterHint')}</p>{/if}</div>
  <Password id="master-again" label={t('masterAgain')} bind:value={again} fresh error={wrong.second} oninput={() => (wrong.second = '')} />
</div>

<style>
  .hint { min-height: 38px; margin-top: 7px; text-align: left; }
</style>
