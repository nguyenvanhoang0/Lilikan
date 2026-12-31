<!-- Một dòng thiết lập (A22 `.row`): tên, nút ?, mô tả một dòng bên trái; điều khiển bên phải. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import HelpTip from "./HelpTip.svelte";

  interface Props {
    // Trùng `SettingEntry.id` để tìm thiết lập focus đúng điều khiển.
    id: string;
    // Chữ đã qua t().
    label: string;
    description: string;
    explanation?: string;
    // Điều khiển rộng nằm dưới tên, như nhóm ô chọn của thanh trạng thái.
    stacked?: boolean;
    // Mục hướng dẫn hai, ba câu (phiếu P-F70), không theo luật mô tả một dòng của thiết lập.
    prose?: boolean;
    children: Snippet;
  }

  let {
    id,
    label,
    description,
    explanation,
    stacked = false,
    prose = false,
    children,
  }: Props = $props();
</script>

<div class="row" class:stacked data-setting={id}>
  <div class="text">
    <div class="name">
      <span class="label" tabindex="-1" data-label>{label}</span>
      {#if explanation}
        <HelpTip subject={label} text={explanation} />
      {/if}
    </div>
    <p data-description={prose ? undefined : ""}>{description}</p>
  </div>
  <div class="control" data-control>
    {@render children()}
  </div>
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding-block: var(--space-3);
    padding-inline-start: var(--space-3);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .stacked {
    flex-direction: column;
    align-items: stretch;
    gap: var(--space-2);
  }

  .text {
    flex: 1;
    min-inline-size: 0;
  }

  .name {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .label {
    font-weight: var(--font-weight-strong);
  }

  .label:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .control {
    flex: none;
    max-inline-size: 60%;
  }

  .stacked .control {
    max-inline-size: none;
  }
</style>
