<!-- Dải tab «Mục khác trong Thư viện» dưới Kệ Truyện (phiếu P-B62; B1 `.sh-tabbed`). Nhận danh sách qua props để
     màn mẫu dựng thử được mà không vào Thư viện thật. Không có màn nào thì không vẽ gì. -->
<script lang="ts">
  import { t } from "../i18n/translate";
  import Tabs from "../ui/basic/Tabs.svelte";
  import type { FeatureView } from "./registry";

  interface Props {
    views: readonly FeatureView[];
  }

  let { views }: Props = $props();

  // Màn nằm trong tab không mở qua tuyến: không có tham số, và không có nơi để quay lại nên `onback` giữ nguyên
  // tab đang chọn (quyết định TL, duyệt vòng 1 #569).
  const params = new URLSearchParams();
  const stay = () => {};
  const tabs = $derived(
    views.map(({ id, titleKey }) => ({ id, label: t(titleKey) })),
  );
</script>

{#if views.length > 0}
  <div class="groups">
    <Tabs label={t("shell.library_groups.label")} {tabs}>
      {#snippet panel(selected)}
        {@const view = views.find(({ id }) => id === selected)}
        {#if view}
          <view.component {params} onback={stay} />
        {/if}
      {/snippet}
    </Tabs>
  </div>
{/if}

<style>
  /* B1 `.sh-tab`: cao 44 px (32 + 12), đệm 14 px (12 + 2), cách nhau 2 px. */
  .groups :global([role="tablist"]) {
    gap: calc(var(--space-1) / 2);
  }

  .groups :global([role="tab"]) {
    min-block-size: calc(var(--control-height) + var(--space-3));
    padding-inline: calc(var(--space-3) + var(--space-1) / 2);
  }
</style>
