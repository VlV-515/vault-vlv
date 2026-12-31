<script lang="ts">
  let { of }: { of: 'en' | 'es' } = $props();
</script>

<svg width="26" height="18" viewBox="0 0 26 18" aria-hidden="true">
  <rect width="26" height="18" rx="3" fill="#ffffff" />
  {#if of === 'en'}
    <path d="M0 1.400h26M0 4.200h26M0 7h26M0 9.800h26M0 12.600h26M0 15.400h26" stroke="#b22234" stroke-width="1.400" />
    <rect width="11.500" height="9" fill="#3c3b6e" />
    <path d="M2 2.500h.1M5.500 2.500h.1M9 2.500h.1M3.700 4.500h.1M7.200 4.500h.1M2 6.500h.1M5.500 6.500h.1M9 6.500h.1" stroke="#ffffff" stroke-width="1.200" stroke-linecap="round" />
  {:else}
    <path d="M3 0h5.700v18H3a3 3 0 0 1-3-3V3a3 3 0 0 1 3-3z" fill="#006847" />
    <path d="M17.300 0H23a3 3 0 0 1 3 3v12a3 3 0 0 1-3 3h-5.700z" fill="#ce1126" />
    <circle cx="13" cy="9" r="2.200" fill="#8a5a2b" />
  {/if}
</svg>

<style>
  svg { flex: none; border-radius: 3px; }
</style>
