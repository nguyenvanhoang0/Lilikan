<!-- Hai dòng của Hành trình viết ngay dưới dòng chỗ viết tiếp (phiếu P-F49, ca 9 và 10). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { ResumeJourney } from "./resume-head";

  let { note, pin }: ResumeJourney = $props();
</script>

{#snippet text(label: string, open: (() => void) | null)}
  {#if open}
    <button type="button" class="text" title={label} onclick={open}>
      {label}
    </button>
  {:else}
    <span class="text" title={label}>{label}</span>
  {/if}
{/snippet}

{#if note}
  <p data-resume-note>
    {@render text(note.text, note.open)}
    <button
      type="button"
      class="hide"
      aria-label={t("resume.journey.hide_note")}
      title={t("resume.journey.hide_note")}
      onclick={note.hide}
    >
      <span aria-hidden="true">×</span>
    </button>
  </p>
{/if}
{#if pin}
  <p data-resume-pin>{@render text(pin.text, pin.open)}</p>
{/if}

<style>
  p {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    color: var(--color-text-muted);
  }

  button {
    min-block-size: var(--space-5);
    min-inline-size: var(--space-5);
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  /* Ghi chú dài vẫn ở một dòng, đủ chữ ở chú giải. */
  .text {
    min-inline-size: 0;
    overflow: hidden;
    text-align: start;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  button.text {
    color: var(--color-accent);
    text-decoration: underline;
    text-underline-offset: 2px;
  }

  .hide {
    flex: none;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(var(--focus-ring-width) * -1);
  }
</style>
