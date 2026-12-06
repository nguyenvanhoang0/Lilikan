<!-- Ô chọn bật/tắt một lựa chọn độc lập (phiếu P-B06). Dùng ô gốc của trình duyệt để giữ
     hành vi bàn phím và chế độ tương phản cao của Windows. -->
<script lang="ts">
  interface Props {
    // Nhãn đã dịch bởi nơi gọi qua t().
    label: string;
    checked?: boolean;
    disabled?: boolean;
    onchange?: (checked: boolean) => void;
  }

  let {
    label,
    checked = $bindable(false),
    disabled = false,
    onchange,
  }: Props = $props();

  // Nghiệm thu P-B06 cho Space và Enter cùng kích hoạt; ô gốc chỉ nhận Space.
  function handleKeydown(event: KeyboardEvent) {
    if (event.key !== "Enter" || disabled) return;
    event.preventDefault();
    checked = !checked;
    onchange?.(checked);
  }
</script>

<label class="checkbox">
  <input
    type="checkbox"
    bind:checked
    {disabled}
    onchange={() => onchange?.(checked)}
    onkeydown={handleKeydown}
  />
  <span>{label}</span>
</label>

<style>
  .checkbox {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--control-height);
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
    color: var(--color-text);
    cursor: pointer;
  }

  input {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    margin: 0;
    accent-color: var(--color-accent);
  }

  input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  input:disabled + span {
    color: var(--color-text-muted);
  }
</style>
