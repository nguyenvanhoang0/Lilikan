<!-- Dải tab «Mục khác trong Thư viện» dưới Kệ Truyện (phiếu P-B62; B1 `.sh-tabbed`). Nhận danh sách qua props để
     màn mẫu dựng thử được mà không vào Thư viện thật. Không có tab nào thì không vẽ gì. Tab «Bản thảo» (P-B59) do
     trang Thư viện đưa vào, vì nó cần lệnh và số đếm mà màn đăng ký không có; luôn đứng đầu như B1. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../i18n/translate";
  import Tabs from "../ui/basic/Tabs.svelte";
  import type { FeatureView } from "./registry";

  interface Props {
    views: readonly FeatureView[];
    // Nhãn đã dịch và nội dung của tab Bản thảo.
    drafts?: { label: string; panel: Snippet };
  }

  let { views, drafts }: Props = $props();

  // Dấu `:` không có trong id của màn đăng ký nên không trùng.
  const DRAFTS = "library:drafts";

  // Màn nằm trong tab không mở qua tuyến: không có tham số, và không có nơi để quay lại nên `onback` giữ nguyên
  // tab đang chọn (quyết định TL, duyệt vòng 1 #569).
  const params = new URLSearchParams();
  const stay = () => {};
  const tabs = $derived([
    ...(drafts ? [{ id: DRAFTS, label: drafts.label }] : []),
    ...views.map(({ id, titleKey }) => ({ id, label: t(titleKey) })),
  ]);
</script>

{#if tabs.length > 0}
  <div class="groups">
    <Tabs label={t("shell.library_groups.label")} {tabs}>
      {#snippet panel(selected)}
        {@const view = views.find(({ id }) => id === selected)}
        {#if selected === DRAFTS}
          {@render drafts?.panel()}
        {:else if view}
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
