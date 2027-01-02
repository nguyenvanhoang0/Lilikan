<script lang="ts">
  interface Card {
    id: string;
    title: string;
    description: string;
  }

  interface Props {
    label: string;
    cards: readonly Card[];
    value: string;
  }

  let { label, cards, value = $bindable() }: Props = $props();
  const group = $props.id();
</script>

<div class="cards" role="radiogroup" aria-label={label}>
  {#each cards as card (card.id)}
    <label class="card" class:selected={value === card.id}>
      <input type="radio" name={group} value={card.id} bind:group={value} />
      <span aria-hidden="true" class="mark"></span>
      <span>
        <strong>{card.title}</strong><small>{card.description}</small>
      </span>
    </label>
  {/each}
</div>

<style>
  .cards {
    display: grid;
    gap: var(--space-2);
  }

  .card {
    display: flex;
    align-items: flex-start;
    position: relative;
    gap: calc(var(--space-2) + var(--space-1) / 2);
    padding: calc(var(--space-2) + var(--space-1) / 2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    cursor: pointer;
  }

  .card:hover:not(:has(:disabled)) {
    background: var(--color-selected);
  }

  .card:focus-within {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .selected {
    border-color: var(--color-accent);
    background: var(--color-selected);
  }

  input {
    position: absolute;
    inline-size: var(--border-width);
    block-size: var(--border-width);
    opacity: 0;
  }

  .mark {
    box-sizing: border-box;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    flex: none;
    margin-block-start: calc(var(--space-1) / 2);
    border: var(--selected-ring-width) solid var(--color-control-line);
    border-radius: var(--radius-pill);
  }

  .selected .mark {
    border: calc(var(--space-1) + var(--border-width)) solid var(--color-accent);
  }

  small {
    display: block;
    color: var(--color-text-muted);
  }
</style>
