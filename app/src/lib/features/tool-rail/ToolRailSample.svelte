<!--
  Vùng viết mẫu có ray và cột công cụ (phiếu P-B64), xem ở `#/p/tool-rail`; `?nav=right` giả thanh điều hướng
  bên phải. Phiếu nối vào Soạn thảo thật dùng `ToolRail.svelte` và `reading-place.ts`.
-->
<script lang="ts">
  import type { DocEditor as DocEditorApi } from "../../editor/create-editor";
  import DocEditor from "../../editor/DocEditor.svelte";
  import { t } from "../../i18n/translate";
  import {
    featureViews,
    realFeatureViews,
    type FeatureViewProps,
  } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import { provideNotesHost } from "./context";
  import { NoteBook } from "./note-book";
  import { keepReadingPlace } from "./reading-place";
  import { railTools } from "./rail";
  import { SAMPLE_CONTENT, sampleNotes } from "./sample";
  import ToolRail from "./ToolRail.svelte";

  let { params }: FeatureViewProps = $props();

  // Màn thật cần nơi đang viết của Soạn thảo, nên ray mẫu chỉ có màn mẫu.
  const real = realFeatureViews("tool");
  const tools = railTools(featureViews("tool")).filter(
    (view) => !real.includes(view),
  );

  const situation = $derived(viewState(params));
  const book = $derived(new NoteBook(sampleNotes(situation)));
  const navSide = $derived(params.get("nav") === "right" ? "right" : "left");
  const editable = $derived(
    situation !== "read_only" && situation !== "busy" && situation !== "locked",
  );

  let root = $state<HTMLElement>();
  let area = $state<HTMLElement>();
  let host = $state<{ docEditor(): DocEditorApi | null }>();
  let windowWidth = $state(0);
  let top = $state(0);
  let footprint = $state(0);
  let paragraphIds = $state.raw<readonly string[]>([]);
  let caretParagraph = $state<string>();

  // Khung xem của vỏ chỉ có chiều cao tối thiểu; vùng viết và bảng cần chiều cao cố định để tự cuộn.
  $effect(() => {
    void windowWidth;
    const view = root?.ownerDocument.defaultView;
    if (root && view) top = root.getBoundingClientRect().top + view.scrollY;
  });

  $effect(() => {
    host?.docEditor()?.editor.setEditable(editable, false);
  });

  // Đoạn và con trỏ đọc từ Doc đang mở: tách hay xóa đoạn thì bảng xếp lại theo.
  $effect(() => {
    const editor = host?.docEditor()?.editor;
    if (!editor || !area) return;
    let known: string | undefined;
    const read = () => {
      const { doc, selection } = editor.state;
      const ids: string[] = [];
      let caret: string | undefined;
      doc.forEach((node, offset) => {
        if (node.type.name !== "paragraph") return;
        const id = String(node.attrs.id);
        ids.push(id);
        if (selection.head > offset && selection.head < offset + node.nodeSize)
          caret = id;
      });
      // Chọn cả bản văn thì đầu vùng chọn không nằm trong đoạn nào: giữ đoạn vừa có con trỏ nếu còn.
      known = caret ?? ids.find((id) => id === known);
      paragraphIds = ids;
      caretParagraph = known;
    };
    read();
    editor.on("transaction", read);
    const stop = keepReadingPlace(area, editor);
    return () => {
      editor.off("transaction", read);
      stop();
    };
  });

  function goTo(paragraphId: string): void {
    const editor = host?.docEditor()?.editor;
    if (!editor) return;
    let position: number | undefined;
    editor.state.doc.forEach((node, offset) => {
      if (node.attrs.id === paragraphId) position = offset;
    });
    if (position === undefined) return;
    editor.commands.setTextSelection(position + 1);
    editor.view.focus();
    const paragraph = editor.view.nodeDOM(position);
    if (paragraph instanceof HTMLElement)
      paragraph.scrollIntoView({ block: "center" });
  }

  provideNotesHost({
    get book() {
      return book;
    },
    get paragraphIds() {
      return paragraphIds;
    },
    get caretParagraph() {
      return caretParagraph;
    },
    goTo,
  });
</script>

<svelte:window bind:innerWidth={windowWidth} />

<div
  class="sample"
  bind:this={root}
  style:--top={`${top}px`}
  data-footprint={footprint}
>
  <div class="writing" bind:this={area} data-writing>
    <div class="heading"><h1>{t("tool_rail.sample.heading")}</h1></div>
    <DocEditor
      bind:this={host}
      content={SAMPLE_CONTENT}
      label={t("tool_rail.sample.editor")}
      lang="vi"
    />
  </div>
  <ToolRail
    {tools}
    {navSide}
    {params}
    onfootprint={(value: number) => (footprint = value)}
  />
</div>

<style>
  .sample {
    display: flex;
    block-size: calc(100vh - var(--top));
    overflow: hidden;
  }

  .writing {
    flex: 1;
    min-inline-size: 0;
    overflow: auto;
    /* `keepReadingPlace` tự giữ chỗ; để trình duyệt cùng neo thì chỗ đọc bị dời hai lần. */
    overflow-anchor: none;
    padding: var(--space-6);
    background: var(--color-paper);
  }

  /* Cùng phông và cỡ chữ với vùng viết để `ch` cho cùng bề rộng dòng. */
  .heading {
    max-inline-size: var(--writing-measure);
    margin: 0 auto var(--space-5);
    font-family: var(--font-writing);
    font-size: var(--font-size-writing);
  }

  h1 {
    margin: 0;
    font-size: var(--font-size-page-title);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-page-title);
  }
</style>
