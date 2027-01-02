<!-- Trường chữ một dòng (phiếu P-B06, He-thiet-ke "Trường nhập"): nhãn bền vững, giải thích một dòng
     và lỗi đặt sát trường. Nội dung dài đi vào editor, không vào trường này. -->
<script lang="ts">
  interface Props {
    // Nhãn, giải thích và lỗi đều đã dịch bởi nơi gọi qua t().
    label: string;
    value?: string;
    hint?: string;
    // Có lỗi thì trường báo aria-invalid và đọc lỗi sau nhãn.
    error?: string;
    required?: boolean;
    disabled?: boolean;
    // Đang gửi: không nhận thêm chữ mà con trỏ vẫn ở ô.
    readonly?: boolean;
    oninput?: (value: string) => void;
    // Rời ô sau khi đã sửa.
    onchange?: () => void;
  }

  let {
    label,
    value = $bindable(""),
    hint,
    error,
    required = false,
    disabled = false,
    readonly = false,
    oninput,
    onchange,
  }: Props = $props();

  const id = $props.id();
  const hintId = `${id}-hint`;
  const errorId = `${id}-error`;
  const describedBy = $derived(
    [error ? errorId : null, hint ? hintId : null]
      .filter((part) => part !== null)
      .join(" ") || undefined,
  );
</script>

<div class="field">
  <label class="label" for={id}>
    {label}
    {#if required}
      <!-- Dấu bắt buộc chỉ để nhìn; trình đọc màn hình nghe aria-required. -->
      <span class="required" aria-hidden="true">*</span>
    {/if}
  </label>
  <input
    {id}
    class="input"
    type="text"
    bind:value
    {required}
    {disabled}
    {readonly}
    aria-required={required || undefined}
    aria-invalid={error ? true : undefined}
    aria-describedby={describedBy}
    oninput={() => oninput?.(value)}
    onchange={() => onchange?.()}
  />
  {#if error}
    <p id={errorId} class="error">{error}</p>
  {/if}
  {#if hint}
    <p id={hintId} class="hint">{hint}</p>
  {/if}
</div>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  .label {
    font-family: var(--font-ui);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    font-weight: var(--font-weight-strong);
    color: var(--color-text);
  }

  .required {
    color: var(--color-error);
  }

  .input {
    box-sizing: border-box;
    inline-size: 100%;
    min-block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
  }

  .input::placeholder {
    color: var(--color-text-muted);
    opacity: 1;
  }

  .input[aria-invalid="true"] {
    border-color: var(--color-error);
  }

  .input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .input:disabled {
    border-color: var(--color-line);
    background: var(--color-bg);
    color: var(--color-text-muted);
  }

  .error,
  .hint {
    margin: 0;
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .error {
    color: var(--color-error);
  }

  .hint {
    color: var(--color-text-muted);
  }
</style>
