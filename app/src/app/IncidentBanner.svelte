<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "../lib/i18n/translate";
  import Button from "../lib/ui/basic/Button.svelte";
  import {
    markIncidentShown,
    openIncidentLogs,
    type IncidentNotice,
  } from "../lib/workspace/incident";

  interface Props {
    kind: IncidentNotice;
    resumedWriting?: boolean;
    onacknowledge: () => void;
  }

  let { kind, resumedWriting = false, onacknowledge }: Props = $props();
  const prefix = $derived(
    kind === "reloaded" ? "incident.reloaded" : "incident.forced_close",
  );
  onMount(() => markIncidentShown(kind));
</script>

<div class="incident-banner" class:warning={kind === "forced_close"}>
  <span class="symbol" aria-hidden="true">i</span>
  <p role="status">
    <strong>{t(`${prefix}.title`)}</strong>
    {t(`${prefix}.body`)}
    {#if kind === "reloaded" && resumedWriting}
      {t("incident.reloaded.resume")}
    {/if}
  </p>
  <div class="actions">
    <Button
      variant="primary"
      label={t("incident.banner.acknowledge")}
      onclick={onacknowledge}
    />
    {#if kind === "reloaded"}
      <button type="button" class="details" onclick={openIncidentLogs}>
        {t("incident.banner.details")}
      </button>
    {/if}
  </div>
</div>

<style>
  .incident-banner {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: var(--space-3);
    min-inline-size: 0;
    box-sizing: border-box;
    margin-block-end: var(--space-2);
    padding: var(--space-3) var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
    color: var(--color-text);
    font: var(--font-size-body) / var(--line-height-body) var(--font-ui);
  }

  .warning {
    border-color: color-mix(in srgb, var(--color-warm) 30%, transparent);
    background: color-mix(in srgb, var(--color-warm) 10%, var(--color-paper));
  }

  p {
    flex: 1 1 45ch;
    margin: 0;
  }

  .symbol {
    flex: none;
    display: grid;
    place-items: center;
    inline-size: var(--line-height-body);
    aspect-ratio: 1;
    border-radius: var(--radius-pill);
    background: var(--color-selected);
    color: var(--color-accent);
    font: italic var(--font-weight-strong) var(--font-size-label)
      var(--font-footer);
  }

  .warning .symbol {
    background: var(--color-warm);
    color: var(--color-on-accent);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .details {
    padding-inline: var(--space-4);
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-control);
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  .details:hover {
    border-color: var(--color-line);
  }

  .details:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }
</style>
