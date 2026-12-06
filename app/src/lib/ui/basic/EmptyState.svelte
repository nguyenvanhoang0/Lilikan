<!-- Trạng thái rỗng (phiếu P-B06, Trang-thai §1): nói người viết đang ở đâu và làm gì tiếp,
     kèm đích để bắt đầu ngay thay vì bắt tạo thứ khác trước. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    // Chữ đã dịch bởi nơi gọi qua t().
    title: string;
    description?: string;
    // Cấp tiêu đề theo chỗ đặt trong trang.
    level?: 2 | 3 | 4;
    // Nút dẫn tới việc tiếp theo, thường là Button.
    actions?: Snippet;
  }

  let { title, description, level = 2, actions }: Props = $props();
</script>

<section class="empty">
  <svelte:element this={`h${level}`} class="title">{title}</svelte:element>
  {#if description}
    <p class="description">{description}</p>
  {/if}
  {#if actions}
    <div class="actions">{@render actions()}</div>
  {/if}
</section>

<style>
  .empty {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-3);
    padding: var(--space-6) 0;
    font-family: var(--font-ui);
    color: var(--color-text);
  }

  .title {
    margin: 0;
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
    font-weight: var(--font-weight-strong);
  }

  .description {
    margin: 0;
    max-inline-size: var(--writing-measure);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
    color: var(--color-text-muted);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
