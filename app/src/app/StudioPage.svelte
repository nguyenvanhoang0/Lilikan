<!-- Studio (phiếu P-B10): đầu trang, menu ⋯ (sao chép, xuất, bản thảo) và hộp xác nhận đóng quanh khung viết
     `DocPane`, nơi mở Doc và giữ phiên viết. Đầu trang là tên Chương hoặc Bản thảo, đổi tại chỗ (P-B57); bản thảo
     chưa đặt tên thì hiện mờ chữ đầu của bài. Nút quay lại về đúng nơi đã mở Doc (P-B59). -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { newOpId, type WritingCommands } from "../lib/bridge/commands";
  import type { SearchOpenTarget, TargetResult } from "../lib/bridge/search";
  import { destroyWindow } from "../lib/bridge/runtime";
  import type { DraftRef } from "../lib/features/library/draft-moves";
  import { draftStandIn } from "../lib/features/library/draft-text";
  import {
    asAppError,
    backupError,
  } from "../lib/features/settings/backup-text";
  import { t } from "../lib/i18n/translate";
  import type { AppError } from "../lib/types/gen/AppError";
  import type { ChapterId } from "../lib/types/gen/ChapterId";
  import type { DocTarget } from "../lib/types/gen/DocTarget";
  import type { LibDocPlaceGetRes } from "../lib/types/gen/LibDocPlaceGetRes";
  import type { OpId } from "../lib/types/gen/OpId";
  import { PARAMS } from "../lib/types/gen/params";
  import type { StoryId } from "../lib/types/gen/StoryId";
  import type { VaultChapterMarkdownGetRes } from "../lib/types/gen/VaultChapterMarkdownGetRes";
  import type { VaultJobStatusRes } from "../lib/types/gen/VaultJobStatusRes";
  import BackgroundJob from "../lib/ui/basic/BackgroundJob.svelte";
  import Button from "../lib/ui/basic/Button.svelte";
  import EditableTitle from "../lib/ui/basic/EditableTitle.svelte";
  import Dialog from "../lib/ui/overlay/Dialog.svelte";
  import { tabbables } from "../lib/ui/overlay/keyboard";
  import type { MenuItem } from "../lib/ui/overlay/menu";
  import MenuButton from "../lib/ui/overlay/MenuButton.svelte";
  import {
    cancelWindowClose,
    discardAndClose,
    type StartupResume,
  } from "../lib/workspace/writing-session";
  import type { IncidentNotice } from "../lib/workspace/incident";
  import type { DocPaneApi } from "./doc-pane";
  import DocPane from "./DocPane.svelte";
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

  let pane = $state<DocPaneApi>();
  let backLink = $state<HTMLAnchorElement>();
  // Hộp xác nhận đóng cửa sổ và bỏ phần chưa lưu (17 §5.2, bất biến 2).
  let confirmClose = $state(false);
  // Đoạn mô tả trong hộp xác nhận đóng; dùng để tìm lại hộp khi đưa focus về (P-B13).
  let closeDescription = $state<HTMLParagraphElement>();
  // Doc là Chương hay Bản thảo, và tên hiện hành: nguồn chung cho đầu trang, ô tìm và tên lúc xuất.
  let place = $state.raw<LibDocPlaceGetRes | null>(null);
  let placeError = $state.raw<AppError | null>(null);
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
  let alive = true;

  const opened = $derived(pane?.openedDoc() ?? null);
  const namesError = $derived(placeError ?? metaError);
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
    globalThis.addEventListener(WINDOW_ACTIVATION, focusCloseDialog);
    return () => {
      alive = false;
      globalThis.removeEventListener(WINDOW_ACTIVATION, focusCloseDialog);
    };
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
    const currentRevision = revisionId ?? pane?.revisionId();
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

  // Ctrl+F, Ctrl+H của Chương thay cho tìm trong trang của WebView2, dù focus đang ở đâu trong màn (P-B74).
  function findKeys(event: KeyboardEvent) {
    const key = event.key.toLowerCase();
    if (
      !event.ctrlKey ||
      event.shiftKey ||
      event.altKey ||
      (key !== "f" && key !== "h") ||
      !pane?.canFind()
    )
      return;
    event.preventDefault();
    if (globalThis.document.querySelector("dialog[open]") === null)
      void pane.find(key === "h");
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
    if (!pane || opened === null || copyBusy) return;
    copyBusy = true;
    copyError = null;
    copyNotice = pane.hasUnsaved() ? t("studio.copy.saving") : null;
    try {
      const saved = await pane.savedBody();
      if (!alive) return;
      if (saved === null) {
        copyNotice = null;
        return;
      }
      if (format === "markdown") {
        metaError = null;
        const seq = ++chapterMetaSeq;
        let res: VaultChapterMarkdownGetRes;
        try {
          res = await commands.vaultChapterMarkdownGet({
            context_id: target.context_id,
            doc_id: target.doc_id,
            revision_id: saved.revisionId,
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
        if (await writeClipboard(saved.plainText())) {
          copyNotice = t("studio.copy.plain_done");
        } else {
          copyNotice = null;
        }
      }
    } finally {
      copyBusy = false;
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
            : draftStandIn(pane?.openingLine() ?? "")}
          {readOnly}
          onsave={(opId: OpId, title: string) =>
            renameDoc(current, opId, title)}
        />
      </div>
    {/if}
    {#if opened !== null && opened.can_edit}
      <span class="status" role="status">
        {pane?.isUnsaved() ? t("studio.save.unsaved") : t("studio.save.saved")}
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

  <DocPane
    bind:this={pane}
    {commands}
    {target}
    {resume}
    {searchOpening}
    {notice}
    {namesError}
    findTarget={docTitle || t("studio.find.target")}
    focusFallback={backLink}
    {oneditable}
    {onopenmain}
    {onacknowledge}
    onretrynames={readNamesAgain}
    onopened={(revisionId: string) => {
      void loadPlace();
      void loadChapterMeta(revisionId);
    }}
    onedited={() => (copyNotice = null)}
    oncloseblocked={() => {
      if (confirmClose) focusCloseDialog();
      else confirmClose = true;
    }}
  />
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
