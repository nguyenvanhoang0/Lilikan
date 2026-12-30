<script lang="ts" generics="Value extends string">
  interface Props {
    label: string;
    // Lựa chọn `disabled` vẫn hiện nhưng mờ; nơi gọi ghi lý do cạnh nhóm.
    options: readonly { value: Value; label: string; disabled?: boolean }[];
    value: Value;
    onchange: (value: Value) => void;
    // `joined`: các đoạn liền nhau, có vạch ngăn, đoạn đang chọn tô kín (A0 `.seg`, phiếu P-E13).
    variant?: "rounded" | "joined";
  }
  let {
    label,
    options,
    value,
    onchange,
    variant = "rounded",
  }: Props = $props();
  const name = $props.id();
</script>

<div
  class="segments"
  class:joined={variant === "joined"}
  role="radiogroup"
  aria-label={label}
>
  {#each options as option (option.value)}
    <label class:unavailable={option.disabled}>
      <input
        type="radio"
        {name}
        value={option.value}
        checked={value === option.value}
        disabled={option.disabled}
        onchange={() => onchange(option.value)}
      />
      <span>{option.label}</span>
    </label>
  {/each}
</div>

<style>
  .segments {
    display: inline-flex;
    flex-wrap: wrap;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }
  label {
    position: relative;
    display: flex;
    cursor: pointer;
  }
  input {
    position: absolute;
    opacity: 0;
    inset: 0;
    margin: 0;
    cursor: inherit;
  }
  span {
    display: flex;
    align-items: center;
    min-block-size: var(--control-height);
    padding-inline: var(--space-2);
    border-radius: var(--radius-control);
    color: var(--color-text);
    font-size: var(--font-size-secondary);
  }
  .unavailable {
    cursor: default;
  }
  .unavailable span {
    color: var(--color-text-muted);
  }
  input:checked + span {
    color: var(--color-on-accent);
    background: var(--color-accent);
    font-weight: var(--font-weight-strong);
  }
  input:focus-visible + span {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }
  .joined {
    border-color: var(--color-control-line);
  }
  .joined label + label {
    border-inline-start: var(--border-width) solid var(--color-line);
  }
  .joined span {
    min-block-size: calc(var(--control-height) - 2 * var(--border-width));
    padding-inline: var(--space-3);
    border-radius: 0;
  }
  .joined label:first-child span {
    border-start-start-radius: calc(
      var(--radius-control) - var(--border-width)
    );
    border-end-start-radius: calc(var(--radius-control) - var(--border-width));
  }
  .joined label:last-child span {
    border-start-end-radius: calc(var(--radius-control) - var(--border-width));
    border-end-end-radius: calc(var(--radius-control) - var(--border-width));
  }
  /* Đoạn đang chọn tô cùng màu với vòng focus, nên vòng nằm ngoài đoạn và đè lên đoạn bên cạnh. */
  .joined input:focus-visible + span {
    position: relative;
    z-index: 1;
    outline-offset: var(--focus-ring-width);
  }
  @media (forced-colors: active) {
    input:checked + span {
      border: var(--border-width) solid currentColor;
    }
    /* Kể cả khi đang chọn: màu khóa của hệ thống thắng màu chữ thường. */
    input:disabled + span {
      color: GrayText;
    }
  }
</style>
