<!-- Chỗ trống có tên trang, giữ chỗ cho nội dung tab chưa có (phiếu P-B63). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import EmptyState from "../../ui/basic/EmptyState.svelte";

  let { titleKey }: { titleKey: string } = $props();
</script>

<div class="page"><EmptyState title={t(titleKey)} /></div>

<style>
  .page {
    padding: 0 var(--space-5);
  }
</style>
