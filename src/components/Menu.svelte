<script lang="ts" module>
  import type { Component } from 'svelte';
  export interface Item {
    label: string;
    icon?: Component<{ size?: number }>;
    checked?: boolean;
    danger?: boolean;
    disabled?: boolean;
    /** Levels to the right, for folders. */
    depth?: number;
    note?: string | number;
    run: () => unknown;
    /** A second button in the same line. */
    extra?: { label: string; icon: Component<{ size?: number }>; run: () => unknown };
  }
  export interface MenuAt { x: number; y: number; items: (Item | 'line')[]; label: string }

  /** Right under a button. */
  export function under(target: EventTarget | null): { x: number; y: number } {
    const { left, bottom } = (target as HTMLElement).getBoundingClientRect();
    return { x: left, y: bottom + 4 };
  }
</script>

<script lang="ts">
  import { Check } from '@lucide/svelte';

  let { menu, onclose }: { menu: MenuAt; onclose: () => void } = $props();
  let dialog: HTMLDialogElement;
  let place = $state({ x: 0, y: 0 });

  $effect(() => {
    dialog.showModal();
    const { width, height } = dialog.getBoundingClientRect();
    place = { x: Math.max(8, Math.min(menu.x, innerWidth - width - 8)), y: Math.max(8, Math.min(menu.y, innerHeight - height - 8)) };
  });

  function run(work: () => unknown) {
    onclose();
    work();
  }
  function onkeydown(event: KeyboardEvent) {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const buttons = [...dialog.querySelectorAll<HTMLElement>('.item:not(:disabled)')];
    const at = buttons.indexOf(document.activeElement as HTMLElement);
    buttons[(at + step + buttons.length) % buttons.length]?.focus();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<dialog
  bind:this={dialog} aria-label={menu.label} style:left="{place.x}px" style:top="{place.y}px"
  oncancel={(event) => { event.preventDefault(); onclose(); }}
  onpointerdown={(event) => event.target === dialog && onclose()}
  oncontextmenu={(event) => event.preventDefault()} {onkeydown}
>
  <div class="items">
    {#each menu.items as item, i (i)}
      {#if item === 'line'}
        <hr />
      {:else}
        <div class="row" style:--depth={item.depth ?? 0}>
          <button class={['item', item.danger && 'bad']} disabled={item.disabled} aria-current={item.checked ? 'true' : undefined} onclick={() => run(item.run)}>
            {#if item.icon}<item.icon size={16} />{/if}
            <span class="grow cut">{item.label}</span>
            {#if item.note !== undefined}<span class="note">{item.note}</span>{/if}
            {#if item.checked}<Check size={15} />{/if}
          </button>
          {#if item.extra}
            <button class="square" aria-label={item.extra.label} title={item.extra.label} onclick={() => item.extra && run(item.extra.run)}><item.extra.icon size={15} /></button>
          {/if}
        </div>
      {/if}
    {/each}
  </div>
</dialog>

<style>
  dialog { position: fixed; margin: 0; padding: 0; min-width: 210px; max-width: 320px; max-height: calc(100vh - 16px); overflow-y: auto; background: var(--panel); color: var(--ink); border: 1px solid var(--line); border-radius: 12px; box-shadow: 0 14px 40px #00000060; outline: none; }
  dialog::backdrop { background: transparent; }
  .items { padding: 5px; }
  .row { display: flex; align-items: center; padding-left: calc(var(--depth) * 16px); }
  .item { display: flex; align-items: center; gap: 10px; flex: 1; height: 34px; padding: 0 10px; }
  .item:hover:not(:disabled), .item:focus-visible { background: var(--raised); color: var(--strong); }
  .item:focus-visible { outline-offset: -2px; }
  .item[aria-current] { color: var(--strong); font-weight: 600; }
  .item[aria-current] :global(svg) { color: var(--accent-ink); }
  .bad { color: var(--danger); }
  .bad:hover:not(:disabled), .bad:focus-visible { color: var(--danger); }
  .note { color: var(--muted); font-size: 12px; font-weight: 400; font-variant-numeric: tabular-nums; }
  hr { height: 1px; margin: 5px 10px; border: 0; background: var(--line); }
</style>
