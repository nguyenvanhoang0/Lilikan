<!-- Bảng Ghi chú trên bài mẫu (phiếu P-B64), cho ray mẫu `#/p/tool-rail` và danh mục `#/p/notes-sample`. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { notesHost, toolHost } from "./context";
  import type { Note } from "./notes";
  import NotesPanel from "./NotesPanel.svelte";
  import { SAMPLE_PARAGRAPH_IDS, sampleBook } from "./sample";

  let { params }: FeatureViewProps = $props();

  const host = notesHost();
  const tools = toolHost();
  const situation = $derived(viewState(params));
  // Mở riêng ở `#/p/notes-sample` thì không có vùng viết: dùng sổ mẫu và danh sách đoạn mẫu.
  const ownBook = $derived(host ? undefined : sampleBook(situation));
  const book = $derived(host?.book ?? ownBook ?? sampleBook("first"));
  const paragraphIds = $derived(host?.paragraphIds ?? SAMPLE_PARAGRAPH_IDS);
  const target = $derived(host?.caretParagraph ?? paragraphIds[0]);

  function goTo(note: Note): void {
    const go = () => {
      if (note.anchor) host?.goTo(note.anchor.start.paragraph_id);
    };
    if (tools) tools.leaveWindow(go);
    else go();
  }
</script>

<ViewStateNotice state={situation} />
{#if situation === "loading"}
  <LoadingState />
{:else}
  <NotesPanel
    {book}
    {paragraphIds}
    targetLabel={t("tool_rail.notes.new_for", {
      number: target === undefined ? 1 : paragraphIds.indexOf(target) + 1,
    })}
    hasSelection={false}
    readOnly={situation === "read_only" ||
      situation === "busy" ||
      situation === "locked"}
    onadd={() =>
      book.add(() =>
        Promise.resolve({
          revisionId: "",
          place: { kind: "paragraph", paragraph_id: target ?? "" },
        }),
      )}
    ongo={host ? goTo : undefined}
  />
{/if}
