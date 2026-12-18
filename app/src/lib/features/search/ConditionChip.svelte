<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { foldVi } from "../../text/fold-vi";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import Floating from "../../ui/overlay/Floating.svelte";
  import type { ChoiceOption } from "../../ui/overlay/choice";

  interface Props {
    label: string;
    options: readonly ChoiceOption[];
    value: readonly string[];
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
  const panelId = $props.id();
  let trigger = $state<HTMLButtonElement>();
  let panel = $state<HTMLDivElement>();
  let query = $state("");
  const visible = $derived(
    options.filter((option) =>
      foldVi(option.label).includes(foldVi(query.trim())),
    ),
  );
  const labels = $derived(
    options
      .filter((option) => value.includes(option.value))
      .map((option) => option.label)
      .join(", "),
  );

  $effect(() => {
    if (!editing) {
      query = "";
      return;
    }
    void tick().then(() => panel?.querySelector("input")?.focus());
  });

  function close() {
    onopen(false);
    trigger?.focus();
  }
</script>

<span class="chip">
  <button
    type="button"
    bind:this={trigger}
    aria-haspopup="dialog"
    aria-expanded={editing}
    aria-controls={editing ? panelId : undefined}
    onclick={() => onopen(!editing)}
  >
    <strong>{label}</strong><span>{labels || t("search.filters.any")}</span>
  </button>
  <button
    type="button"
    class="remove"
    aria-label={t("search.filters.remove", { label })}
    onclick={onremove}
  >
    ✕
  </button>
</span>
<Floating
  open={editing}
  anchor={trigger}
  returnFocus={trigger}
  onDismiss={() => onopen(false)}
  trackSize
  role="dialog"
  aria-label={label}
  id={panelId}
  onkeydown={(event: KeyboardEvent) => {
    if (event.key === "Escape" && !event.isComposing) {
      event.stopPropagation();
      close();
    }
  }}
>
  <div class="options" bind:this={panel}>
    {#if filterable}
      <input
        class="filter"
        type="search"
        bind:value={query}
        placeholder={t("search.filters.filter")}
        aria-label={t("search.filters.filter")}
      />
    {/if}
    {#each visible as option (option.value)}
      <Checkbox
        label={option.label}
        checked={value.includes(option.value)}
        onchange={(checked) =>
          onchange(
            checked
              ? [...value, option.value]
              : value.filter((item) => item !== option.value),
          )}
      />
    {:else}
      <span>{t("search.filters.no_options")}</span>
    {/each}
  </div>
</Floating>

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
    display: flex;
    align-items: center;
    gap: var(--space-1);
    min-inline-size: 0;
    min-block-size: calc(var(--control-height) - var(--border-width) * 2);
    padding-inline: var(--space-2);
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--color-text);
    font: inherit;
    cursor: pointer;
  }
  button span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .remove {
    flex: none;
    color: var(--color-text-muted);
  }
  .options {
    display: grid;
    min-inline-size: min(calc(var(--space-8) * 3), 65vw);
    padding: var(--space-2);
    gap: var(--space-1);
  }
  .filter {
    box-sizing: border-box;
    inline-size: 100%;
    min-block-size: var(--control-height);
    padding-inline: var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
  }
</style>
