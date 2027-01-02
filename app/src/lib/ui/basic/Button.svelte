<!-- Nút (phiếu P-B06, He-thiet-ke "Nút"). Nhãn chữ cho đích chính và thao tác có hậu quả;
     nút chỉ có biểu tượng vẫn mang tên truy cập và chú giải bằng chính nhãn. -->
<script lang="ts" module>
  // `primary` cho đích chính của màn hình, `danger` cho việc xóa hay bỏ không lấy lại được, `secondary` cho mọi
  // thao tác khác.
  export type ButtonVariant = "primary" | "secondary" | "danger";
</script>

<script lang="ts">
  import type { Snippet } from "svelte";
  import Spinner from "./Spinner.svelte";

  interface Props {
    // Nhãn đã dịch bởi nơi gọi qua t().
    label: string;
    // Nút lặp ở nhiều hàng: tên truy cập thêm tên của hàng, chữ trên nút giữ nguyên.
    target?: string;
    variant?: ButtonVariant;
    // Biểu tượng SVG trang trí; tên truy cập luôn là `label`.
    icon?: Snippet;
    // Ẩn nhãn, chỉ hiện biểu tượng; nhãn thành tên truy cập và chú giải.
    iconOnly?: boolean;
    // Đang chạy: giữ focus và nhãn, bỏ qua lần bấm, báo aria-busy.
    busy?: boolean;
    disabled?: boolean;
    // Tới giới hạn (đầu, cuối danh sách) hoặc tạm khóa: mờ và bỏ qua lần bấm nhưng vẫn giữ focus.
    atLimit?: boolean;
    type?: "button" | "submit";
    // `id` của biểu mẫu khi nút gửi nằm ngoài nó, như ở chân hộp (phiếu P-F68).
    form?: string;
    onclick?: (event: MouseEvent) => void;
  }

  let {
    label,
    target,
    variant = "secondary",
    icon,
    iconOnly = false,
    busy = false,
    disabled = false,
    atLimit = false,
    type = "button",
    form,
    onclick,
  }: Props = $props();

  function handleClick(event: MouseEvent) {
    // Không dùng `disabled` khi đang chạy hay tới giới hạn, để focus không rơi khỏi nút giữa chừng.
    if (busy || atLimit) {
      event.preventDefault();
      return;
    }
    onclick?.(event);
  }
</script>

<button
  class="button"
  class:primary={variant === "primary"}
  class:danger={variant === "danger"}
  class:icon-only={iconOnly}
  class:at-limit={atLimit}
  {type}
  {form}
  {disabled}
  aria-busy={busy}
  aria-disabled={busy || atLimit || undefined}
  aria-label={target ? `${label} · ${target}` : iconOnly ? label : undefined}
  title={iconOnly ? label : undefined}
  onclick={handleClick}
>
  {#if busy}
    <Spinner />
  {:else if icon}
    <span class="icon" aria-hidden="true">{@render icon()}</span>
  {/if}
  {#if !iconOnly}
    <span class="label">{label}</span>
  {/if}
</button>

<style>
  .button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    min-block-size: var(--control-height);
    max-inline-size: 100%;
    padding: 0 var(--space-4);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-body);
    cursor: pointer;
  }

  .primary {
    border-color: var(--color-accent);
    background: var(--color-accent);
    color: var(--color-on-accent);
    font-weight: var(--font-weight-strong);
  }

  /* `.btn.dng` của A0: chữ đỏ, viền đỏ, nền trong. */
  .danger {
    border-color: var(--color-error);
    background: transparent;
    color: var(--color-error);
  }

  .button:hover:not(:disabled, [aria-disabled="true"]) {
    background: var(--color-selected);
  }

  .primary:hover:not(:disabled, [aria-disabled="true"]) {
    background: color-mix(in srgb, var(--color-accent) 90%, white);
  }

  .icon-only {
    inline-size: var(--control-height);
    padding: 0;
  }

  .label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .icon {
    display: inline-flex;
  }

  .button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .button:disabled,
  .at-limit,
  .button[aria-busy="true"] {
    cursor: default;
  }

  .button:disabled,
  .at-limit {
    color: var(--color-text-muted);
    background: var(--color-bg);
    border-color: var(--color-line);
  }

  @media (forced-colors: active) {
    .at-limit {
      border-color: GrayText;
      color: GrayText;
    }
  }
</style>
