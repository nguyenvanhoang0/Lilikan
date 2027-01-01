<!-- Đầu trang Bộ công cụ (A22 `.bk-back`, `.lhd`): đứng sẵn cả khi chưa đọc được Truyện (phiếu P-F78). -->
<script lang="ts">
  interface Props {
    // Tên nơi đã mở màn, là nhãn của nút về.
    backTo: string;
    title: string;
    // Trống khi chưa đọc xong; dòng vẫn giữ chỗ.
    summary: string;
    onback: () => void;
  }

  let { backTo, title, summary, onback }: Props = $props();

  let heading: HTMLHeadingElement;

  export function focus(): void {
    heading.focus();
  }
</script>

<header>
  <button class="back" type="button" onclick={onback}>
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d="M19 12H5M11 6l-6 6 6 6" />
    </svg>
    <span>{backTo}</span>
  </button>
  <h1 tabindex="-1" bind:this={heading}>{title}</h1>
  <p class="summary">
    {#if summary}{summary}{:else}&nbsp;{/if}
  </p>
</header>

<style>
  header {
    min-inline-size: 0;
  }

  /* A22 `.bk-back`: cao 28 px, không viền, lùi ra để chữ thẳng mép tiêu đề. */
  .back {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    max-inline-size: 100%;
    min-block-size: calc(var(--space-5) + var(--space-1));
    margin-inline-start: calc(var(--space-1) * -1);
    padding: 0 var(--space-1);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    cursor: pointer;
  }

  .back:hover {
    background: var(--color-selected);
  }

  .back:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .back span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  svg {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  /* A22 `.lhd .h1`: 30 px. */
  h1 {
    margin: 0;
    font-size: calc(var(--font-size-heading) * 2);
    line-height: var(--control-height);
  }

  .summary {
    margin: var(--space-1) 0 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  h1:focus-visible {
    border-radius: var(--radius-control);
    outline: var(--focus-ring-width) solid var(--color-focus);
  }
</style>
