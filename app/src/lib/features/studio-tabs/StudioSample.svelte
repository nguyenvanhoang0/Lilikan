<!-- Soạn thảo nhiều tab trên dữ liệu mẫu (phiếu P-B63), xem ở `#/p/studio`. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { featureViews, type FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import SampleTimeline from "./SampleTimeline.svelte";
  import type { DocContent } from "../../editor/create-editor";
  import { SAMPLE_DOCS, sampleWorkspace } from "./sample";
  import SampleDocBody from "./SampleDocBody.svelte";
  import type { StudioPageEntry, StudioView } from "./sources";
  import StudioTabs from "./StudioTabs.svelte";
  import type {
    Frame,
    NewFrame,
    SpaceChange,
    Workspace,
  } from "../../workspace/tabs";

  // Bản mẫu chỉ có tình huống bình thường; mã đang chọn ghi ra thuộc tính để công cụ xem đọc được.
  let { params }: FeatureViewProps = $props();
  // Còn lại: màn thật (P-B70) đã thay chỗ trống này; xóa khi TL cập nhật Mục lục đọc của P-B86 trỏ vào tệp này.
  const placeholder: StudioView = {
    id: "studio-sample-timeline",
    titleKey: "studio_tabs.page.timeline",
    component: SampleTimeline,
  };
  // Màn theo Truyện cần kho thật, bản mẫu không có Truyện nào.
  const real: readonly StudioView[] = featureViews("tab").filter(
    ({ needsStory }) => !needsStory,
  );
  const views = real.some(({ id }) => id === "timeline") ? real : [placeholder];

  // Nội dung thật: P-B77.
  const pages: readonly StudioPageEntry[] = [
    { id: "app:search", titleKey: "studio_tabs.page.search" },
    { id: "app:settings", titleKey: "studio_tabs.page.settings" },
  ];

  let space = $state.raw<Workspace>(sampleWorkspace());
  // Bản đang có của từng Doc mẫu: đóng khung rồi mở lại không mất chữ vừa gõ.
  let docs = $state.raw(SAMPLE_DOCS);
  const documents = $derived(
    docs.map(({ docId, title, label, role }) => ({
      docId,
      title,
      label,
      role,
    })),
  );

  // Bản mẫu không có gì để lưu nên mọi thao tác thành ngay.
  function apply(change: SpaceChange): Promise<boolean> {
    space = change(space);
    return Promise.resolve(true);
  }

  function keep(docId: string, content: DocContent): void {
    docs = docs.map((doc) => (doc.docId === docId ? { ...doc, content } : doc));
  }

  let host = $state<HTMLElement>();
  let windowWidth = $state(0);
  let top = $state(0);

  let studio = $state<{
    requestFrame(doc: NewFrame, from: "address"): void;
  }>();
  // `?open=<docId>` gọi cửa vào của khung phụ (phiếu P-B99), một lần mỗi khi giá trị đổi; ID lạ thì bỏ qua.
  const openId = $derived(params.get("open"));

  $effect(() => {
    // Chữ vừa gõ cũng đổi `documents`: không theo dõi, để khung không mở lại lần nữa.
    const doc = untrack(() => documents).find(({ docId }) => docId === openId);
    if (!studio || !doc) return;
    const target = studio;
    // Chờ `top` vào CSS để vùng khung có đúng chiều cao.
    void tick().then(() => target.requestFrame(doc, "address"));
  });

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
  <StudioTabs
    bind:this={studio}
    {space}
    onspace={(next: Workspace) => (space = next)}
    request={apply}
    close={apply}
    {documents}
    {views}
    {pages}
  >
    {#snippet body(frame: Frame, editing: boolean)}
      {@const doc = docs.find(({ docId }) => docId === frame.docId)}
      {#if doc}
        <SampleDocBody
          {doc}
          label={frame.label}
          {editing}
          onchange={(content: DocContent) => keep(doc.docId, content)}
        />
      {/if}
    {/snippet}
  </StudioTabs>
</div>

<style>
  .sample {
    block-size: calc(100vh - var(--top));
  }
</style>
