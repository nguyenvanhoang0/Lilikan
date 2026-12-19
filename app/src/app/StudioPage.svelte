<!-- Studio (phiếu P-B10): mở một Doc ở khung chính bằng `DocEditor`, đặt lại vị trí Viết tiếp, nối vòng tự lưu
     qua `WritingSession`. Đổi Chương, rời trang và đóng cửa sổ đi qua cổng kết phiên của `WritingSession`
     (17 §5.2); Studio khóa, mở lại vùng viết theo cổng và hiện hộp xác nhận đóng khi lưu vẫn lỗi. Tải lại trang
     không chờ được: chỉ gửi lượt chốt. Mở từ điểm của không gian lúc khởi động thì đối chiếu kết quả SD-02 và báo
     mốc `resume_editable`. -->
<script lang="ts">
  import type { Editor } from "@tiptap/core";
  import { onMount, untrack } from "svelte";
  import type { WritingCommands } from "../lib/bridge/commands";
  import type { SearchOpenTarget, TargetResult } from "../lib/bridge/search";
  import {
    destroyWindow,
    onPageHide,
    pageLanguage,
  } from "../lib/bridge/runtime";
  import type { EditMark } from "../lib/editor/activity-marks";
  import DocEditor from "../lib/editor/DocEditor.svelte";
  import type {
    DocContent,
    DocEditor as DocEditorApi,
  } from "../lib/editor/create-editor";
  import LoadError from "../lib/features/library/LoadError.svelte";
  import { t } from "../lib/i18n/translate";
  import type { AppError } from "../lib/types/gen/AppError";
  import { ERROR_RETRY } from "../lib/types/gen/codes";
  import type { DocTarget } from "../lib/types/gen/DocTarget";
  import type { EdDocOpenRes } from "../lib/types/gen/EdDocOpenRes";
  import Button from "../lib/ui/basic/Button.svelte";
  import ErrorState from "../lib/ui/basic/ErrorState.svelte";
  import LoadingState from "../lib/ui/basic/LoadingState.svelte";
  import Dialog from "../lib/ui/overlay/Dialog.svelte";
  import { tabbables } from "../lib/ui/overlay/keyboard";
  import {
    asCaret,
    caretOf,
    placeCaret,
    type CaretPlacement,
  } from "../lib/workspace/caret";
  import { markReady } from "../lib/workspace/diagnostics";
  import {
    cancelWindowClose,
    discardAndClose,
    isWindowClosing,
    MAIN_PANE_ID,
    resumeResult,
    startWriting,
    WORKSPACE_KEY,
    type StartupResume,
    type WritingSession,
  } from "../lib/workspace/writing-session";
  import type { IncidentNotice } from "../lib/workspace/incident";
  import IncidentBanner from "./IncidentBanner.svelte";
  import IncidentOpening from "./IncidentOpening.svelte";
  import { WINDOW_ACTIVATION } from "./window-activation";

  interface Props {
    commands: WritingCommands;
    target: DocTarget;
    // Điểm của không gian khi Studio mở từ Viết tiếp lúc khởi động, cùng đích với `target`.
    resume: StartupResume | null;
    searchOpening: SearchOpenTarget | null;
    onopenmain: () => Promise<TargetResult["status"] | undefined>;
    libraryHref: string;
    notice: IncidentNotice | null;
    onacknowledge: () => void;
  }

  let {
    commands,
    target,
    resume,
    searchOpening,
    onopenmain,
    libraryHref,
    notice,
    onacknowledge,
  }: Props = $props();

  let editor = $state<{ docEditor(): DocEditorApi | null }>();
  let opened = $state<EdDocOpenRes | null>(null);
  let error = $state<unknown>(null);
  let unsaved = $state(false);
  let saveError = $state<AppError | null>(null);
  let openingMain = $state(false);
  let openMainError = $state<unknown>(null);
  let openMainUnavailable = $state(false);
  let backLink = $state<HTMLAnchorElement>();
  // Hộp xác nhận đóng cửa sổ và bỏ phần chưa lưu (17 §5.2, bất biến 2).
  let confirmClose = $state(false);
  // Đoạn mô tả trong hộp xác nhận đóng; dùng để tìm lại hộp khi đưa focus về (P-B13).
  let closeDescription = $state<HTMLParagraphElement>();
  let session: WritingSession | null = null;
  let prepared = false;
  // Ngôn ngữ Doc chưa có trong `EdDocOpenRes`; tạm dùng ngôn ngữ giao diện (câu hỏi ở Bàn giao P-B10).
  const lang = pageLanguage();

  onMount(() => {
    const current = untrack(() => ({
      target,
      resume,
      searchOpening,
      commands,
    }));
    let alive = true;
    const snapshot = current.searchOpening?.snapshot;
    const loading = snapshot
      ? Promise.resolve(snapshot)
      : current.commands.edDocOpen({
          pane_id: MAIN_PANE_ID,
          is_main_pane: true,
          workspace_key: WORKSPACE_KEY,
          ...current.target,
        });
    void loading.then(
      (res) => {
        if (!alive) return;
        if (
          current.searchOpening &&
          current.searchOpening.revision !== res.revision_id
        ) {
          invalidSearchPosition("Revision changed before Studio opened");
          return;
        }
        opened = res;
      },
      (received: unknown) => {
        if (!alive) return;
        error = received;
        current.resume?.measure.settle("open_failed", false);
      },
    );
    const leave = () => void session?.end();
    const stopWatching = onPageHide(leave);
    globalThis.addEventListener(WINDOW_ACTIVATION, focusCloseDialog);
    return () => {
      alive = false;
      stopWatching();
      globalThis.removeEventListener(WINDOW_ACTIVATION, focusCloseDialog);
      void current.resume?.measure.send();
      leave();
    };
  });

  // Editor đã dựng với nội dung vừa mở: quyền sửa, vị trí, rồi mới nhận chữ gõ.
  $effect(() => {
    const instance = editor?.docEditor();
    const res = opened;
    if (!instance || res === null || prepared) return;
    prepared = true;
    untrack(() => {
      prepare(instance.editor, res);
    });
  });

  async function openMain() {
    openingMain = true;
    openMainError = null;
    openMainUnavailable = false;
    try {
      const status = await onopenmain();
      openMainUnavailable = status === "bi_xoa";
    } catch (error) {
      openMainError = error;
    } finally {
      openingMain = false;
    }
  }

  function invalidSearchPosition(detail: string) {
    error = {
      code: "notfound.object",
      retry: ERROR_RETRY["notfound.object"],
      fields: null,
      detail,
    } satisfies AppError;
    opened = null;
  }

  function placeSearchCaret(
    tiptap: Editor,
    opening: SearchOpenTarget,
  ): boolean {
    const position = opening.position;
    if (position.kind === "start") return true;
    // P-C15 dùng con trỏ JSON tới nút chữ. Cây editor giữ nguyên thứ tự các
    // nút của revision và ProseMirror đếm offset chữ theo UTF-16.
    const key = position.segment_key;
    if (!/^(?:\/content\/(?:0|[1-9]\d*))+$/u.test(key)) return false;
    let node = tiptap.state.doc;
    for (const index of key.split("/content/").slice(1)) {
      const child = node.maybeChild(Number(index));
      if (!child) return false;
      node = child;
    }
    const id: unknown = node.attrs.id;
    return (
      node.isTextblock &&
      typeof id === "string" &&
      Number.isSafeInteger(position.offset_utf16) &&
      position.offset_utf16 >= 0 &&
      position.offset_utf16 <= node.content.size &&
      placeCaret(tiptap, {
        paragraph_id: id,
        offset: position.offset_utf16,
      }) === "exact"
    );
  }

  function prepare(tiptap: Editor, res: EdDocOpenRes) {
    // Cửa sổ đang đóng (bất biến 7): không mở phiên viết mới, vùng viết khóa.
    const writable = res.can_edit && !isWindowClosing();
    if (searchOpening && !placeSearchCaret(tiptap, searchOpening)) {
      invalidSearchPosition("Search segment is missing in the opened revision");
      return;
    }
    tiptap.setEditable(writable);
    // Lúc khởi động đặt theo điểm của không gian; mở thường dùng điểm của Doc do lõi trả kèm.
    const caret = resume ? resume.caret : asCaret(res.resume?.caret ?? null);
    const placement: CaretPlacement | null =
      searchOpening || caret === null ? null : placeCaret(tiptap, caret);
    tiptap.on("selectionUpdate", ({ transaction }) => {
      // Chỉ đổi vùng chọn, không đang soạn: báo phiên vị trí mới. Đang soạn thì không, vì từ đang soạn chưa giao
      // cho phiên (phiếu P-B18).
      if (!transaction.docChanged && !tiptap.view.composing) {
        session?.moveCaret(caretOf(tiptap));
      }
    });
    if (writable) {
      session = startWriting({
        commands,
        target,
        opened: res,
        // Đọc thẳng trạng thái editor lúc gọi: `selectionUpdate` vắng khi vị trí tuyệt đối giữ nguyên mà đoạn
        // đã đổi (xóa đoạn trống), nên không dùng bản sao cập nhật theo sự kiện (duyệt vòng 1 #106, C1).
        readCaret: () => caretOf(tiptap),
        setEditable: (editable) => {
          tiptap.setEditable(editable);
          if (editable) tiptap.commands.focus();
        },
        onCloseBlocked: () => {
          if (confirmClose) focusCloseDialog();
          else confirmClose = true;
        },
        onSaved: () => {
          saveError = null;
          unsaved = session?.hasUnsaved ?? false;
        },
        onError: (received) => {
          saveError = received;
          unsaved = session?.hasUnsaved ?? true;
        },
      });
      tiptap.commands.focus();
    }
    if (resume) {
      resume.measure.settle(resumeResult(resume, placement), res.can_edit);
      if (res.can_edit) markReady(commands, "resume_editable");
    }
  }

  function changed(content: DocContent, marks: EditMark[]) {
    if (session === null) return;
    session.change(content, marks);
    unsaved = true;
    resume?.measure.useful();
  }

  function keepWriting() {
    confirmClose = false;
    cancelWindowClose();
  }

  // Yêu cầu đóng khi hộp xác nhận đang mở: chỉ đưa focus về hộp (P-B13, bất biến 3). Focus còn trong hộp thì
  // giữ nguyên; nếu không, về phần tử Tab tới được đầu tiên như lúc hộp mở.
  function focusCloseDialog() {
    const dialog = closeDescription?.closest("dialog");
    if (!dialog?.open || dialog.contains(dialog.ownerDocument.activeElement))
      return;
    const first = tabbables(dialog)[0];
    if (first) first.focus();
    else dialog.focus();
  }

  // Tác giả chọn đóng và bỏ phần chưa lưu: chốt mẫu SD-02 đang chờ rồi hủy cửa sổ khi yêu cầu còn hiệu lực.
  async function discard() {
    confirmClose = false;
    if (await discardAndClose()) await destroyWindow();
  }
</script>

<article class="studio" aria-labelledby="studio-title">
  <header class="bar">
    <a class="back" href={libraryHref} bind:this={backLink}>
      {t("studio.page.back")}
    </a>
    <h1 id="studio-title">{t("studio.page.title")}</h1>
    {#if opened !== null && opened.can_edit}
      <span class="status" role="status">
        {unsaved ? t("studio.save.unsaved") : t("studio.save.saved")}
      </span>
    {/if}
  </header>

  {#if error !== null}
    <LoadError {error} focusFallback={backLink} />
  {:else if opened === null}
    {#if notice === "reloaded"}
      <IncidentOpening />
    {:else}
      <LoadingState />
    {/if}
  {:else}
    {#if notice}
      <IncidentBanner
        kind={notice}
        resumedWriting={resume !== null}
        onacknowledge={() => {
          onacknowledge();
          const instance = editor?.docEditor();
          if (instance?.editor.isEditable) instance.editor.commands.focus();
          else backLink?.focus();
        }}
      />
    {/if}
    {#if searchOpening?.snapshot}
      <p class="notice" role="status">{t("search.target.old")}</p>
      <Button
        label={t("search.target.open_tip")}
        busy={openingMain}
        onclick={() => void openMain()}
      />
      {#if openMainError}
        <ErrorState error={openMainError} />
      {:else if openMainUnavailable}
        <p class="notice" role="status">{t("search.target.deleted")}</p>
      {/if}
    {:else if searchOpening?.status === "da_doi"}
      <div class="notice" role="status">
        <strong>{t("search.target.changed")}</strong>
        <p>{t("search.target.changed_detail")}</p>
      </div>
    {/if}
    {#if !searchOpening?.snapshot && !opened.can_edit}
      <p class="notice">{t("studio.read_only")}</p>
    {/if}
    {#if saveError !== null}
      <ErrorState error={saveError} />
    {/if}
    <DocEditor
      bind:this={editor}
      content={opened.content as DocContent}
      label={t("studio.editor.label")}
      {lang}
      onChange={changed}
    />
  {/if}
</article>

<Dialog
  bind:open={confirmClose}
  title={t("studio.close.title")}
  oncancel={keepWriting}
>
  <p bind:this={closeDescription}>{t("studio.close.description")}</p>
  {#snippet footer()}
    <!-- Viết tiếp đứng trước để focus đầu tiên không rơi vào nút bỏ chữ (A11 §3). -->
    <Button label={t("studio.close.keep")} onclick={keepWriting} />
    <Button label={t("studio.close.discard")} onclick={() => void discard()} />
  {/snippet}
</Dialog>

<style>
  .studio {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    font-family: var(--font-ui);
    color: var(--color-text);
  }

  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-4);
  }

  h1 {
    margin: 0;
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
  }

  .back {
    color: var(--color-accent);
  }

  .back:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .status,
  .notice {
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    color: var(--color-text-muted);
  }
</style>
