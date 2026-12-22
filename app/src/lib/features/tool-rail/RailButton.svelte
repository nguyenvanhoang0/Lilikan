<!-- Nút trên ray công cụ (phiếu P-B64, A0 `.rb`): biểu tượng trên nhãn ngắn; tên đọc và chú giải là tên đủ. -->
<script lang="ts">
  import type { HTMLButtonAttributes } from "svelte/elements";
  import ToolIcon from "./ToolIcon.svelte";

  interface Props extends HTMLButtonAttributes {
    label: string;
    shortLabel: string;
    iconPath?: string;
    element?: HTMLButtonElement;
  }

  let {
    label,
    shortLabel,
    iconPath,
    element = $bindable(),
    ...rest
  }: Props = $props();
</script>

<button
  {...rest}
  bind:this={element}
  type="button"
  aria-label={label}
  title={label}
>
  <ToolIcon path={iconPath} />
  <span>{shortLabel}</span>
</button>

<style>
  button {
    display: flex;
    flex: none;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: calc(var(--space-1) / 2);
    box-sizing: border-box;
    /* A0: nút 52 × 50 px trong ray 64 px. */
    inline-size: calc(var(--space-7) + var(--space-1));
    min-block-size: calc(var(--space-7) + var(--space-1) / 2);
    padding: var(--space-1) 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-muted);
    font-family: var(--font-ui);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    text-align: center;
    cursor: pointer;
  }

  span {
    max-inline-size: 100%;
    overflow-wrap: anywhere;
  }

  button:hover {
    background: var(--color-selected);
  }

  button[aria-pressed="true"] {
    background: var(--color-accent);
    color: var(--color-on-accent);
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(var(--focus-ring-width) / 2);
  }

  /* Tương phản cao bỏ màu nền tự đặt: giữ dấu hiệu bảng đang mở. */
  @media (forced-colors: active) {
    button[aria-pressed="true"] {
      outline: var(--focus-ring-width) solid Highlight;
    }
  }
</style>
