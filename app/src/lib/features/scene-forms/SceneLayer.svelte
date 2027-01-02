<!-- Lớp cảnh trên một khung viết (phiếu P-B48): lệnh «Tạo cảnh từ vùng chọn…» cắm vào thanh nổi và menu chuột phải của
     trình soạn (`SelectionLayer`, P-F03), hộp tạo cảnh và phần tô của cảnh đang chọn. Mỗi khung một lớp; khung chỉ đọc
     chỉ có phần tô. -->
<script lang="ts">
  import type { Editor } from "@tiptap/core";
  import { tick, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import type { SelectionCommand } from "../../editor/selection";
  import { t } from "../../i18n/translate";
  import type { AppError } from "../../types/gen/AppError";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import type { OpId } from "../../types/gen/OpId";
  import type { TlChapterScenesGetRes } from "../../types/gen/TlChapterScenesGetRes";
  import { canResend, toAppError } from "../../workspace/autosave";
  import { studioContext } from "../../workspace/studio-context";
  import CreateSceneDialog from "./CreateSceneDialog.svelte";
  import { sceneTypes } from "./labels";
  import { answered } from "../../bridge/deadline";
  import { chapterItem, storyTimelineName, toastSceneMade } from "./live";
  import {
    addPassageHighlight,
    highlightPassages,
    docParagraphs,
    readCaretParagraph,
    readPassage,
    readSelection,
    textBoundaries,
    type TextSelectionInfo,
  } from "./passage-editor";
  import { sceneBook, type SceneScope } from "./scene-book.svelte";
  import {
    rowPassages,
    sceneGaps,
    sceneItems,
    sceneName,
    typeBefore,
    type Passage,
  } from "./scenes";

  interface Props {
    editor: Editor;
    target: DocTarget;
    // Khung đang giữ quyền sửa.
    editable: boolean;
    // ID đoạn của bản vừa lưu, ghép thành chuỗi.
    savedParagraphs: string;
    // Lệnh cho thanh nổi; `null` khi không có Chương, Timeline đang tắt hoặc khung chỉ đọc.
    command?: SelectionCommand | null;
  }

  let {
    editor,
    target,
    editable,
    savedParagraphs,
    command = $bindable(null),
  }: Props = $props();

  // Loại dùng khi Chương chưa có cảnh nào (quyết định TL 23/12, #674).
  const FIRST_TYPE = "action";

  const app = appCommands();
  const studio = studioContext();
  const book = sceneBook();

  const home = $derived(studio.homeOf(target));
  const place = $derived(home.place?.kind === "chapter" ? home.place : null);
  const chapter = $derived(
    place &&
      chapterItem(
        home.chapters?.find(
          ({ chapter_id }) => chapter_id === place.chapter_id,
        ) ?? { ...place, chapter_no: null },
      ),
  );
  const scope = $derived.by((): SceneScope | null =>
    place
      ? {
          context_id: target.context_id,
          chapter_id: place.chapter_id,
          volume_id: place.volume_id,
        }
      : null,
  );
  const read = $derived(scope ? book.read(scope) : undefined);
  const timeline = $derived(
    read?.res?.timeline?.name ||
      storyTimelineName(home.place?.story_title ?? null),
  );

  let selecting = $state(false);
  // Vùng chọn lúc mở hộp.
  let selection = $state.raw<TextSelectionInfo | null>(null);
  let dialogOpen = $state(false);
  let name = $state("");
  // Loại chọn trong hộp; `null` khi chưa đọc được danh mục, lúc đó loại tính ở lượt tạo.
  let typeCode = $state<string | null>(null);
  let busy = $state(false);
  let error = $state.raw<AppError | null>(null);
  let opener: HTMLElement | undefined;
  // Lượt tạo chưa có kết quả: gửi lại đúng tên và `op_id` cũ trước, rồi mới đổi tên (MHT-06).
  interface Attempt {
    readonly op_id: OpId;
    readonly title: string;
    readonly type_code: string;
  }
  let unsure: Attempt | null = null;

  // Chưa biết Timeline có tắt không thì chưa đưa lệnh ra, để nút không hiện rồi biến mất.
  const offered = $derived(
    editable &&
      chapter !== null &&
      read !== undefined &&
      read.res?.enabled !== false,
  );
  $effect(() => {
    command = offered
      ? {
          id: "scene",
          label: t("scene_forms.bar.create"),
          holding: dialogOpen,
          run: openDialog,
        }
      : null;
  });

  const docId = $derived(target.doc_id);

  // Nơi dùng dựng lớp mới cho mỗi trình soạn, nên chỉ gắn phần tô một lần.
  untrack(() => {
    addPassageHighlight(editor);
  });

  $effect(() => {
    const current = editor;
    const doc = docId;
    return untrack(() => {
      const keep = () => {
        book.keepParagraphs(doc, docParagraphs(current));
      };
      const select = () => {
        selecting = !current.state.selection.empty;
      };
      select();
      const changed = ({
        transaction,
      }: {
        transaction: { docChanged: boolean };
      }) => {
        if (transaction.docChanged) keep();
      };
      keep();
      current.on("selectionUpdate", select);
      current.on("transaction", changed);
      return () => {
        current.off("selectionUpdate", select);
        current.off("transaction", changed);
        book.dropParagraphs(doc);
      };
    });
  });

  // Bản vừa lưu có thêm hoặc bớt đoạn thì neo có thể đã mất hoặc còn lại chỗ khác.
  let known = untrack(() => savedParagraphs);
  $effect(() => {
    if (savedParagraphs === known) return;
    known = savedParagraphs;
    const changed = scope;
    if (changed) untrack(() => book.refresh(changed));
  });

  // Đọc sẵn khi bôi chữ: cần biết Timeline có đang tắt không và loại của cảnh trước.
  $effect(() => {
    const wanted = scope;
    if (!editable || !selecting || !wanted) return;
    untrack(() => {
      if (!book.read(wanted)) void book.load(wanted);
    });
  });

  const picked = $derived(
    place && book.picked?.chapterId === place.chapter_id
      ? book.picked.key
      : null,
  );
  const marks = $derived.by((): readonly Passage[] => {
    const paragraphs = book.paragraphs(target.doc_id);
    if (picked === null || !place || !read?.res || !paragraphs) return [];
    const scenes = sceneItems(read.res, place.chapter_id, paragraphs.ids);
    return rowPassages(picked, scenes, sceneGaps(scenes, paragraphs));
  });
  let marked = false;
  $effect(() => {
    const passages = marks;
    void book.picked;
    if (editor.isDestroyed || (!marked && passages.length === 0)) return;
    marked = passages.length > 0;
    highlightPassages(editor, passages);
    if (!marked || !book.takeScroll()) return;
    // Khung vừa mở còn đặt con trỏ và cuộn tới đó ở khung hình kế: cuộn tới cảnh sau lượt ấy.
    globalThis.requestAnimationFrame(() => {
      globalThis.requestAnimationFrame(() => {
        if (editor.isDestroyed) return;
        editor.view.dom
          .querySelector("[data-scene-passage]")
          ?.scrollIntoView({ block: "nearest" });
      });
    });
  });

  function openDialog(from: HTMLElement): void {
    openFor(readSelection(editor), from);
  }

  // Cột mở hộp này cho dải đoạn chưa gắn cảnh, Bảng lệnh cho chỗ đang đứng.
  $effect(() => {
    if (!offered) return;
    return book.offerCreate(docId, (passage, from) =>
      openFor(
        passage
          ? readPassage(editor, passage)
          : (readSelection(editor) ?? readCaretParagraph(editor)),
        from,
      ),
    );
  });

  function openFor(
    chosen: TextSelectionInfo | null,
    from: HTMLElement,
  ): boolean {
    selection = chosen;
    if (!selection) return false;
    opener = from;
    name = sceneName(selection.text) || t("scene_forms.create.fallback");
    typeCode =
      read?.res && scope ? readType(selection.passage, scope, read.res) : null;
    error = null;
    unsure = null;
    dialogOpen = true;
    return true;
  }

  async function cancel(): Promise<void> {
    // Lượt quá hạn có thể đã ghi: đọc lại để cột khớp kho.
    if (unsure && scope) void book.load(scope);
    unsure = null;
    await tick();
    // Ô nhập trong hộp đã lấy vùng chọn của trang; dựng lại vùng chọn của bài rồi trả focus về nút.
    editor.view.focus();
    opener?.focus();
  }

  // Theo cảnh trước vùng chọn trong Chương; cảnh dự kiến là của cả Quyển nên không tính.
  async function typeFor(passage: Passage, at: SceneScope): Promise<string> {
    if (!book.read(at)?.res) await book.load(at);
    const res = book.read(at)?.res;
    return res ? readType(passage, at, res) : FIRST_TYPE;
  }

  function readType(
    passage: Passage,
    at: SceneScope,
    res: TlChapterScenesGetRes,
  ): string {
    const ids = book.paragraphs(target.doc_id)?.ids ?? [];
    const written = sceneItems({ ...res, planned: [] }, at.chapter_id, ids);
    return typeBefore(written, at.chapter_id, passage, FIRST_TYPE);
  }

  // Lưu trước, rồi tính hai biên trên đúng bài vừa lưu. Bản đã cũ thì lưu và gửi lại một lần, cùng `op_id`.
  async function createScene(
    title: string,
    type: string | null,
    chosen: TextSelectionInfo,
    at: SceneScope,
  ): Promise<Attempt> {
    for (let turn = 0; ; turn += 1) {
      const revision_id = await studio.save();
      const range = textBoundaries(editor, chosen);
      if (!range) throw new Error("Selected paragraph has no id");
      const attempt = (unsure ??= {
        op_id: newOpId(),
        title,
        type_code: type ?? (await typeFor(chosen.passage, at)),
      });
      try {
        await answered(
          "tlSceneCreateFromText",
          app.tlSceneCreateFromText({
            op_id: attempt.op_id,
            ...target,
            revision_id,
            ...range,
            timeline_name: timeline,
            fields: {
              title: attempt.title,
              type_code: attempt.type_code,
            },
          }),
        );
        return attempt;
      } catch (reason) {
        const failed = toAppError(reason);
        if (failed.code === "conflict.stale" && turn === 0) continue;
        // Lõi đã từ chối hẳn: lần bấm sau là một lượt mới.
        if (!canResend(failed)) unsure = null;
        // eslint-disable-next-line @typescript-eslint/only-throw-error -- Giữ nguyên AppError cho bên gọi.
        throw failed;
      }
    }
  }

  async function create(title: string): Promise<void> {
    const chosen = selection;
    const at = scope;
    const type = typeCode;
    if (!chosen || !at || busy) return;
    busy = true;
    error = null;
    try {
      const made = await createScene(title, type, chosen, at);
      // ID cảnh là `op_id` của lượt tạo.
      const scene_id: string = made.op_id;
      if (made.title !== title || (type !== null && made.type_code !== type)) {
        await answered(
          "tlSceneUpdate",
          app.tlSceneUpdate({
            op_id: newOpId(),
            context_id: at.context_id,
            scene_id,
            title,
            summary: null,
            type_code: type ?? made.type_code,
          }),
        );
      }
      unsure = null;
      dialogOpen = false;
      selection = null;
      toastSceneMade(
        app,
        { context_id: at.context_id, scene_id },
        t("scene_forms.toast.created", { name: title }),
        t("scene_forms.toast.created_undone"),
        () => void book.load(at),
      );
      await tick();
      if (!editor.isDestroyed) {
        editor.commands.setTextSelection(chosen.to);
        editor.view.focus();
      }
    } catch (reason) {
      error = toAppError(reason);
    } finally {
      busy = false;
      void book.load(at);
    }
  }
</script>

{#if editable && chapter}
  {#if selection}
    <CreateSceneDialog
      bind:open={dialogOpen}
      bind:name
      bind:typeCode
      types={typeCode === null ? [] : sceneTypes(read?.res?.scene_types)}
      {chapter}
      passage={selection.passage}
      {timeline}
      {busy}
      {error}
      oncancel={() => void cancel()}
      oncreate={(title: string) => void create(title)}
    />
  {/if}
{/if}
