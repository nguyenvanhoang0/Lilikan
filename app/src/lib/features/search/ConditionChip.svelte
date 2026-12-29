<script lang="ts">
  import { t } from "../../i18n/translate";
  import Picker from "../../ui/overlay/Picker.svelte";
  import type { ChoiceOption } from "../../ui/overlay/choice";

  interface Props {
    label: string;
    options: readonly ChoiceOption[];
    value: string[];
    filterable?: boolean;
    editing: boolean;
    onopen: (open: boolean) => void;
    onchange: (next: string[]) => void;
    onremove: () => void;
  }

  let {
    label,
    options,
    value,
    filterable = false,
    editing,
    onopen,
    onchange,
    onremove,
  }: Props = $props();
</script>

<div class="chip">
  <Picker
    {label}
    unit={label}
    groups={[{ title: label, options }]}
    {value}
    {onchange}
    bind:open={() => editing, onopen}
    multiple
    compact
    searchable={filterable}
    allLabel={t("search.filters.all")}
    selectedStyle="mark"
  />
  <button
    type="button"
    aria-label={t("search.filters.remove", { label })}
    onclick={onremove}
  >
    ✕
  </button>
</div>

<style>
  .chip {
    display: inline-flex;
    min-inline-size: 0;
    max-inline-size: 100%;
    border: var(--border-width) solid var(--color-accent);
    border-radius: var(--radius-pill);
    background: var(--color-selected);
  }
  button {
    flex: none;
    min-block-size: calc(var(--control-height) - var(--border-width) * 2);
    padding-inline: var(--space-2);
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--color-text-muted);
    font: inherit;
    cursor: pointer;
  }
  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }
</style>
