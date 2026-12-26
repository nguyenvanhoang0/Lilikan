<!-- Studio (phiếu P-B10): mở một Doc ở khung chính bằng `DocEditor`, đặt lại vị trí Viết tiếp, nối vòng tự lưu
     qua `WritingSession`. Đổi Chương, rời trang và đóng cửa sổ đi qua cổng kết phiên của `WritingSession`
     (17 §5.2); Studio khóa, mở lại vùng viết theo cổng và hiện hộp xác nhận đóng khi lưu vẫn lỗi. Tải lại trang
     không chờ được: chỉ gửi lượt chốt. Mở từ điểm của không gian lúc khởi động thì đối chiếu kết quả SD-02 và báo
     mốc `resume_editable`. Đầu trang là tên Chương hoặc Bản thảo, đổi tại chỗ (P-B57); bản thảo chưa đặt tên thì
     hiện mờ chữ đầu của bài. Nút quay lại về đúng nơi đã mở Doc (P-B59). -->
<script lang="ts">
  import {
    getText,
    getTextSerializersFromSchema,
    type Editor,
  } from "@tiptap/core";
  import { onMount, tick, untrack } from "svelte";
  import { SvelteMap } from "svelte/reactivity";
  import { newOpId, type WritingCommands } from "../lib/bridge/commands";
  import type { SearchOpenTarget, TargetResult } from "../lib/bridge/search";
  import {
    destroyWindow,
    onPageHide,
    pageLanguage,
  } from "../lib/bridge/runtime";
  import type { EditMark } from "../lib/editor/activity-marks";
  import DocEditor from "../lib/editor/DocEditor.svelte";
  import FindBar from "../lib/editor/FindBar.svelte";
  import FormatBar from "../lib/editor/FormatBar.svelte";
  import type {
    DocContent,
    DocEditor as DocEditorApi,
  } from "../lib/editor/create-editor";
  import type { DraftRef } from "../lib/features/library/draft-moves";
  import { draftStandIn, firstLine } from "../lib/features/library/draft-text";
  import LoadError from "../lib/features/library/LoadError.svelte";
  import {
    asAppError,
    backupError,
  } from "../lib/features/settings/backup-text";
  import { t } from "../lib/i18n/translate";
  import type { AppError } from "../lib/types/gen/AppError";
  import { ERROR_RETRY } from "../lib/types/gen/codes";
  import type { ChapterId } from "../lib/types/gen/ChapterId";
  import type { DocTarget } from "../lib/types/gen/DocTarget";
  import type { EdDocOpenRes } from "../lib/types/gen/EdDocOpenRes";
  import type { LibDocPlaceGetRes } from "../lib/types/gen/LibDocPlaceGetRes";
  import type { OpId } from "../lib/types/gen/OpId";
  import { PARAMS } from "../lib/types/gen/params";
  import type { StoryId } from "../lib/types/gen/StoryId";
  import type { VaultChapterMarkdownGetRes } from "../lib/types/gen/VaultChapterMarkdownGetRes";
  import type { VaultJobStatusRes } from "../lib/types/gen/VaultJobStatusRes";
  import BackgroundJob from "../lib/ui/basic/BackgroundJob.svelte";
  import Button from "../lib/ui/basic/Button.svelte";
  import EditableTitle from "../lib/ui/basic/EditableTitle.svelte";
  import ErrorState from "../lib/ui/basic/ErrorState.svelte";
  import LoadingState from "../lib/ui/basic/LoadingState.svelte";
  import Dialog from "../lib/ui/overlay/Dialog.svelte";
  import { tabbables } from "../lib/ui/overlay/keyboard";
  import type { MenuItem } from "../lib/ui/overlay/menu";
  import MenuButton from "../lib/ui/overlay/MenuButton.svelte";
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
    pickExportFolder: () => Promise<string | null>;
    target: DocTarget;
    // Điểm của không gian khi Studio mở từ Viết tiếp lúc khởi động, cùng đích với `target`.
    resume: StartupResume | null;
    searchOpening: SearchOpenTarget | null;
    // Trình soạn đã nhận được chữ (phiếu P-B61).
    oneditable?: () => void;
    onopenmain: () => Promise<TargetResult["status"] | undefined>;
    // Kho chỉ đọc: không đổi tên được. Khác `can_edit`, vốn còn sai khi khung khác giữ quyền.
    readOnly: boolean;
    libraryHref: string;
    // Trang Truyện hoặc Quyển đã mở Doc; `null` là Thư viện.
    docOpener: { href: string; label: string } | null;
    // Hai lệnh của bản thảo (phiếu P-B60); `oncreated` chạy sau khi bản thảo đang mở thành Chương.
    moveDraft: (draft: DraftRef) => void;
    draftToChapter: (
      draft: DraftRef,
      independent: boolean,
      oncreated: () => void,
    ) => void;
    notice: IncidentNotice | null;
    onacknowledge: () => void;
  }

  interface ExportIntent {
    readonly storyId: StoryId;
    readonly chapterId: ChapterId;
    readonly title: string;
    readonly includeArchived: boolean;
    readonly directory: string;
  }

  interface ExportJob {
    readonly intent: ExportIntent;
    readonly jobId: string | null;
    readonly status: VaultJobStatusRes;
  }

  interface ReplacePrompt extends ExportIntent {
    readonly files: string[];
  }

  let {
    commands,
    pickExportFolder,
    target,
    resume,
    searchOpening,
    oneditable,
    onopenmain,
    readOnly,
    libraryHref,
    docOpener,
    moveDraft,
    draftToChapter,
    notice,
    onacknowledge,
  }: Props = $props();

  let editor = $state<{ docEditor(): DocEditorApi | null }>();
  let tools = $state<HTMLDivElement>();
  let findBar = $state<{ show(withReplace: boolean): Promise<void> }>();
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
  // Doc là Chương hay Bản thảo, và tên hiện hành: nguồn chung cho đầu trang, ô tìm và tên lúc xuất.
  let place = $state.raw<LibDocPlaceGetRes | null>(null);
  let placeError = $state.raw<AppError | null>(null);
  // Chữ đầu của bài đang soạn, đứng thay tên bản thảo còn trống.
  let openingLine = $state("");
  let renaming = $state(false);
  // Trạng thái sao chép và xuất Chương từ menu ⋯ (P-B51).
  let chapterMeta = $state.raw<VaultChapterMarkdownGetRes | null>(null);
  let metaError = $state.raw<AppError | null>(null);
  let chapterMetaSeq = 0;
  let copyBusy = $state(false);
  let copyNotice = $state<string | null>(null);
  let copyError = $state<string | null>(null);
  let exportJob = $state.raw<ExportJob | null>(null);
  let exportMinimized = $state(false);
  let exportCancelling = $state(false);
  let exportSubmitting = $state(false);
  let exportToggle = $state<HTMLButtonElement>();
  let replacePrompt = $state.raw<ReplacePrompt | null>(null);
  let replaceOpen = $state(false);
  let session: WritingSession | null = null;
  let prepared = false;
  let alive = true;
  // Giữ bản nội dung đã lưu theo revision để sao chép thuần khớp đúng revision vừa chốt.
  let latestSaved: { revisionId: string; content: DocContent } | null = null;
  const savedByRev = new SvelteMap<string, DocContent>();
  // Ngôn ngữ Doc chưa có trong `EdDocOpenRes`; tạm dùng ngôn ngữ giao diện (câu hỏi ở Bàn giao P-B10).
  const lang = pageLanguage();

  const docTitle = $derived(place?.title ?? chapterMeta?.title ?? "");
  const back = $derived(
    docOpener ?? {
      href: libraryHref,
      label: t("studio.page.back"),
    },
  );
  const canExport = $derived(
    chapterMeta?.story_id !== undefined &&
      chapterMeta?.chapter_id !== undefined,
  );
  const docMenuItems = $derived<MenuItem[]>([
    { id: "copy_markdown", label: t("studio.menu.copy_markdown") },
    { id: "copy_plain", label: t("studio.menu.copy_plain") },
    ...(canExport
      ? [{ id: "export_markdown", label: t("studio.menu.export_markdown") }]
      : []),
    // Lõi chỉ dời bản thảo ở Thư viện, nên bản thảo đã thuộc Truyện không có «Dời vào Truyện…».
    ...(place?.kind === "draft" && !searchOpening?.snapshot
      ? [
          ...(place.story_id === null
            ? [
                {
                  id: "move_draft",
                  label: t("studio.menu.move_draft"),
                  disabled: readOnly,
                  separatorBefore: true,
                },
              ]
            : []),
          {
            id: "draft_to_chapter",
            label: t("library.promote.open"),
            disabled: readOnly,
            separatorBefore: place.story_id !== null,
          },
        ]
      : []),
  ]);
  const exportPolling = $derived(
    exportJob &&
      (exportJob.status.phase === "queued" ||
        exportJob.status.phase === "running")
      ? exportJob.jobId
      : null,
  );
  const exportTitle = $derived(
    exportJob
      ? t("studio.export.job_title", {
          title: exportJob.intent.title || t("studio.export.untitled"),
        })
      : "",
  );
  const exportError = $derived(
    exportJob?.status.phase === "failed" && exportJob.status.error
      ? backupError(exportJob.status.error)
      : null,
  );
  const exportMessage = $derived.by(() => {
    if (!exportJob) return undefined;
    if (exportError) return exportError.message;
    const fileName =
      exportJob.status.phase === "done"
        ? exportReceiptFileName(exportJob.status.receipt)
        : null;
    return fileName !== null
      ? t("studio.export.job_file", {
          file: fileName,
          directory: exportJob.intent.directory,
        })
      : t("studio.export.job_directory", {
          directory: exportJob.intent.directory,
        });
  });

  onMount(() => {
    const current = untrack(() => ({
      target,
      resume,
      searchOpening,
      commands,
    }));
    alive = true;
    const snapshot = current.searchOpening?.snapshot;
    const loading = snapshot
      ? Promise.resolve(snapshot)
      : current.commands.edDocOpen({
          pane_id: MAIN_PANE_ID,
          is_main_pane: true,
          workspace_key: WORKSPACE_KEY,
          continue_writing: current.resume !== null,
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
        openingLine = firstLine(res.content);
        void loadPlace();
        void loadChapterMeta(res.revision_id);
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

  // Hỏi tiến độ việc xuất nền theo chu kỳ `[goi] chu_ky_hoi_tien_do`.
  $effect(() => {
    const jobId = exportPolling;
    const currentCommands = commands;
    if (jobId === null || exportMinimized) return;
    let stopped = false;
    let timeout: ReturnType<typeof globalThis.setTimeout> | undefined;
    async function poll(id: string) {
      const current = exportJob;
      if (!current || current.jobId !== id) return;
      let status: VaultJobStatusRes;
      try {
        status = await currentCommands.vaultJobStatus({ job_id: id });
      } catch (reason) {
        if (!stopped && exportJob?.jobId === id) {
          exportJob = {
            ...current,
            status: {
              phase: "failed",
              item_count: current.status.item_count,
              receipt: null,
              error: asAppError(reason),
            },
          };
        }
        return;
      }
      if (stopped || exportJob?.jobId !== id) return;
      const conflicts = conflictingFiles(status.error);
      if (status.phase === "failed" && conflicts.length > 0) {
        replacePrompt = { ...current.intent, files: conflicts };
        replaceOpen = true;
        exportJob = null;
        return;
      }
      exportJob = { ...current, status };
      if (status.phase === "queued" || status.phase === "running") {
        timeout = globalThis.setTimeout(
          () => void poll(id),
          PARAMS.goi.chu_ky_hoi_tien_do,
        );
      }
    }
    untrack(() => void poll(jobId));
    return () => {
      stopped = true;
      globalThis.clearTimeout(timeout);
    };
  });

  function conflictingFiles(appError: AppError | null): string[] {
    if (appError?.code !== "conflict.state" || !appError.fields) return [];
    return appError.fields
      .filter((entry) => entry.reason_key === "exists")
      .map((entry) => entry.field);
  }

  async function loadPlace() {
    placeError = null;
    try {
      const res = await commands.libDocPlaceGet({
        context_id: target.context_id,
        doc_id: target.doc_id,
      });
      if (alive) place = res;
    } catch (reason) {
      if (alive) placeError = asAppError(reason);
    }
  }

  // Ô tên bị gỡ khi rời trang vẫn chốt, lúc đó `target` đã là Doc kế: đổi tên theo Doc của trang này.
  const ownTarget = untrack(() => target);

  // Tên Chương ở Chương, tên Bản thảo ở Doc. Không mở lại Doc: vùng viết và quyền sửa giữ nguyên.
  async function renameDoc(
    current: LibDocPlaceGetRes,
    op_id: OpId,
    title: string,
  ) {
    const renamed =
      current.kind === "chapter"
        ? await commands.libChapterUpdate({
            op_id,
            story_id: current.story_id,
            chapter_id: current.chapter_id,
            title,
          })
        : await commands.edDocRename({
            op_id,
            ...ownTarget,
            title,
          });
    place = { ...current, title: renamed.title };
  }

  function readNamesAgain() {
    if (placeError !== null) void loadPlace();
    if (metaError !== null) void loadChapterMeta();
  }

  async function loadChapterMeta(revisionId?: string) {
    const currentRevision =
      revisionId ?? session?.revisionId ?? opened?.revision_id;
    if (!currentRevision) return;
    const seq = ++chapterMetaSeq;
    metaError = null;
    try {
      const meta = await commands.vaultChapterMarkdownGet({
        context_id: target.context_id,
        doc_id: target.doc_id,
        revision_id: currentRevision,
      });
      if (!alive || seq !== chapterMetaSeq) return;
      chapterMeta = meta;
    } catch (reason) {
      if (!alive || seq !== chapterMetaSeq) return;
      metaError = asAppError(reason);
    }
  }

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
    latestSaved = {
      revisionId: res.revision_id,
      content: res.content as DocContent,
    };
    savedByRev.set(res.revision_id, res.content as DocContent);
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
      const sessionCommands: WritingCommands = {
        ...commands,
        async edDocSave(req) {
          const result = await commands.edDocSave(req);
          if (!savedByRev.has(result.revision_id)) {
            savedByRev.set(result.revision_id, req.content as DocContent);
          }
          return result;
        },
      };
      session = startWriting({
        commands: sessionCommands,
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
          const currentRev = session?.revisionId;
          if (currentRev !== undefined) {
            const content = savedByRev.get(currentRev);
            if (content !== undefined) {
              latestSaved = { revisionId: currentRev, content };
            }
            if (!copyBusy) {
              for (const rev of savedByRev.keys()) {
                if (rev !== currentRev) savedByRev.delete(rev);
              }
            }
          }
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
    if (res.can_edit) oneditable?.();
  }

  // Ctrl+F, Ctrl+H của Chương thay cho tìm trong trang của WebView2, dù focus đang ở đâu trong màn (P-B74).
  function findKeys(event: KeyboardEvent) {
    const key = event.key.toLowerCase();
    if (
      !event.ctrlKey ||
      event.shiftKey ||
      event.altKey ||
      (key !== "f" && key !== "h") ||
      findBar === undefined
    )
      return;
    event.preventDefault();
    if (globalThis.document.querySelector("dialog[open]") === null)
      void findBar.show(key === "h");
  }

  // Phần mép trên cửa sổ bị dải khung và cụm thanh dính che, để vùng viết cuộn con trỏ ra dưới phần đó.
  function coveredTop(): number {
    const view = tools?.ownerDocument.defaultView;
    if (!tools || !view) return 0;
    const top = Number.parseFloat(view.getComputedStyle(tools).top) || 0;
    return top + tools.offsetHeight;
  }

  function changed(content: DocContent, marks: EditMark[]) {
    if (session === null) return;
    session.change(content, marks);
    openingLine = firstLine(content);
    unsaved = true;
    copyNotice = null;
    resume?.measure.useful();
  }

  function plainTextOf(tiptap: Editor, content: DocContent): string {
    const { schema } = tiptap.state;
    const node = schema.nodeFromJSON(content);
    return getText(node, {
      blockSeparator: "\n",
      textSerializers: getTextSerializersFromSchema(schema),
    });
  }

  async function writeClipboard(text: string): Promise<boolean> {
    try {
      if (typeof globalThis.navigator.clipboard?.writeText !== "function") {
        copyError = t("studio.copy.clipboard_error");
        return false;
      }
      await globalThis.navigator.clipboard.writeText(text);
      return true;
    } catch {
      copyError = t("studio.copy.clipboard_error");
      return false;
    }
  }

  async function copyChapter(format: "markdown" | "plain") {
    const instance = editor?.docEditor();
    if (!opened || !instance || copyBusy) return;
    copyBusy = true;
    copyError = null;
    copyNotice = session?.hasUnsaved ? t("studio.copy.saving") : null;
    try {
      let revisionId: string;
      try {
        revisionId = session ? await session.flush() : opened.revision_id;
      } catch (reason) {
        if (!alive) return;
        copyNotice = null;
        saveError = asAppError(reason);
        return;
      }
      if (!alive) return;
      if (format === "markdown") {
        metaError = null;
        const seq = ++chapterMetaSeq;
        let res: VaultChapterMarkdownGetRes;
        try {
          res = await commands.vaultChapterMarkdownGet({
            context_id: target.context_id,
            doc_id: target.doc_id,
            revision_id: revisionId,
          });
        } catch (reason) {
          if (!alive) return;
          copyNotice = null;
          if (seq === chapterMetaSeq) metaError = asAppError(reason);
          return;
        }
        if (!alive) return;
        if (seq === chapterMetaSeq) chapterMeta = res;
        if (await writeClipboard(res.markdown)) {
          copyNotice = t("studio.copy.markdown_done");
        } else {
          copyNotice = null;
        }
      } else {
        const content =
          savedByRev.get(revisionId) ??
          (latestSaved?.revisionId === revisionId
            ? latestSaved.content
            : (opened.content as DocContent));
        const text = plainTextOf(instance.editor, content);
        if (await writeClipboard(text)) {
          copyNotice = t("studio.copy.plain_done");
        } else {
          copyNotice = null;
        }
      }
    } finally {
      copyBusy = false;
      const currentRev = session?.revisionId;
      if (currentRev !== undefined) {
        for (const rev of savedByRev.keys()) {
          if (rev !== currentRev) savedByRev.delete(rev);
        }
      }
    }
  }

  function exportReceiptFileName(
    receipt: VaultJobStatusRes["receipt"],
  ): string | null {
    if (
      receipt !== null &&
      typeof receipt === "object" &&
      !Array.isArray(receipt) &&
      typeof receipt.file_name === "string" &&
      receipt.file_name.length > 0
    ) {
      return receipt.file_name;
    }
    return null;
  }

  function failExport(
    meta: VaultChapterMarkdownGetRes,
    directory: string,
    reason: unknown,
  ) {
    if (!meta.story_id || !meta.chapter_id) return;
    exportJob = {
      intent: {
        storyId: meta.story_id,
        chapterId: meta.chapter_id,
        title: docTitle,
        includeArchived: meta.include_archived ?? false,
        directory,
      },
      jobId: null,
      status: {
        phase: "failed",
        item_count: 0,
        receipt: null,
        error: asAppError(reason),
      },
    };
    exportMinimized = false;
  }

  async function exportChapter() {
    const meta = chapterMeta;
    if (
      !meta?.story_id ||
      !meta.chapter_id ||
      exportSubmitting ||
      exportPolling
    )
      return;
    let directory: string | null;
    try {
      directory = await pickExportFolder();
    } catch (reason) {
      if (!alive) return;
      failExport(meta, "", reason);
      return;
    }
    if (!alive || directory === null) return;
    await startExport(
      {
        storyId: meta.story_id,
        chapterId: meta.chapter_id,
        title: docTitle,
        includeArchived: meta.include_archived ?? false,
        directory,
      },
      false,
    );
  }

  async function startExport(intent: ExportIntent, replaceExisting: boolean) {
    exportSubmitting = true;
    exportMinimized = false;
    try {
      const submission = await commands.vaultExport({
        op_id: newOpId(),
        story_id: intent.storyId,
        context_id: target.context_id,
        scope: { Chapter: intent.chapterId },
        include_archived: intent.includeArchived,
        replace_existing: replaceExisting,
        directory: intent.directory,
      });
      if (!alive) return;
      if (submission.status === "cancelled") {
        exportJob = null;
        return;
      }
      exportJob = {
        intent,
        jobId: submission.job_id,
        status: { phase: "queued", item_count: 0, receipt: null, error: null },
      };
    } catch (reason) {
      if (!alive) return;
      exportJob = {
        intent,
        jobId: null,
        status: {
          phase: "failed",
          item_count: 0,
          receipt: null,
          error: asAppError(reason),
        },
      };
    } finally {
      exportSubmitting = false;
    }
  }

  async function cancelExportJob() {
    if (!exportPolling || exportCancelling) return;
    exportCancelling = true;
    try {
      await commands.vaultJobCancel({
        job_id: exportPolling,
        op_id: newOpId(),
      });
    } catch (reason) {
      if (alive && exportJob) {
        exportJob = {
          ...exportJob,
          status: {
            ...exportJob.status,
            phase: "failed",
            error: asAppError(reason),
          },
        };
      }
    } finally {
      exportCancelling = false;
    }
  }

  async function minimizeExportJob() {
    exportMinimized = true;
    await tick();
    exportToggle?.focus();
  }

  function keepOldFile() {
    replaceOpen = false;
    replacePrompt = null;
  }

  function confirmReplaceFile() {
    const pending = replacePrompt;
    replaceOpen = false;
    replacePrompt = null;
    if (pending) void startExport(pending, true);
  }

  function handleDocMenu(id: string) {
    if (id === "copy_markdown") void copyChapter("markdown");
    else if (id === "copy_plain") void copyChapter("plain");
    else if (id === "export_markdown") void exportChapter();
    else if (place?.kind === "draft") {
      const draft = { target: ownTarget, title: place.title };
      if (id === "move_draft") moveDraft(draft);
      else if (id === "draft_to_chapter")
        draftToChapter(draft, place.story_id === null, () => {
          void loadPlace();
          void loadChapterMeta();
        });
    }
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

<svelte:window onkeydown={findKeys} />

<article class="studio" aria-labelledby="studio-title">
  <header class="bar">
    <a class="back" href={back.href} bind:this={backLink}>{back.label}</a>
    {#if place === null}
      <h1 id="studio-title">{t("studio.page.title")}</h1>
    {:else}
      {@const current = place}
      <div
        class="doc-title"
        class:stand-in={current.kind === "draft" &&
          current.title === "" &&
          !renaming}
      >
        <EditableTitle
          id="studio-title"
          size="heading"
          bind:editing={renaming}
          value={current.title}
          untitled={current.kind === "chapter"
            ? t("library.chapter.untitled")
            : draftStandIn(openingLine)}
          {readOnly}
          onsave={(opId: OpId, title: string) =>
            renameDoc(current, opId, title)}
        />
      </div>
    {/if}
    {#if opened !== null && opened.can_edit}
      <span class="status" role="status">
        {unsaved ? t("studio.save.unsaved") : t("studio.save.saved")}
      </span>
    {/if}
    {#if opened !== null}
      <div class="bar-actions">
        <MenuButton
          items={docMenuItems}
          label={t("studio.menu.label")}
          onselect={handleDocMenu}
        >
          ⋯
        </MenuButton>
      </div>
    {/if}
  </header>

  {#if copyNotice !== null}
    <p class="notice" role="status">{copyNotice}</p>
  {/if}
  {#if copyError !== null}
    <p class="copy-error" role="alert">{copyError}</p>
  {/if}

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
    {#if placeError !== null || metaError !== null}
      <ErrorState error={placeError ?? metaError} onretry={readNamesAgain} />
    {/if}
    <div class="tools" class:pinned={opened.can_edit} bind:this={tools}>
      {#if opened.can_edit}
        <FormatBar
          docEditor={() => editor?.docEditor() ?? null}
          onsearch={() => void findBar?.show(false)}
        />
      {/if}
      <FindBar
        bind:this={findBar}
        docEditor={() => editor?.docEditor() ?? null}
        target={docTitle || t("studio.find.target")}
      />
    </div>
    <DocEditor
      bind:this={editor}
      content={opened.content as DocContent}
      label={t("studio.editor.label")}
      {lang}
      onChange={changed}
      topInset={coveredTop}
    />
  {/if}
</article>

{#if exportJob && !exportMinimized}
  <div class="job-slot">
    <BackgroundJob
      title={exportTitle}
      status={exportJob.status.phase === "done"
        ? t("studio.export.job_done", { count: exportJob.status.item_count })
        : t(`settings.job.${exportJob.status.phase}`, {
            count: exportJob.status.item_count,
          })}
      running={exportJob.status.phase === "running"}
      failed={exportJob.status.phase === "failed"}
      message={exportMessage}
      onminimize={() => void minimizeExportJob()}
      ondismiss={!exportPolling
        ? () => {
            exportJob = null;
          }
        : undefined}
    >
      {#snippet actions()}
        {#if exportPolling}
          <Button
            label={t("settings.common.cancel")}
            busy={exportCancelling}
            onclick={() => void cancelExportJob()}
          />
        {:else}
          <Button
            label={t("settings.common.close")}
            onclick={() => {
              exportJob = null;
            }}
          />
        {/if}
      {/snippet}
    </BackgroundJob>
  </div>
{:else if exportJob && exportMinimized}
  <div class="outside-status">
    <button
      bind:this={exportToggle}
      type="button"
      aria-expanded="false"
      onclick={() => {
        exportMinimized = false;
      }}
    >
      {exportTitle}
    </button>
  </div>
{/if}

<Dialog
  bind:open={replaceOpen}
  title={t("studio.export.replace_title")}
  oncancel={keepOldFile}
>
  <p>{t("studio.export.replace_description")}</p>
  {#if replacePrompt}
    <p class="notice">{t("studio.export.version_note")}</p>
    <ul class="conflict-files">
      {#each replacePrompt.files as file (file)}
        <li>{file}</li>
      {/each}
    </ul>
  {/if}
  {#snippet footer()}
    <!-- Giữ tệp cũ đứng trước để focus đầu tiên không rơi vào nút ghi đè. -->
    <Button label={t("studio.export.keep_old")} onclick={keepOldFile} />
    <Button
      variant="primary"
      label={t("studio.export.replace_confirm")}
      onclick={confirmReplaceFile}
    />
  {/snippet}
</Dialog>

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
    align-items: center;
    gap: var(--space-4);
  }

  /* Chỉ mang màu cho tên; ô sửa vẫn là mục trực tiếp của hàng đầu trang. */
  .doc-title {
    display: contents;
  }

  .stand-in {
    color: var(--color-text-muted);
  }

  .bar-actions {
    margin-inline-start: auto;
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

  /* Doc chỉ đọc không có thanh định dạng: thanh tìm tự dính như trước. */
  .tools {
    display: contents;
  }

  /* Thanh định dạng và thanh tìm dính chung ngay dưới dải khung cửa sổ, theo thứ tự của A0. */
  .tools.pinned {
    display: block;
    position: sticky;
    z-index: 1;
    inset-block-start: var(--frame-height, 0);
  }

  .copy-error {
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    color: var(--color-error);
  }

  .conflict-files {
    margin: var(--space-2) 0 0;
    padding-inline-start: var(--space-5);
    font-size: var(--font-size-secondary);
    overflow-wrap: anywhere;
  }

  .job-slot {
    position: fixed;
    z-index: 2;
    inset-inline-end: calc(var(--space-4) + var(--space-1));
    inset-block-end: calc(var(--space-6) + var(--space-3));
    inline-size: min(
      calc(4 * var(--space-8) + var(--space-7) + var(--space-1)),
      calc(100vw - 2 * var(--space-5))
    );
  }

  .outside-status {
    position: fixed;
    inset-inline-end: calc(var(--space-4) + var(--space-1));
    inset-block-end: 0;
    z-index: 2;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control) var(--radius-control) 0 0;
    background: var(--color-paper);
    color: var(--color-text);
    font: var(--font-size-label) / var(--line-height-label) var(--font-ui);
  }

  .outside-status button {
    border: 0;
    padding: var(--space-1) var(--space-3);
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
</style>
