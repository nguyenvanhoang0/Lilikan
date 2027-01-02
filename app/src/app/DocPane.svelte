<!-- Khung viết của một Doc (tách từ `StudioPage`, phiếu P-B95): mở Doc bằng `DocEditor`, đặt lại vị trí Viết tiếp,
     nối vòng tự lưu qua `WritingSession`. Quyền sửa do `EditHandover` trao qua `EditPane`; khung không giữ quyền tự mở
     chỉ đọc khi được thấy lần đầu. Đổi Chương, rời trang và đóng cửa sổ đi qua cổng kết phiên của
     `WritingSession` (17 §5.2), cổng khóa và mở lại vùng viết. Tải lại trang không chờ được: chỉ gửi lượt chốt. Mở
     từ điểm của không gian lúc khởi động thì đối chiếu kết quả SD-02 và báo mốc `resume_editable`. -->
<script lang="ts">
  import type { Editor } from "@tiptap/core";
  import { flushSync, onMount, tick, untrack } from "svelte";
  import { newOpId, type WritingCommands } from "../lib/bridge/commands";
  import type { SearchOpenTarget, TargetResult } from "../lib/bridge/search";
  import { onPageHide, pageLanguage } from "../lib/bridge/runtime";
  import type { EditMark } from "../lib/editor/activity-marks";
  import { caretAfterEdits } from "../lib/editor/caret-after-edits";
  import DocEditor from "../lib/editor/DocEditor.svelte";
  import FindBar from "../lib/editor/FindBar.svelte";
  import WritingSpotLine from "../lib/editor/WritingSpotLine.svelte";
  import { readDoc } from "../lib/editor/foreign-content";
  import type { SelectionCommand } from "../lib/editor/selection";
  import SelectionLayer from "../lib/editor/SelectionLayer.svelte";
  import type {
    DocContent,
    DocEditor as DocEditorApi,
  } from "../lib/editor/create-editor";
  import { firstLine } from "../lib/features/library/draft-text";
  import DamagedChapter from "./DamagedChapter.svelte";
  import LoadError from "../lib/features/library/LoadError.svelte";
  import SceneLayer from "../lib/features/scene-forms/SceneLayer.svelte";
  import { contentParagraphs } from "../lib/features/scene-forms/scenes";
  import PaperHead from "../lib/features/studio-tabs/PaperHead.svelte";
  import { asAppError } from "../lib/features/settings/backup-text";
  import type { ReadingPlace } from "../lib/features/studio-tabs/saved-layout";
  import { keepReadingPlace } from "../lib/features/tool-rail/reading-place";
  import { t } from "../lib/i18n/translate";
  import { showToast } from "../lib/shell/toast";
  import type { AppError } from "../lib/types/gen/AppError";
  import { ERROR_RETRY } from "../lib/types/gen/codes";
  import type { DocTarget } from "../lib/types/gen/DocTarget";
  import type { EdDocOpenRes } from "../lib/types/gen/EdDocOpenRes";
  import type { LibDocPlaceGetRes } from "../lib/types/gen/LibDocPlaceGetRes";
  import type { WikiChangedText } from "../lib/types/gen/WikiChangedText";
  import Button from "../lib/ui/basic/Button.svelte";
  import ErrorState from "../lib/ui/basic/ErrorState.svelte";
  import LoadingState from "../lib/ui/basic/LoadingState.svelte";
  import {
    asCaret,
    caretOf,
    centerCaretLine,
    placeCaret,
    type Caret,
    type CaretPlacement,
  } from "../lib/workspace/caret";
  import { takeCaretAtEnd } from "../lib/workspace/caret-request";
  import { followReading } from "../lib/workspace/frame-reading";
  import { TIMED_OUT, withDeadline } from "../lib/workspace/autosave";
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
  import type { QuoteStyle } from "../lib/editor/auto-pair";
  import { docCounts } from "./doc-counts";
  import type {
    DocCounts,
    DocPaneApi,
    SavedBody,
    WritingPoint,
  } from "./doc-pane";
  import { textOf } from "./doc-text";
  import DocTitle from "./DocTitle.svelte";
  import IncidentBanner from "./IncidentBanner.svelte";
  import IncidentOpening from "./IncidentOpening.svelte";

  interface Props {
    commands: WritingCommands;
    frameId: string;
    target: DocTarget;
    // Khung đang giữ quyền sửa của cửa sổ.
    owner: boolean;
    // Bộ chuyển quyền sẽ mở Doc cho khung này: khung không tự mở chỉ đọc.
    claimed: boolean;
    // Cả kho chỉ đọc: trang đã có dải báo chung.
    vaultReadOnly: boolean;
    // Khung đang thấy trên màn.
    shown: boolean;
    register: (frameId: string, pane: DocPaneApi) => () => void;
    // Chỗ đang đọc theo ID khung (phiếu P-E68).
    readingOf: (frameId: string) => ReadingPlace | null;
    onreading: (frameId: string, place: ReadingPlace | null) => void;
    // Điểm của không gian khi mở từ Viết tiếp lúc khởi động, cùng đích với `target`.
    resume: StartupResume | null;
    searchOpening: SearchOpenTarget | null;
    // Kết quả nằm ở chính Chương đang viết: có lối về con trỏ cũ.
    returnable: boolean;
    notice: IncidentNotice | null;
    // Lỗi đọc tên và số liệu của Doc, do nơi dùng đọc.
    namesError: AppError | null;
    // Dòng nhỏ và tên bài ở đầu giấy; `null` khi chưa đọc được.
    head: { kicker: string; title: string; standIn: boolean } | null;
    // Khung Chính đổi tên bài ngay trên giấy (phiếu P-F63); `null` thì tên là chữ thường.
    naming: {
      place: LibDocPlaceGetRes;
      onrenamed: (target: DocTarget, place: LibDocPlaceGetRes) => void;
    } | null;
    // Kiểu ngoặc kép của Truyện chứa Doc (phiếu P-G69); vắng thì theo máy.
    quoteStyle?: QuoteStyle;
    // Tên Doc trong ô tìm.
    findTarget: string;
    // Nơi nhận tiêu điểm khi vùng viết không nhận được.
    focusFallback: HTMLElement | undefined;
    oneditable?: () => void;
    onopenmain: () => Promise<TargetResult["status"] | undefined>;
    onacknowledge: () => void;
    // Bài này thuộc một Truyện: tìm câu ở thanh tìm trong cả Truyện.
    onsearchstory?: (query: string) => void;
    onretrynames: () => void;
    // Xin lại quyền sửa cho khung này.
    onretryedit: () => void;
    // Điểm Viết tiếp lúc khởi động đã dùng: dựng lại khung thì không dùng nữa.
    onresumed: () => void;
    onopened: () => void;
    onedited: () => void;
    // Một lượt lưu bền vừa tạo revision mới; lưu lỗi hay lưu không đổi nội dung thì không gọi (phiếu P-E81).
    onsavededit: () => void;
    // Đóng cửa sổ khi lưu vẫn lỗi: nơi dùng hỏi tác giả, gọi lại thì đưa tiêu điểm về hộp hỏi.
    oncloseblocked: () => void;
    // Đang Tập trung: dòng nguyên nhân lỗi lưu có thêm «Thử lại» (P-E87).
    focusing: boolean;
  }

  let {
    commands,
    frameId,
    target,
    owner,
    claimed,
    vaultReadOnly,
    shown,
    register,
    readingOf,
    onreading,
    resume,
    searchOpening,
    returnable,
    notice,
    namesError,
    head,
    naming,
    quoteStyle,
    findTarget,
    focusFallback,
    oneditable,
    onopenmain,
    onacknowledge,
    onsearchstory,
    onretrynames,
    onretryedit,
    onresumed,
    onopened,
    onedited,
    onsavededit,
    oncloseblocked,
    focusing,
  }: Props = $props();

  let editor = $state<{ docEditor(): DocEditorApi | null }>();
  let tools = $state<HTMLDivElement>();
  let title = $state<{ edit(): void }>();
  let findBar = $state<{
    show(withReplace: boolean): Promise<void>;
    dismiss(): void;
    text(): string;
  }>();
  let selectionLayer = $state<{ dismiss(): boolean }>();
  let finding = $state(false);
  // Sang tab khác thì thôi nhớ chỗ trước lúc tìm (phiếu P-F39, ca 13).
  $effect(() => {
    if (!shown) untrack(() => shownDocEditor?.spot.forget());
  });
  let sceneCommand = $state.raw<SelectionCommand | null>(null);
  let opened = $state<EdDocOpenRes | null>(null);
  let error = $state<unknown>(null);
  // Xin quyền sửa lỗi khi bài đang đọc được: bài còn trên màn, lỗi hiện phía trên.
  let claimError = $state<unknown>(null);
  // `error` là của lượt xin quyền sửa, không phải lượt đọc.
  let claimFailed = false;
  // Đã xin quyền sửa mà lõi không cho (kho chỉ đọc).
  let denied = $state(false);
  // Tăng khi nội dung phải dựng lại từ một revision khác.
  let generation = $state(0);
  let unsaved = $state(false);
  let saveError = $state<AppError | null>(null);
  // Giờ bắt đầu chuỗi lỗi khi vòng lưu còn tự thử lại.
  let retryingSince = $state<number | null>(null);
  let causeHeight = $state(0);
  let counts = $state.raw<DocCounts | null>(null);
  let savedAt = $state<number | null>(null);
  // Có lượt lưu đang chờ. Lượt mất phản hồi không bao giờ xong, nên kết quả của vòng lưu cũng tắt cờ này.
  let saving = $state(false);
  let openingMain = $state(false);
  let openMainError = $state<unknown>(null);
  let openMainUnavailable = $state(false);
  // Chữ đầu của bài đang soạn, đứng thay tên bản thảo còn trống.
  let opening = $state("");
  // ID đoạn của bản đã lưu sau cùng; đổi khi lượt lưu có thêm, bớt đoạn.
  let savedParagraphs = $state("");
  let root = $state<HTMLElement>();
  let session: WritingSession | null = null;
  let prepared = false;
  let alive = true;
  // Giữ bản nội dung đã lưu theo revision để sao chép thuần khớp đúng revision vừa chốt.
  let latestSaved: { revisionId: string; content: DocContent } | null = null;
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Chỉ đọc lúc sao chép, không vẽ theo.
  const savedByRev = new Map<string, DocContent>();
  // Đang chờ lượt lưu của lệnh sao chép: chưa bỏ bản cũ.
  let holdingSaved = false;
  // Ngôn ngữ của chính bài, không phải của giao diện: bản dịch tiếng Anh đếm và tìm từ lặp theo tiếng Anh (P-F79).
  const lang = $derived(opened?.language_tag ?? pageLanguage());

  // Điểm khởi động chỉ dùng cho lượt mở đầu của khung.
  const startup = untrack(() => resume);
  let startupPlaced = false;
  // Lượt nhận quyền kế tiếp mở bản đang viết, đặt con trỏ này (P-E25). Giữ tới khi mở được, để Thử lại vẫn đúng bản.
  let toWorking: {
    readonly caret: Caret | null;
    readonly fromPoint?: boolean;
  } | null = null;
  // Chỗ đang viết ở khung cũ, khi bài vừa sang ngữ cảnh khác và khung dựng lại (P-F89).
  let continued: WritingPoint | null = null;
  // Bản trên màn không phải bản đang viết, nên khung không nhận quyền sửa.
  let behind = $state(false);
  // Con trỏ cho lượt mở không kèm điểm Viết tiếp.
  let keptCaret: Caret | null = null;
  // Dòng vừa được đặt vào giữa khi đầu giấy chưa hiện; không vẽ theo.
  let centered: { position: number; top: number } | null = null;
  // Kết quả Tìm kiếm mà khung đang hiện; đối tượng mới là lượt mở mới.
  let shownSearch: SearchOpenTarget | null = null;
  // Lượt đọc sau cùng; kết quả của lượt cũ thì bỏ.
  let readSeq = 0;

  function keepSaved(revision: string, content: DocContent) {
    latestSaved = { revisionId: revision, content };
    savedParagraphs = contentParagraphs(content).join();
  }

  const shownDocEditor = $derived(editor?.docEditor() ?? null);
  const shownEditor = $derived(shownDocEditor?.editor ?? null);

  // Mở, kéo cột công cụ hay đổi bố cục làm chữ xuống dòng lại: giữ chỗ đang đọc. Trình duyệt cùng neo thì bị dời
  // hai lần.
  $effect(() => {
    const area = root?.closest<HTMLElement>("[data-frame-body]");
    if (!area || !shownEditor || !shown) return;
    area.style.overflowAnchor = "none";
    return keepReadingPlace(area, shownEditor);
  });

  // Khoảng trống dưới dòng cuối, một phần ba khung (A1.2 #54): đệm của vùng viết và lề cuộn dùng chung một số.
  let endRoom = $state(0);
  $effect(() => {
    const area = root?.closest<HTMLElement>("[data-frame-body]");
    if (!area) return;
    const measure = () => (endRoom = Math.round(area.clientHeight / 3));
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(area);
    return () => observer.disconnect();
  });

  // Khung chỉ đọc mở lại đúng đoạn đang đọc; khung đang sửa, điểm Viết tiếp và kết quả Tìm kiếm có chỗ riêng của nó.
  let returnsToReading = $state(false);
  $effect(() => {
    const area = root?.closest<HTMLElement>("[data-frame-body]");
    if (!area || !shownEditor || !shown) return;
    const start = returnsToReading ? untrack(() => readingOf(frameId)) : null;
    return followReading(area, shownEditor, start, (place) =>
      onreading(frameId, place),
    );
  });

  const frameBody = () => root?.closest<HTMLElement>("[data-frame-body]");

  // Đầu giấy hiện khi đọc xong tên và đẩy chữ xuống: đặt lại dòng đang viết vào giữa, trừ khi tác giả đã cuộn hay dời
  // con trỏ.
  $effect(() => {
    if (head === null || centered === null) return;
    const { position, top } = centered;
    centered = null;
    const tiptap = untrack(() => shownEditor);
    if (
      tiptap?.state.selection.head === position &&
      frameBody()?.scrollTop === top
    )
      centerCaretLine(tiptap.view);
  });

  async function save(): Promise<string> {
    await settle();
    if (session === null) throw new Error("No writing session");
    return session.flush();
  }

  // Revision bền sau cùng của Doc.
  function revisionId(): string | undefined {
    return session?.revisionId ?? opened?.revision_id;
  }

  // Lưu phần đang sửa rồi trả đúng bản vừa chốt (P-B51). `null`: lưu lỗi, lỗi hiện ở khung.
  async function savedBody(): Promise<SavedBody | null> {
    const instance = editor?.docEditor();
    if (!opened || !instance) return null;
    holdingSaved = true;
    try {
      const saved =
        owner && session
          ? await session.flush()
          : (revisionId() ?? opened.revision_id);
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
      saveFailed(asAppError(reason));
      return null;
    } finally {
      holdingSaved = false;
      dropOldSaved();
    }
  }

  // Chữ đã tự lưu hết thì lượt chốt phiên không gửi gì, nên bản đó chưa có mốc. Nội dung y như bản đã lưu: lõi chỉ
  // thêm mốc, không thêm revision.
  async function markSaved(): Promise<void> {
    const expected_rev = revisionId();
    const content =
      latestSaved?.revisionId === expected_rev ? latestSaved?.content : null;
    if (expected_rev === undefined || !content) return;
    if (editor?.docEditor()?.isForeign()) return;
    const res = await withDeadline(
      commands.edDocSave({
        op_id: newOpId(),
        ...target,
        pane_id: MAIN_PANE_ID,
        expected_rev,
        save_kind: "session_end",
        content,
      }),
    );
    if (res !== TIMED_OUT) return;
    // eslint-disable-next-line @typescript-eslint/only-throw-error -- Đi chung nhánh lỗi với AppError của lõi.
    throw {
      code: "op.timeout",
      retry: ERROR_RETRY["op.timeout"],
      fields: null,
      detail: null,
    } satisfies AppError;
  }

  function searchText(): string {
    const typed = findBar?.text() ?? "";
    const tiptap = shownEditor;
    if (typed !== "" || !tiptap) return typed;
    const { selection } = tiptap.state;
    const { from, to } = selection;
    return selection.$from.sameParent(selection.$to) &&
      selection.$from.parent.isTextblock
      ? tiptap.state.doc.textBetween(from, to, " ", " ").trim()
      : "";
  }

  async function screenText(): Promise<string | null> {
    await settle();
    const tiptap = editor?.docEditor()?.editor;
    return opened && tiptap ? textOf(tiptap.state.doc) : null;
  }

  function saveFailed(error: AppError) {
    if (!alive) return;
    const failure = session?.saveFailure;
    saveError = error;
    retryingSince = failure?.retrying ? failure.since : null;
  }

  function dropOldSaved() {
    const current = session?.revisionId;
    if (current === undefined || holdingSaved) return;
    for (const revision of savedByRev.keys()) {
      if (revision !== current) savedByRev.delete(revision);
    }
  }

  async function saveAgain(): Promise<void> {
    try {
      await session?.retry();
    } catch (reason) {
      saveFailed(asAppError(reason));
    }
  }

  // Lưu được thì nút «Thử lại» biến mất cùng focus: về vùng viết, không cuộn khỏi chỗ đang đọc.
  async function retryFromCause(): Promise<void> {
    await saveAgain();
    await tick();
    if (globalThis.document.activeElement === globalThis.document.body)
      shownEditor?.commands.focus(undefined, { scrollIntoView: false });
  }

  onMount(() => {
    alive = true;
    const leave = () => void session?.end();
    const stopWatching = onPageHide(leave);
    const unregister = register(frameId, {
      settle,
      open: claim,
      start(res) {
        readSeq += 1;
        denied = !res.can_edit && !behind;
        show(res);
      },
      fail(received) {
        if (opened === null) {
          error = received;
          claimFailed = true;
        } else claimError = received;
        startup?.measure.settle("open_failed", false);
      },
      openedDoc: () => opened,
      openingLine: () => opening,
      counts: () => counts,
      // Còn tự thử lại thì giữ câu lỗi trong lúc gửi, để câu không nhấp nháy mỗi lượt (P-E93).
      saveState: () =>
        saving && retryingSince === null
          ? "saving"
          : saveError !== null
            ? "error"
            : unsaved
              ? "editing"
              : "saved",
      savedAt: () => savedAt,
      saveError: () => saveError,
      retryingSince: () => retryingSince,
      saveAgain,
      hasUnsaved: () => session?.hasUnsaved ?? false,
      revisionId,
      formatEditor: () =>
        owner && shown && opened?.can_edit
          ? (editor?.docEditor() ?? null)
          : null,
      isShown: () => shown,
      isForeign: () => shownDocEditor?.isForeign() ?? false,
      editor: () => shownEditor,
      save,
      coveredTop,
      closeTopLayer() {
        if (selectionLayer?.dismiss()) return true;
        if (!finding) return false;
        findBar?.dismiss();
        return true;
      },
      canFind: () => findBar !== undefined,
      find: (withReplace) => findBar?.show(withReplace) ?? Promise.resolve(),
      searchText,
      savedBody,
      caret: currentCaret,
      markSaved,
      textReplaced,
      openWorkingNext: () => (toWorking = { caret: currentCaret() }),
      writingPoint: () =>
        opened?.can_edit
          ? { versionId: opened.version_id, caret: currentCaret() }
          : null,
      continueAt: (point) => (continued = point),
      openResumeNext: () =>
        (toWorking = { caret: currentCaret(), fromPoint: true }),
      isBehind: () => behind,
      screenText,
      rename: () => title?.edit(),
    });
    return () => {
      alive = false;
      unregister();
      stopWatching();
      void startup?.measure.send();
      leave();
    };
  });

  // Chốt từ đang ghép (Telex, VNI) và chờ trình soạn báo nội dung, để lượt lưu có cả từ đó (MHT-12).
  async function settle(): Promise<void> {
    const instance = editor?.docEditor();
    if (instance?.editor.view.composing) instance.editor.commands.blur();
    await new Promise((resolve) => globalThis.setTimeout(resolve, 0));
  }

  // Đổi con trỏ trên chữ cũ, trước khi trình soạn dựng lại với bản mới. Khung chỉ đọc không qua lượt nhận quyền nên tự
  // đọc lại ở đúng đoạn đang đọc.
  function textReplaced(edits: readonly WikiChangedText[]): void {
    const caret = currentCaret();
    if (owner) {
      const block = shownEditor?.state.selection.$head.parent;
      const text = block?.textBetween(0, block.content.size, "", "\n") ?? "";
      toWorking = { caret: caret && caretAfterEdits(caret, text, edits) };
    } else if (opened !== null && searchOpening?.snapshot === undefined) {
      toWorking = { caret };
      void readOnlyOpen();
    }
  }

  function currentCaret(): Caret | null {
    const tiptap = editor?.docEditor()?.editor;
    return tiptap && !tiptap.isDestroyed ? caretOf(tiptap) : null;
  }

  // Nhận quyền sửa. Có khóa không gian thì lõi trả bản chính, nên lượt mở sau khi ghi phiên bản, và lượt nhận lại
  // quyền trên bài vừa sửa, hỏi bản đang viết trước. Bản chính mà không phải bản đang viết thì chỉ đọc, để chữ gõ không
  // lặng lẽ vào bản tác giả không viết (phiếu P-F46, ca 12c).
  async function claim(): Promise<EdDocOpenRes> {
    behind = false;
    const shownVersion = opened?.can_edit
      ? opened.version_id
      : continued?.versionId;
    const arriving = searchOpening !== null && searchOpening !== shownSearch;
    if (!arriving && toWorking?.fromPoint) {
      const [point, working] = await Promise.all([
        read(true, WORKSPACE_KEY, true),
        read(false, null),
      ]);
      // Điểm Viết tiếp ở bản khác thì vẫn mở bản đang viết.
      return point.version_id === working.version_id ? point : read(true, null);
    }
    if (!arriving && (toWorking !== null || shownVersion !== undefined)) {
      const working = await read(true, null);
      if (toWorking !== null || working.version_id === shownVersion)
        return working;
    }
    if (vaultReadOnly || searchOpening?.snapshot) return read(true);
    const [res, working] = await Promise.all([read(true), read(false, null)]);
    if (!res.can_edit || res.version_id === working.version_id) return res;
    behind = true;
    return { ...res, can_edit: false };
  }

  // Khung chỉ đọc mở với ID riêng, nên không nhận quyền và không đổi điểm Viết tiếp dự phòng (Bất biến 4).
  function read(
    claim: boolean,
    workspace_key: string | null = WORKSPACE_KEY,
    // Về điểm Viết tiếp của Doc khi tác giả chọn bản đang viết, không phải lúc khởi động.
    toPoint = false,
  ): Promise<EdDocOpenRes> {
    const snapshot = searchOpening?.snapshot;
    if (snapshot) return Promise.resolve(snapshot);
    return commands.edDocOpen({
      pane_id: claim ? MAIN_PANE_ID : frameId,
      is_main_pane: claim,
      workspace_key,
      continue_writing:
        toPoint || (claim && startup !== null && !startupPlaced),
      ...target,
    });
  }

  async function readOnlyOpen() {
    const seq = ++readSeq;
    try {
      const res = await read(false);
      if (alive && seq === readSeq) show({ ...res, can_edit: false });
    } catch (received) {
      if (!alive || seq !== readSeq) return;
      error = received;
      claimFailed = false;
    }
  }

  // Nút «Thử lại» mất cùng lỗi, kéo tiêu điểm của người dùng bàn phím theo; xong lượt mở thì trả vào khung.
  let refocus = false;

  // Làm lại đúng việc vừa lỗi: xin quyền sửa, hoặc chỉ đọc lại.
  function openAgain() {
    refocus = root?.contains(root.ownerDocument.activeElement) ?? false;
    if (claimFailed) onretryedit();
    else error = null;
  }

  $effect(() => {
    if ((opened === null && error === null) || !refocus) return;
    refocus = false;
    void tick().then(() => {
      const active = root?.ownerDocument.activeElement;
      // Tác giả đã sang chỗ khác trong lúc chờ thì thôi.
      if (!root || (active && active !== root.ownerDocument.body)) return;
      (
        root.querySelector<HTMLElement>(
          '.ProseMirror[contenteditable="true"]',
        ) ?? root.closest<HTMLElement>("[data-frame-body]")
      )?.focus({ preventScroll: true });
    });
  });

  $effect(() => {
    // Rời kết quả đang hiện mốc cũ cũng phải đọc lại: chữ cũ không được đứng đó mà thiếu dòng báo.
    const stale =
      searchOpening === null
        ? Boolean(shownSearch?.snapshot)
        : searchOpening !== shownSearch;
    if (!shown || claimed || error !== null || (opened !== null && !stale))
      return;
    untrack(() => void readOnlyOpen());
  });

  function show(res: EdDocOpenRes) {
    if (!alive) return;
    const search = searchOpening !== shownSearch ? searchOpening : null;
    shownSearch = searchOpening;
    error = null;
    claimError = null;
    if (search && search.revision !== res.revision_id) {
      invalidSearchPosition("Revision changed before Studio opened");
      return;
    }
    const instance = editor?.docEditor();
    keptCaret = toWorking
      ? toWorking.caret
      : (continued?.caret ?? currentCaret());
    // Hai bản cùng chữ thì con trỏ trên màn vẫn là của bản kia: dựng lại để đặt đúng điểm.
    const fromPoint = toWorking?.fromPoint === true;
    toWorking = null;
    continued = null;
    // Nhận lại quyền trên đúng bài đang hiện, kể cả khi bài vừa chép sang phiên bản mới: giữ trình soạn để còn hoàn
    // tác, con trỏ và vị trí cuộn.
    if (
      instance &&
      prepared &&
      !search &&
      !fromPoint &&
      (revisionId() === res.revision_id ||
        showsContent(instance.editor, res.content as DocContent))
    ) {
      if (revisionId() !== res.revision_id) {
        savedByRev.clear();
        savedByRev.set(res.revision_id, res.content as DocContent);
        keepSaved(res.revision_id, res.content as DocContent);
      }
      opened = res;
      attach(instance.editor, res);
    } else {
      opened = res;
      opening = firstLine(res.content);
      prepared = false;
      session = null;
      savedByRev.clear();
      generation += 1;
      // Dựng trình soạn và phiên viết ngay, để lúc quyền đổi xong thì phiên đã có.
      flushSync();
    }
    onopened();
  }

  // Nội dung lạ chỉ hiện bản dựng để đọc, nên không bao giờ «đang hiện đúng».
  const showsContent = (tiptap: Editor, content: DocContent) => {
    const { doc, foreign } = readDoc(tiptap.schema, content);
    return !foreign && doc.eq(tiptap.state.doc);
  };

  // Editor đã dựng với nội dung vừa mở: quyền sửa, vị trí, rồi mới nhận chữ gõ.
  $effect(() => {
    const instance = editor?.docEditor();
    const res = opened;
    if (!instance || res === null || prepared) return;
    if (instance.editor.isDestroyed) return;
    prepared = true;
    untrack(() => {
      if (!instance.isForeign()) {
        prepare(instance.editor, res);
        return;
      }
      // Bài của bản app mới hơn: mọi nơi hỏi quyền sửa đều nhận là chỉ đọc, kể cả khi lõi đã cho sửa (P-F07).
      const readOnly = { ...res, can_edit: false };
      opened = readOnly;
      prepare(instance.editor, readOnly);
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
      placeCaret(
        tiptap,
        { paragraph_id: id, offset: position.offset_utf16 },
        "middle",
      ) === "exact" &&
      markMatch(tiptap, opening)
    );
  }

  // Khung chỉ đọc không có con trỏ nháy, nên chỗ khớp phải được tô.
  function markMatch(tiptap: Editor, { hit }: SearchOpenTarget): true {
    const { selection } = tiptap.state;
    const { from } = selection;
    const [start, end] = hit.match_utf16 ?? [0, 0];
    const to = Math.min(from + end - start, selection.$from.end());
    if (to > from) editor?.docEditor()?.find.mark({ from, to });
    return true;
  }

  const oldCaret = (res: EdDocOpenRes) =>
    res.resume === null ? keptCaret : asCaret(res.resume.caret);

  function prepare(tiptap: Editor, res: EdDocOpenRes) {
    keepSaved(res.revision_id, res.content as DocContent);
    savedByRev.set(res.revision_id, res.content as DocContent);
    // Bản dựng để đọc của nội dung lạ không giữ thứ tự nút của revision: mở ở đầu bài thay vì báo lỗi.
    const instance = editor?.docEditor();
    // Kết quả ở chính Chương đang viết: nhớ con trỏ cũ rồi mới tới đoạn khớp (phiếu P-F39, hàng 2).
    const before = returnable && res.can_edit ? oldCaret(res) : null;
    const origin =
      before && placeCaret(tiptap, before, "middle") !== "missing"
        ? instance?.spot.here()
        : undefined;
    if (
      searchOpening &&
      !placeSearchCaret(tiptap, searchOpening) &&
      instance?.isForeign() !== true
    ) {
      invalidSearchPosition("Search segment is missing in the opened revision");
      return;
    }
    const resuming = startupPlaced ? null : startup;
    // Lúc khởi động đặt theo điểm của không gian; mở thường dùng điểm của Doc do lõi trả kèm.
    // Khung phụ chỉ đọc không cuộn tới chỗ viết cũ.
    const middle = resuming !== null || (res.resume !== null && res.can_edit);
    const caret = resuming ? resuming.caret : oldCaret(res);
    const placement: CaretPlacement | null =
      searchOpening || caret === null
        ? null
        : placeCaret(tiptap, caret, middle ? "middle" : "nearest");
    if (head === null && (searchOpening || (placement && middle)))
      centered = {
        position: tiptap.state.selection.head,
        top: frameBody()?.scrollTop ?? 0,
      };
    tiptap.on("selectionUpdate", ({ transaction }) => {
      // Chỉ đổi vùng chọn, không đang soạn: báo phiên vị trí mới. Đang soạn thì không, vì từ đang soạn chưa giao
      // cho phiên (phiếu P-B18).
      if (!transaction.docChanged && !tiptap.view.composing) {
        session?.moveCaret(caretOf(tiptap));
      }
    });
    if (origin) instance?.spot.offerFrom(origin);
    counts = docCounts(tiptap);
    tiptap.on("transaction", ({ transaction }) => {
      if (transaction.docChanged || transaction.selectionSet)
        counts = docCounts(tiptap);
    });
    attach(tiptap, res);
    returnsToReading = !res.can_edit && !resuming && !searchOpening;
    if (resuming) {
      startupPlaced = true;
      onresumed();
      resuming.measure.settle(resumeResult(resuming, placement), res.can_edit);
      if (res.can_edit) markReady(commands, "resume_editable");
    }
    if (res.can_edit) oneditable?.();
  }

  // Bản thảo vừa tạo có sẵn chữ: viết tiếp từ sau chữ đó (phiếu P-F38).
  function placeCaretAtEnd(tiptap: Editor) {
    const last = tiptap.state.doc.lastChild;
    const id: unknown = last?.attrs.id;
    if (!last || typeof id !== "string") return;
    placeCaret(
      tiptap,
      { paragraph_id: id, offset: last.content.size },
      "middle",
    );
    if (head === null)
      centered = {
        position: tiptap.state.selection.head,
        top: frameBody()?.scrollTop ?? 0,
      };
  }

  // Theo quyền vừa nhận: dựng phiên viết, hoặc khóa vùng viết.
  function attach(tiptap: Editor, res: EdDocOpenRes) {
    // Cửa sổ đang đóng (bất biến 7): không mở phiên viết mới, vùng viết khóa.
    const writable = res.can_edit && !isWindowClosing();
    tiptap.setEditable(writable);
    if (writable) {
      returnsToReading = false;
      if (takeCaretAtEnd(target)) placeCaretAtEnd(tiptap);
      const sessionCommands: WritingCommands = {
        ...commands,
        async edDocSave(req) {
          saving = true;
          const result = await commands
            .edDocSave(req)
            .finally(() => (saving = false));
          if (!savedByRev.has(result.revision_id)) {
            savedByRev.set(result.revision_id, req.content as DocContent);
          }
          return result;
        },
      };
      let durable = res.revision_id;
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
          retryingSince = null;
          saving = false;
          savedAt = Date.now();
          unsaved = session?.hasUnsaved ?? false;
          const currentRev = session?.revisionId;
          if (currentRev !== undefined) {
            const content = savedByRev.get(currentRev);
            if (content !== undefined) keepSaved(currentRev, content);
            dropOldSaved();
            if (currentRev !== durable) onsavededit();
            durable = currentRev;
          }
        },
        onError: (received) => {
          saveFailed(received);
          saving = false;
          unsaved = session?.hasUnsaved ?? true;
        },
      });
      tiptap.commands.focus();
    }
  }

  // Phần mép trên khung bị dòng nguyên nhân và thanh tìm dính che, để vùng viết cuộn con trỏ ra dưới phần đó.
  const coveredTop = () =>
    (saveError === null ? 0 : causeHeight) +
    (tools?.querySelector<HTMLElement>(":scope > *")?.offsetHeight ?? 0);

  function changed(content: DocContent, marks: EditMark[]) {
    if (session === null) return;
    session.change(content, marks);
    opening = firstLine(content);
    unsaved = true;
    onedited();
    startup?.measure.useful();
  }

  function plainTextOf(tiptap: Editor, content: DocContent): string {
    return textOf(readDoc(tiptap.schema, content).doc);
  }
</script>

{#snippet nameField()}
  {#if naming !== null}
    <DocTitle
      bind:this={title}
      {commands}
      {target}
      place={naming.place}
      standIn={head?.title ?? ""}
      readOnly={vaultReadOnly}
      onrenamed={naming.onrenamed}
    />
  {/if}
{/snippet}

<div class="pane" bind:this={root}>
  {#if error !== null}
    <LoadError {error} {focusFallback} onretry={openAgain} />
    <DamagedChapter {error} title={findTarget} />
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
        resumedWriting={startup !== null}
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
    {#if !searchOpening?.snapshot && denied && !vaultReadOnly}
      <p class="notice">{t("studio.read_only")}</p>
    {/if}
    {#if claimError !== null}
      <ErrorState error={claimError} onretry={onretryedit} />
    {/if}
    {#if saveError !== null}
      <div class="cause" bind:offsetHeight={causeHeight} data-save-cause>
        <ErrorState
          error={saveError}
          onretry={focusing ? () => void retryFromCause() : undefined}
        />
      </div>
    {/if}
    {#if namesError !== null}
      <ErrorState error={namesError} onretry={onretrynames} />
    {/if}
    <div
      class="tools"
      style:--cause-height="{saveError === null ? 0 : causeHeight}px"
      bind:this={tools}
    >
      <FindBar
        bind:this={findBar}
        bind:open={finding}
        docEditor={() => editor?.docEditor() ?? null}
        target={findTarget}
        covered={coveredTop}
        {onsearchstory}
      />
      {#if !finding}<WritingSpotLine spot={shownDocEditor?.spot ?? null} />{/if}
    </div>
    <div class="paper" style:--end-room={`${endRoom}px`}>
      {#if head !== null}
        <div class="head">
          <PaperHead {...head} name={naming === null ? undefined : nameField} />
        </div>
      {/if}
      {#key generation}
        <DocEditor
          bind:this={editor}
          content={opened.content as DocContent}
          label={t("studio.editor.label")}
          {lang}
          {quoteStyle}
          onChange={changed}
          topInset={coveredTop}
          endRoom={() => endRoom}
        />
      {/key}
    </div>
    {#if shownDocEditor}
      {@const writable = owner && shown && opened.can_edit}
      {#key shownDocEditor}
        <SelectionLayer
          bind:this={selectionLayer}
          docEditor={shownDocEditor}
          area={root}
          editable={writable}
          {finding}
          commands={sceneCommand ? [sceneCommand] : []}
          onrefused={(action: "copy" | "paste") =>
            showToast({ message: t(`studio.selection.${action}_failed`) })}
        />
        {#if !searchOpening?.snapshot}
          <SceneLayer
            editor={shownDocEditor.editor}
            {target}
            editable={writable}
            {savedParagraphs}
            bind:command={sceneCommand}
          />
        {/if}
      {/key}
    {/if}
  {/if}
</div>

<style>
  /* Bài cuộn trong khung, nên thanh dính theo mép khung chứ không theo dải khung cửa sổ. */
  .pane {
    --frame-height: 0px;
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    /* Cao hết khung, trừ khoảng đầu bài của khung cuộn, và lấn cả đệm dưới: bấm sát mép dưới vẫn là vùng viết. */
    min-block-size: calc(100% - var(--space-5) + var(--frame-end));
    margin-block-end: calc(-1 * var(--frame-end));
  }

  .notice {
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    color: var(--color-text-muted);
  }

  /* Nền như vùng chọn của bản sao A25 (`.selb`, 22% màu nhấn). */
  .paper :global(.scene-passage) {
    background: color-mix(in srgb, var(--color-accent) 22%, transparent);
  }

  /* Còn lỗi lưu thì nguyên nhân không cuộn mất (P-E93). */
  .cause {
    position: sticky;
    z-index: 1;
    inset-block-start: 0;
    background: var(--color-paper);
  }

  /* Chỉ để đo thanh tìm: thanh tự dính ở mép trên của khung, dưới dòng nguyên nhân khi có. */
  .tools {
    display: contents;
  }

  .tools > :global(.find-bar) {
    inset-block-start: var(--cause-height);
  }

  /* Hết bề ngang khung, kể cả nền bàn hai bên: vùng viết là cả mặt giấy nên bấm hay kéo từ chỗ trống đều do
     trình duyệt lo. Cột chữ đứng giữa nhờ đệm; tên bài dùng cùng đệm để thẳng mép với chữ. */
  .paper {
    --text-start: max(
      var(--space-5),
      calc((100% + var(--frame-gutter, 0px) - var(--writing-measure)) / 2)
    );
    --text-end: max(
      var(--space-5),
      calc((100% - var(--frame-gutter, 0px) - var(--writing-measure)) / 2)
    );

    display: flex;
    flex: 1 0 auto;
    flex-direction: column;
    margin-inline: calc(-1 * var(--frame-side));
    font-family: var(--editor-font);
    font-size: var(--editor-font-size);
  }

  .head {
    padding-inline: var(--text-start) var(--text-end);
  }

  /* Câu báo bài của bản mới hơn đứng thẳng cột chữ, không ra nền bàn (phiếu P-F88, ca 14). */
  .paper > :global(.foreign) {
    padding-inline: var(--text-start) var(--text-end);
  }

  .paper > :global(.doc-editor) {
    display: flex;
    flex: 1 0 auto;
    flex-direction: column;
  }

  .paper :global(.doc-editor > .ProseMirror) {
    flex: 1 0 auto;
    box-sizing: border-box;
    inline-size: 100%;
    max-inline-size: none;
    padding-inline: var(--text-start) var(--text-end);
    padding-block-end: var(--end-room);
  }

  /* Con trỏ nháy là đủ biết đang ở đâu; viền quanh chữ suốt buổi viết chỉ làm rối. */
  .paper :global(.doc-editor > .ProseMirror:focus-visible) {
    outline: none;
  }

  @media (forced-colors: active) {
    .paper :global(.doc-editor > .ProseMirror:focus-visible) {
      outline: var(--focus-ring-width) solid var(--color-focus);
      outline-offset: calc(-1 * var(--focus-ring-width));
    }
  }
</style>
