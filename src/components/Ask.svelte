<script lang="ts">
  import { app, type Question } from '../lib/app.svelte';
  import { t } from '../lib/i18n.svelte';

  let { question }: { question: Question } = $props();
  let dialog: HTMLDialogElement;
  $effect(() => dialog.showModal());
  const close = () => (app.dialog = question.back ?? null);
  function accept() {
    // Closing takes the question away.
    const { run } = question;
    close();
    run();
  }
</script>

<dialog class="box" bind:this={dialog} aria-labelledby="ask-title" oncancel={(event) => { event.preventDefault(); close(); }}>
  <h2 id="ask-title">{question.title}</h2>
  <p>{question.text}</p>
  <div class="buttons">
    <!-- svelte-ignore a11y_autofocus -->
    <button class="plain" autofocus onclick={close}>{t('cancel')}</button>
    <button class={question.calm ? 'primary' : 'danger'} onclick={accept}>{question.action}</button>
  </div>
</dialog>

<style>
  h2 { overflow-wrap: anywhere; }
  p { margin-top: 8px; }
</style>
