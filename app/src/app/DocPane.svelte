<!-- Khung viết của một Doc (tách từ `StudioPage`, phiếu P-B95): mở Doc bằng `DocEditor`, đặt lại vị trí Viết tiếp,
     nối vòng tự lưu qua `WritingSession`. Đổi Chương, rời trang và đóng cửa sổ đi qua cổng kết phiên của
     `WritingSession` (17 §5.2), cổng khóa và mở lại vùng viết. Tải lại trang không chờ được: chỉ gửi lượt chốt. Mở
     từ điểm của không gian lúc khởi động thì đối chiếu kết quả SD-02 và báo mốc `resume_editable`. -->
<script lang="ts">
  import {
    getText,
    getTextSerializersFromSchema,
    type Editor,
  } from "@tiptap/core";
  import { onMount, untrack } from "svelte";
  import type { WritingCommands } from "../lib/bridge/commands";
  import type { SearchOpenTarget, TargetResult } from "../lib/bridge/search";
  import { onPageHide, pageLanguage } from "../lib/bridge/runtime";
  import type { EditMark } from "../lib/editor/activity-marks";
  import DocEditor from "../lib/editor/DocEditor.svelte";
  import FindBar from "../lib/editor/FindBar.svelte";
  import FormatBar from "../lib/editor/FormatBar.svelte";
  import type {
    DocContent,
    DocEditor as DocEditorApi,
  } from "../lib/editor/create-editor";
  import { firstLine } from "../lib/features/library/draft-text";
  import LoadError from "../lib/features/library/LoadError.svelte";
  import { asAppError } from "../lib/features/settings/backup-text";
  import { t } from "../lib/i18n/translate";
  import type { AppError } from "../lib/types/gen/AppError";
  import { ERROR_RETRY } from "../lib/types/gen/codes";
  import type { DocTarget } from "../lib/types/gen/DocTarget";
  import type { EdDocOpenRes } from "../lib/types/gen/EdDocOpenRes";
  import Button from "../lib/ui/basic/Button.svelte";
  import ErrorState from "../lib/ui/basic/ErrorState.svelte";
  import LoadingState from "../lib/ui/basic/LoadingState.svelte";
  import {
    asCaret,
    caretOf,
    placeCaret,
    type CaretPlacement,
  } from "../lib/workspace/caret";
  import { markReady } from "../lib/workspace/diagnostics";
  import type { IncidentNotice } from "../lib/workspace/incident";
  import {
    isWindowClosing,
    MAIN_PANE_ID,
    resumeResult,
    startWriting,
    WORKSPACE_KEY,
    type StartupResume,
    type WritingSession,
  } from "../lib/workspace/writing-session";
  import type { SavedBody } from "./doc-pane";
  import IncidentBanner from "./IncidentBanner.svelte";
  import IncidentOpening from "./IncidentOpening.svelte";

  interface Props {
    commands: WritingCommands;
    target: DocTarget;
    // Điểm của không gian khi mở từ Viết tiếp lúc khởi động, cùng đích với `target`.
    resume: StartupResume | null;
    searchOpening: SearchOpenTarget | null;
    notice: IncidentNotice | null;
    // Lỗi đọc tên và số liệu của Doc, do nơi dùng đọc.
    namesError: AppError | null;
    // Tên Doc trong ô tìm.
    findTarget: string;
    // Nơi nhận tiêu điểm khi vùng viết không nhận được.
    focusFallback: HTMLElement | undefined;
    oneditable?: () => void;
    onopenmain: () => Promise<TargetResult["status"] | undefined>;
    onacknowledge: () => void;
    onretrynames: () => void;
    onopened: (revisionId: string) => void;
    onedited: () => void;
    // Đóng cửa sổ khi lưu vẫn lỗi: nơi dùng hỏi tác giả, gọi lại thì đưa tiêu điểm về hộp hỏi.
    oncloseblocked: () => void;
  }

  let {
    commands,
    target,
    resume,
    searchOpening,
    notice,
    namesError,
    findTarget,
    focusFallback,
    oneditable,
    onopenmain,
    onacknowledge,
    onretrynames,
    onopened,
    onedited,
    oncloseblocked,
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
  // Chữ đầu của bài đang soạn, đứng thay tên bản thảo còn trống.
  let opening = $state("");
  let session: WritingSession | null = null;
  let prepared = false;
  let alive = true;
  // Giữ bản nội dung đã lưu theo revision để sao chép thuần khớp đúng revision vừa chốt.
  let latestSaved: { revisionId: string; content: DocContent } | null = null;
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Chỉ đọc lúc sao chép, không vẽ theo.
  const savedByRev = new Map<string, DocContent>();
  // Đang chờ lượt lưu của lệnh sao chép: chưa bỏ bản cũ.
  let holdingSaved = false;
  // Ngôn ngữ Doc chưa có trong `EdDocOpenRes`; tạm dùng ngôn ngữ giao diện (câu hỏi ở Bàn giao P-B10).
  const lang = pageLanguage();

  export function openedDoc(): EdDocOpenRes | null {
    return opened;
  }

  export function openingLine(): string {
    return opening;
  }

  export function isUnsaved(): boolean {
    return unsaved;
  }

  // Đọc thẳng từ phiên, không qua trạng thái hiện trên màn.
  export function hasUnsaved(): boolean {
    return session?.hasUnsaved ?? false;
  }

  // Revision bền sau cùng của Doc.
  export function revisionId(): string | undefined {
    return session?.revisionId ?? opened?.revision_id;
  }

  export function canFind(): boolean {
    return findBar !== undefined;
  }

  export function find(withReplace: boolean): Promise<void> {
    return findBar?.show(withReplace) ?? Promise.resolve();
  }

  // Lưu phần đang sửa rồi trả đúng bản vừa chốt (P-B51). `null`: lưu lỗi, lỗi hiện ở khung.
  export async function savedBody(): Promise<SavedBody | null> {
    const instance = editor?.docEditor();
    if (!opened || !instance) return null;
    holdingSaved = true;
    try {
      const saved = session ? await session.flush() : opened.revision_id;
      const content =
        savedByRev.get(saved) ??
        (latestSaved?.revisionId === saved
          ? latestSaved.content
          : (opened.content as DocContent));
      return {
        revisionId: saved,
        plainText: () => plainTextOf(instance.editor, content),
      };
    } catch (reason) {
      if (alive) saveError = asAppError(reason);
      return null;
    } finally {
      holdingSaved = false;
      dropOldSaved();
    }
  }

  function dropOldSaved() {
    const current = session?.revisionId;
    if (current === undefined || holdingSaved) return;
    for (const revision of savedByRev.keys()) {
      if (revision !== current) savedByRev.delete(revision);
    }
  }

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
        opening = firstLine(res.content);
        onopened(res.revision_id);
      },
      (received: unknown) => {
        if (!alive) return;
        error = received;
        current.resume?.measure.settle("open_failed", false);
      },
    );
    const leave = () => void session?.end();
    const stopWatching = onPageHide(leave);
    return () => {
      alive = false;
      stopWatching();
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
          oncloseblocked();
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
            dropOldSaved();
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
    opening = firstLine(content);
    unsaved = true;
    onedited();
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
</script>

{#if error !== null}
  <LoadError {error} {focusFallback} />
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
        else focusFallback?.focus();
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
  {#if namesError !== null}
    <ErrorState error={namesError} onretry={onretrynames} />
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
      target={findTarget}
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

<style>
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
</style>
