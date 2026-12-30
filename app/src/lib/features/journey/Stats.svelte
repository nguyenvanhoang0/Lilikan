<!-- Hàng ô số của Tiến độ và Sản lượng (phiếu P-B72; A26 `.kp`). -->
<script lang="ts">
  interface Props {
    // `missing`: `value` là chữ thay cho số, ví dụ «Chưa đo».
    items: readonly { value: string; label: string; missing?: boolean }[];
  }

  let { items }: Props = $props();
</script>

<ul>
  {#each items as item (item.label)}
    <li>
      <b class:missing={item.missing}>{item.value}</b>
      <small>{item.label}</small>
    </li>
  {/each}
</ul>

<style>
  ul {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* A26 `.kp div`: rộng ít nhất 150 px. */
  li {
    box-sizing: border-box;
    min-inline-size: calc(var(--space-7) * 3 + var(--space-2));
    padding: var(--space-3) var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  /* Số 22 px của bản sao, xấp xỉ 1,5 lần cỡ tiêu đề mục. */
  b {
    display: block;
    font-size: calc(var(--font-size-heading) * 1.5);
    line-height: 1.4;
    font-variant-numeric: tabular-nums;
  }

  .missing {
    color: var(--color-text-muted);
    font-weight: var(--font-weight-regular);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>
