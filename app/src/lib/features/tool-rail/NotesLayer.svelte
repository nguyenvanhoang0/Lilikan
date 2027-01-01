<!-- Ghi chú trên một khung viết (phiếu P-G01): đọc ghi chú của bài, dấu ở lề và lệnh «Ghi chú» cho thanh nổi, menu chuột phải.
     Mỗi khung một lớp; khung chỉ đọc chỉ có dấu. -->
<script lang="ts">
  import type { Editor } from "@tiptap/core";
  import { untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import NoteMarks from "../../editor/NoteMarks.svelte";
  import type { SelectionCommand } from "../../editor/selection";
  import { t } from "../../i18n/translate";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import { docParagraphs } from "../scene-forms/passage-editor";
  import { docKeyOf, noteShelf } from "./live-notes";
  import { noteMarks } from "./notes";

  interface Props {
    editor: Editor;
    target: DocTarget;
    // Khung đang giữ quyền sửa.
    editable: boolean;
    // Bản đã lưu sau cùng của khung: lượt lưu có thể vừa dời hoặc làm mất chỗ gắn.
    revision: string | undefined;
    // Lệnh cho thanh nổi; `null` khi khung chỉ đọc hoặc ray không có Ghi chú.
    command?: SelectionCommand | null;
  }

  let {
    editor,
    target,
    editable,
    revision,
    command = $bindable(null),
  }: Props = $props();

  const shelf = noteShelf(appCommands());
  const docKey = $derived(docKeyOf(target));
  const book = $derived.by(() => {
    void docKey;
    return shelf.book(untrack(() => target));
  });

  // Lượt đọc đầu của bài; sau đó chỉ đọc lại khi có ghi chú để dời, để gõ chữ không kéo theo lệnh nào.
  let read: string | undefined;
  $effect(() => {
    const now = `${docKey} ${revision}`;
    untrack(() => {
      if (read === now) return;
      const first = read === undefined || book.notes === null;
      read = now;
      if (first || book.notes?.some(({ anchor }) => anchor !== null))
        void shelf.load(target);
    });
  });

  let paragraphIds = $state.raw<readonly string[]>([]);
  $effect(() => {
    const current = editor;
    const keep = () => {
      paragraphIds = docParagraphs(current).ids;
    };
    const changed = ({
      transaction,
    }: {
      transaction: { docChanged: boolean };
    }) => {
      if (transaction.docChanged) keep();
    };
    untrack(keep);
    current.on("transaction", changed);
    return () => {
      current.off("transaction", changed);
    };
  });

  const marks = $derived(
    noteMarks(book.notes ?? [], paragraphIds).map((mark) => ({
      ...mark,
      label: t("tool_rail.notes.mark", {
        count: mark.count,
        number: paragraphIds.indexOf(mark.paragraphId) + 1,
      }),
    })),
  );

  $effect(() => {
    command =
      editable && shelf.offered
        ? {
            id: "note",
            label: t("tool_rail.notes.command"),
            holding: false,
            run: () => shelf.compose(),
          }
        : null;
  });

  function open(paragraphId: string): void {
    const mark = marks.find((shown) => shown.paragraphId === paragraphId);
    if (mark) shelf.open(target, mark.noteId);
  }
</script>

<NoteMarks {editor} {marks} onopen={open} />
