<script lang="ts">
  let {
    text,
    range,
  }: { text: string; range: readonly [number, number] | null } = $props();

  const valid = $derived(
    range && range[0] >= 0 && range[0] < range[1] && range[1] <= text.length,
  );
</script>

{#if range && valid}{text.slice(0, range[0])}<mark>
    {text.slice(range[0], range[1])}
  </mark>{text.slice(range[1])}{:else}{text}{/if}

<style>
  mark {
    color: var(--color-text);
    background: var(--search-highlight, var(--color-selected));
    border-radius: var(--space-1);
    text-decoration: underline;
    text-decoration-color: var(--color-warm);
  }
</style>
