<!-- Một ô nhập của bảng sửa lịch (phiếu P-E22). Enter hay rời ô thì lưu, Esc trả lại giá trị đang có; lỗi nằm ngay
     dưới ô và chữ vừa gõ còn nguyên. Chữ đang gõ do nơi gọi giữ. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { isComposing } from "../../ui/overlay/keyboard";

  interface Props {
    label: string;
    text: string;
    // Lỗi đã dịch.
    message?: string;
    disabled: boolean;
    size: "title" | "name" | "number";
    // Nút đứng hai bên ô, ví dụ − và +.
    before?: Snippet;
    after?: Snippet;
    oninput: (text: string) => void;
    // `byEnter` là `false` khi lưu vì rời ô.
    oncommit: (byEnter: boolean) => void;
    oncancel: () => void;
  }

  let {
    label,
    text,
    message,
    disabled,
    size,
    before,
    after,
    oninput,
    oncommit,
    oncancel,
  }: Props = $props();

  const id = $props.id();
  const errorId = `${id}-error`;
  let input = $state<HTMLInputElement>();

  export function focus(): void {
    input?.focus();
    input?.select();
  }

  function onkeydown(event: KeyboardEvent): void {
    // Đang ghép chữ thì Enter, Esc thuộc bộ gõ (MHT-12).
    if (isComposing(event)) return;
    if (event.key === "Enter") {
      event.preventDefault();
      oncommit(true);
    } else if (event.key === "Escape") {
      oncancel();
    }
  }
</script>

<div class="field {size}">
  <div class="line">
    {@render before?.()}
    <input
      bind:this={input}
      type="text"
      inputmode={size === "number" ? "decimal" : undefined}
      autocomplete="off"
      aria-label={label}
      aria-invalid={message ? true : undefined}
      aria-describedby={message ? errorId : undefined}
      value={text}
      {disabled}
      oninput={(event: Event & { currentTarget: HTMLInputElement }) =>
        oninput(event.currentTarget.value)}
      onblur={() => oncommit(false)}
      {onkeydown}
    />
    {@render after?.()}
  </div>
  {#if message}
    <p id={errorId} role="alert">{message}</p>
  {/if}
</div>

<style>
  .field {
    min-inline-size: 0;
  }

  .line {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }

  input {
    box-sizing: border-box;
    inline-size: calc(var(--space-6) * 4);
    min-inline-size: 0;
    block-size: var(--control-height);
    padding: 0 var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
  }

  .title,
  .title input {
    inline-size: 100%;
  }

  .title input {
    font-size: var(--font-size-heading);
    font-weight: var(--font-weight-strong);
  }

  .number input {
    flex: 1;
    max-inline-size: calc(var(--space-6) * 3);
    text-align: center;
  }

  input[aria-invalid="true"] {
    border-color: var(--color-error);
  }

  input:disabled {
    background: var(--color-bg);
    color: var(--color-text-muted);
  }

  input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  /* Câu lỗi xuống dòng trong bề rộng của ô, không đẩy chữ đơn vị bên cạnh. */
  p {
    inline-size: 0;
    min-inline-size: 100%;
    margin: var(--space-1) 0 0;
    color: var(--color-error);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
