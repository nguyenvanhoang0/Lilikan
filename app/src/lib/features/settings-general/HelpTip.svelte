<!-- Nút ? cạnh tên thiết lập (A22 `.hq`, `.htip`): giải thích dài hiện khi rê, focus hoặc bấm; Esc đóng. -->
<script lang="ts">
  import { t } from "../../i18n/translate";

  interface Props {
    // Tên thiết lập và lời giải thích, đã qua t().
    subject: string;
    text: string;
  }

  let { subject, text }: Props = $props();

  const id = $props.id();
  let open = $state(false);
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<span
  class="wrap"
  onmouseenter={() => (open = true)}
  onmouseleave={() => (open = false)}
>
  <button
    type="button"
    aria-label={t("settings_general.explain", { name: subject })}
    aria-describedby={open ? id : undefined}
    onfocus={() => (open = true)}
    onblur={() => (open = false)}
    onclick={() => (open = true)}
    onkeydown={(event) => {
      if (event.key !== "Escape" || !open) return;
      event.preventDefault();
      event.stopPropagation();
      open = false;
    }}
  >
    ?
  </button>
  {#if open}
    <span {id} class="tip" role="tooltip">{text}</span>
  {/if}
</span>

<style>
  .wrap {
    position: relative;
    display: inline-flex;
  }

  button {
    inline-size: var(--space-5);
    block-size: var(--space-5);
    padding: 0;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-pill);
    background: var(--color-paper);
    color: var(--color-text-muted);
    font: inherit;
    font-size: var(--font-size-label);
    line-height: 1;
    cursor: pointer;
  }

  button:hover {
    background: var(--color-selected);
    color: var(--color-text);
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .tip {
    position: absolute;
    z-index: 1;
    inset-block-start: calc(var(--space-3) / -2);
    inset-inline-start: calc(100% + var(--space-3) / 2);
    box-sizing: border-box;
    inline-size: calc(var(--space-6) * 9 + var(--space-3));
    padding: var(--space-2) var(--space-3);
    /* Tương phản cao bỏ bóng và nền: viền trong suốt khi đó hiện thành đường bao. */
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-control);
    background: var(--color-toast);
    box-shadow: var(--shadow-overlay);
    color: var(--color-on-toast);
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-regular);
    line-height: var(--line-height-secondary);
  }
</style>
