<!-- Công tắc bật/tắt có hiệu lực ngay (phiếu P-B06). Nút `role="switch"`: Space và Enter
     đều kích hoạt như mọi nút. -->
<script lang="ts">
  import { t } from "../../i18n/translate";

  interface Props {
    // Nhãn đã dịch bởi nơi gọi qua t().
    label: string;
    checked?: boolean;
    hideLabel?: boolean;
    disabled?: boolean;
    // Đang ghi lựa chọn vừa bấm: bỏ qua lần bấm nhưng giữ focus.
    busy?: boolean;
    onchange?: (checked: boolean) => void;
  }

  let {
    label,
    checked = $bindable(false),
    hideLabel = false,
    disabled = false,
    busy = false,
    onchange,
  }: Props = $props();

  function toggle() {
    if (busy) return;
    checked = !checked;
    onchange?.(checked);
  }
</script>

<button
  type="button"
  class="switch"
  role="switch"
  aria-checked={checked}
  aria-label={hideLabel ? label : undefined}
  aria-disabled={busy || undefined}
  {disabled}
  onclick={toggle}
>
  <span class="track" aria-hidden="true"><span class="thumb"></span></span>
  {#if hideLabel}
    <!-- Trạng thái đã đọc qua `aria-checked`; chữ này cho người nhìn. -->
    <span class="label" aria-hidden="true">
      {t(checked ? "ui.switch.on" : "ui.switch.off")}
    </span>
  {:else}
    <span class="label">{label}</span>
  {/if}
</button>

<style>
  .switch {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--control-height);
    max-inline-size: 100%;
    padding: 0;
    border: 0;
    background: none;
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
    cursor: pointer;
  }

  .track {
    display: inline-flex;
    flex: none;
    align-items: center;
    box-sizing: border-box;
    inline-size: var(--space-7);
    block-size: var(--space-5);
    padding: var(--space-1);
    border: var(--border-width) solid var(--color-text-muted);
    border-radius: var(--radius-pill);
    background: var(--color-paper);
  }

  .thumb {
    block-size: var(--space-4);
    inline-size: var(--space-4);
    border-radius: var(--radius-pill);
    background: var(--color-text-muted);
    transition: transform 0.15s ease;
  }

  [aria-checked="true"] .track {
    border-color: var(--color-accent);
    background: var(--color-accent);
  }

  [aria-checked="true"] .thumb {
    background: var(--color-on-accent);
    transform: translateX(
      calc(
        var(--space-7) - var(--space-4) - var(--space-2) - var(--border-width) *
          2
      )
    );
  }

  .switch:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .switch:disabled {
    color: var(--color-text-muted);
    cursor: default;
  }

  .switch:disabled .track {
    opacity: 0.5;
  }

  @media (prefers-reduced-motion: reduce) {
    .thumb {
      transition: none;
    }
  }

  @media (forced-colors: active) {
    .track,
    .thumb {
      forced-color-adjust: none;
    }

    .track {
      border-color: ButtonText;
      background: ButtonFace;
    }

    .thumb {
      background: ButtonText;
    }

    [aria-checked="true"] .track {
      border-color: Highlight;
      background: Highlight;
    }

    [aria-checked="true"] .thumb {
      background: HighlightText;
    }

    .switch:disabled .track {
      border-color: GrayText;
      opacity: 1;
    }

    .switch:disabled:not([aria-checked="true"]) .thumb {
      background: GrayText;
    }

    .switch:disabled[aria-checked="true"] .track {
      background: GrayText;
    }

    .switch:disabled[aria-checked="true"] .thumb {
      background: Canvas;
    }
  }
</style>
