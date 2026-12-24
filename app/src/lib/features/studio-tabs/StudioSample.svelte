<!-- Soạn thảo nhiều tab trên dữ liệu mẫu (phiếu P-B63), xem ở `#/p/studio`. -->
<script lang="ts">
  import { featureViews, type FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import SampleTimeline from "./SampleTimeline.svelte";
  import { SAMPLE_DOCS, sampleWorkspace } from "./sample";
  import type { StudioView } from "./sources";
  import StudioTabs from "./StudioTabs.svelte";

  // Bản mẫu chỉ có tình huống bình thường; mã đang chọn ghi ra thuộc tính để công cụ xem đọc được.
  let { params }: FeatureViewProps = $props();
  // Còn lại: màn thật (P-B70) đã thay chỗ trống này; xóa khi TL cập nhật Mục lục đọc của P-B86 trỏ vào tệp này.
  const placeholder: StudioView = {
    id: "studio-sample-timeline",
    titleKey: "studio_tabs.page.timeline",
    component: SampleTimeline,
  };
  const real: readonly StudioView[] = featureViews("tab");
  const views = real.some(({ id }) => id === "timeline") ? real : [placeholder];

  let host = $state<HTMLElement>();
  let windowWidth = $state(0);
  let top = $state(0);

  // Khung xem của vỏ chỉ có chiều cao tối thiểu; Soạn thảo cần chiều cao cố định để từng khung tự cuộn.
  // Thanh chọn tình huống phía trên có thể xuống dòng khi cửa sổ đổi bề rộng.
  $effect(() => {
    void windowWidth;
    const view = host?.ownerDocument.defaultView;
    if (host && view) top = host.getBoundingClientRect().top + view.scrollY;
  });
</script>

<svelte:window bind:innerWidth={windowWidth} />

<div
  class="sample"
  data-state={viewState(params)}
  bind:this={host}
  style:--top={`${top}px`}
>
  <StudioTabs initial={sampleWorkspace()} documents={SAMPLE_DOCS} {views} />
</div>

<style>
  .sample {
    block-size: calc(100vh - var(--top));
  }
</style>
