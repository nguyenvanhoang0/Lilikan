<!-- Ô tìm có biểu tượng kính lúp (A22 `.sbox`), dùng cho Tìm trong Cài đặt và Lọc phím. -->
<script lang="ts">
  interface Props {
    // Chữ đã qua t().
    label: string;
    placeholder: string;
    value: string;
  }

  let { label, placeholder, value = $bindable() }: Props = $props();
</script>

<div class="box">
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path
      d="M15.6 15.6 21 21M17.6 10.8a6.8 6.8 0 1 1-13.6 0 6.8 6.8 0 0 1 13.6 0Z"
    />
  </svg>
  <input
    type="search"
    aria-label={label}
    {placeholder}
    spellcheck="false"
    bind:value
  />
</div>

<style>
  .box {
    position: relative;
  }

  svg {
    position: absolute;
    inset-block-start: 50%;
    inset-inline-start: var(--space-3);
    inline-size: var(--space-4);
    block-size: var(--space-4);
    translate: 0 -50%;
    fill: none;
    stroke: var(--color-text-muted);
    stroke-width: 1.7;
    stroke-linecap: round;
    pointer-events: none;
  }

  input {
    box-sizing: border-box;
    inline-size: 100%;
    block-size: var(--control-height);
    padding-inline: calc(var(--space-5) + var(--space-3)) var(--space-3);
    border: var(--border-width) solid var(--color-text-muted);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
  }

  input::placeholder {
    color: var(--color-text-muted);
  }

  input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }
</style>
