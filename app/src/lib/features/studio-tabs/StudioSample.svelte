<!-- Soạn thảo nhiều tab trên dữ liệu mẫu (phiếu P-B63).
     Còn lại: khi P-B62 gộp, thêm `register.sample.ts` trỏ tới đây và nối `featureViews("tab")` vào `views`. -->
<script lang="ts">
  import SampleTimeline from "./SampleTimeline.svelte";
  import { SAMPLE_DOCS, sampleWorkspace } from "./sample";
  import type { StudioView } from "./sources";
  import StudioTabs from "./StudioTabs.svelte";

  const views: readonly StudioView[] = [
    {
      id: "timeline",
      titleKey: "studio_tabs.page.timeline",
      component: SampleTimeline,
    },
  ];
</script>

<StudioTabs initial={sampleWorkspace()} documents={SAMPLE_DOCS} {views} />
