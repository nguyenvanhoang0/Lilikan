<!-- Bảng Ghi chú trên ray của Soạn thảo (phiếu P-G01): ghi chú của bài ở khung đang xem. Ghi chú mới gắn vào đúng bản vừa
     lưu, nên chữ đang gõ được lưu trước. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { studioContext } from "../../workspace/studio-context";
  import { toolHost } from "./context";
  import { docKeyOf, noteShelf, placeAt } from "./live-notes";
  import type { NoteTarget } from "./note-book";
  import type { Note } from "./notes";
  import NotesPanel from "./NotesPanel.svelte";
  import { followView, goToNote, NO_VIEW, type NotesView } from "./paragraphs";

  // eslint-disable-next-line no-empty-pattern -- Cột không dùng tham số của tuyến.
  let {}: FeatureViewProps = $props();

  const app = appCommands();
  const studio = studioContext();
  const tools = toolHost();
  const shelf = noteShelf(app);

  const docKey = $derived(docKeyOf(studio.target));
  const book = $derived.by(() => {
    void docKey;
    return shelf.book(untrack(() => studio.target));
  });
  // Khung đang sửa của chính bài này; khung xem mốc cũ của cùng bài thì vẫn ghi vào bản đang viết.
  const writing = $derived(
    studio.writing && docKeyOf(studio.writing.target) === docKey
      ? studio.writing.editor
      : null,
  );
  const editor = $derived(writing ?? studio.editor);
  let view = $state.raw<NotesView>(NO_VIEW);
  let panel = $state<{ focusDraft(): void }>();

  $effect(() => {
    const current = editor;
    view = NO_VIEW;
    if (!current) return;
    return followView(current, (next) => (view = next));
  });

  // Khung viết đã đọc khi mở; đọc ở đây là cho bài mà khung của nó chưa kịp đọc.
  $effect(() => {
    void docKey;
    untrack(() => {
      if (book.notes === null) void shelf.load(studio.target);
    });
  });

  // «Ghi chú» ở thanh nổi, ở Bảng lệnh: bảng vừa mở thì con trỏ vào ô mới.
  let composed = 0;
  $effect(() => {
    const wanted = shelf.composing;
    if (wanted === composed || !panel) return;
    composed = wanted;
    if (shelf.takeCompose()) void tick().then(() => panel?.focusDraft());
  });

  const number = $derived(
    view.paragraphId === undefined
      ? 1
      : view.paragraphIds.indexOf(view.paragraphId) + 1,
  );
  const targetLabel = $derived(
    view.selected === null
      ? t("tool_rail.notes.new_for", { number })
      : t("tool_rail.notes.new_for_selection", { text: view.selected, number }),
  );
  const blocked = $derived(
    editor === null
      ? t("tool_rail.notes.blocked_opening")
      : writing === null
        ? t("tool_rail.notes.blocked_edit")
        : undefined,
  );

  // Lưu trước rồi mới tính chỗ gắn, trên đúng bài vừa lưu.
  async function prepare(wholeDoc: boolean): Promise<NoteTarget> {
    const current = writing;
    if (!current) throw new Error("No frame is editing this document");
    const revisionId = await studio.save();
    const place = wholeDoc ? ({ kind: "doc" } as const) : placeAt(current);
    if (!place) throw new Error("The caret is not in a paragraph with an id");
    return { revisionId, place };
  }

  async function remove(note: Note): Promise<boolean> {
    const from = book;
    const removed = await from.remove(note.id);
    if (removed)
      showToast({
        message: t("tool_rail.notes.removed"),
        onundo: () => void from.restore(note),
      });
    return removed;
  }

  function goTo(note: Note): void {
    const current = editor;
    if (!current) return;
    const go = () => goToNote(current, note);
    if (tools) tools.leaveWindow(go);
    else go();
  }
</script>

<NotesPanel
  bind:this={panel}
  {book}
  paragraphIds={view.paragraphIds}
  {targetLabel}
  hasSelection={view.selected !== null}
  readOnly={app.readOnly()}
  {blocked}
  onadd={() => book.add(prepare)}
  onrelink={(note: Note) => void book.relink(note.id, () => prepare(false))}
  onremove={remove}
  ongo={goTo}
  onreread={() => void shelf.load(studio.target)}
/>
