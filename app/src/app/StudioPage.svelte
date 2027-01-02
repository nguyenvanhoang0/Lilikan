<!-- Studio (phiếu P-B10): đầu trang, menu ⋯ (sao chép, xuất, bản thảo) và hộp xác nhận đóng quanh các tab và khung
     của `StudioTabs`; mỗi khung là một `DocPane`. Đầu trang theo khung Chính: tên Chương hoặc Bản thảo, đổi tại chỗ
     (P-B57); bản thảo chưa đặt tên thì hiện mờ chữ đầu của bài. Nút quay lại về đúng nơi đã mở Doc (P-B59).
     Quyền sửa đổi khung qua `EditHandover`, lưu xong mới đổi (P-B95). -->
<script lang="ts">
  import { iconTip } from "../lib/ui/overlay/icon-tip.svelte";
  import { onMount, tick, untrack } from "svelte";
  import { SvelteMap } from "svelte/reactivity";
  import { appCommands } from "../lib/bridge/app-commands";
  import { askForGoal } from "../lib/features/journey/goal-request.svelte";
  import { newOpId, type WritingCommands } from "../lib/bridge/commands";
  import type { SearchOpenTarget, TargetResult } from "../lib/bridge/search";
  import { destroyWindow, pageLanguage } from "../lib/bridge/runtime";
  import type {
    PaletteMode,
    ProfileItem,
  } from "../lib/features/command-palette/palette";
  import StudioPalette from "../lib/features/command-palette/StudioPalette.svelte";
  import type { PlaceName } from "../lib/features/command-palette/commands";
  import type { StudioActions } from "../lib/features/command-palette/studio-commands";
  import type { DraftRef } from "../lib/features/library/draft-moves";
  import { draftStandIn } from "../lib/features/library/draft-text";
  import { placeMemory } from "../lib/features/library/place-memory";
  import { firstPaint } from "../lib/shell/first-paint.svelte";
  import {
    asAppError,
    backupError,
  } from "../lib/features/settings/backup-text";
  import {
    jobTrouble,
    readsAgain,
    type JobTrouble,
  } from "../lib/features/transfer/transfer";
  import { t } from "../lib/i18n/translate";
  import { errorMessage } from "./shell-text";
  import { showsCurrent } from "./writing-place.svelte";
  import { ERROR_CODE } from "../lib/types/gen/codes";
  import {
    provideSceneBook,
    SceneBook,
  } from "../lib/features/scene-forms/scene-book.svelte";
  import type { FocusRegion } from "../lib/features/studio-tabs/focus-region";
  import {
    LARGE_MIN,
    STRIP_HEIGHT,
    type FrameGap,
    type Size,
  } from "../lib/features/studio-tabs/layout";
  import type {
    DocPicker,
    MainReopener,
    TabCommand,
  } from "../lib/features/studio-tabs/sources";
  import {
    rememberTab,
    returnToTab,
  } from "../lib/features/studio-tabs/left-tabs";
  import type { StripMenu } from "../lib/features/studio-tabs/strip-menu";
  import StudioTabs from "../lib/features/studio-tabs/StudioTabs.svelte";
  import {
    closeFrame,
    createDocWorkspace,
    documentName,
    findDoc,
    findHeld,
    leaveOldRevisions,
    findMain,
    nameFrame,
    placeDoc,
    returnToDoc,
    revealFrame,
    showCurrent,
    setFrameScreen,
    isWritable,
    activateTab,
    activeTab as tabOnScreen,
    findFrame,
    takeEdit,
    type Frame,
    type NewFrame,
    type SpaceChange,
    type Workspace,
  } from "../lib/features/studio-tabs/tabs";
  import LiveQuickIdea from "../lib/features/idea-capture/LiveQuickIdea.svelte";
  import { provideChecksHost } from "../lib/features/tool-rail/context";
  import { visibleTools } from "../lib/features/tool-rail/rail";
  import { railMemory } from "../lib/features/tool-rail/rail-memory.svelte";
  import ToolRail from "../lib/features/tool-rail/ToolRail.svelte";
  import { inArchive, resumeNotice } from "../lib/features/resume/resume";
  import ResumeNotice from "../lib/features/resume/ResumeNotice.svelte";
  import { versionName, versionNumber } from "../lib/features/versions/labels";
  import {
    LiveVersions,
    provideLiveVersions,
  } from "../lib/features/versions/live-versions.svelte";
  import RestoreMark from "../lib/features/versions/RestoreMark.svelte";
  import { openerButton } from "../lib/features/versions/return-focus";
  import RevisionFrame from "../lib/features/versions/RevisionFrame.svelte";
  import {
    versionOf,
    workingVersionId,
  } from "../lib/features/versions/version-book";
  import { answered } from "../lib/features/versions/version-writer";
  import WikiProfileView from "../lib/features/wiki-browse/WikiProfileView.svelte";
  import type { ScopeFeatures } from "../lib/bridge/scope-features";
  import type { VerListRes } from "../lib/types/gen/VerListRes";
  import {
    realFeatureViews,
    type FeatureView,
    type WritingAid,
  } from "../lib/shell/registry";
  import ViewStateNotice from "../lib/shell/ViewStateNotice.svelte";
  import type { AppError } from "../lib/types/gen/AppError";
  import type { Chapter } from "../lib/types/gen/Chapter";
  import type { ChapterId } from "../lib/types/gen/ChapterId";
  import type { DocTarget } from "../lib/types/gen/DocTarget";
  import type { Draft } from "../lib/types/gen/Draft";
  import type { LibDocPlaceGetRes } from "../lib/types/gen/LibDocPlaceGetRes";
  import { PARAMS } from "../lib/types/gen/params";
  import type { OpId } from "../lib/types/gen/OpId";
  import type { LibraryId } from "../lib/types/gen/LibraryId";
  import type { StoryId } from "../lib/types/gen/StoryId";
  import type { Volume } from "../lib/types/gen/Volume";
  import type { VaultJobStatusRes } from "../lib/types/gen/VaultJobStatusRes";
  import BackgroundJob from "../lib/ui/basic/BackgroundJob.svelte";
  import Button from "../lib/ui/basic/Button.svelte";
  import ErrorState from "../lib/ui/basic/ErrorState.svelte";
  import Dialog from "../lib/ui/overlay/Dialog.svelte";
  import { isComposing } from "../lib/ui/overlay/keyboard";
  import type { MenuItem } from "../lib/ui/overlay/menu";
  import {
    cancelWindowClose,
    onCloseCancelled,
    discardAndClose,
    WORKSPACE_KEY,
    endActiveSession,
    hasActiveSession,
    type StartupResume,
  } from "../lib/workspace/writing-session";
  import type { EdResumeSetReq } from "../lib/types/gen/EdResumeSetReq";
  import { placeResult } from "../lib/features/studio-tabs/result-place";
  import type { VerSetMainReq } from "../lib/types/gen/VerSetMainReq";
  import type { ReadingPlace } from "../lib/features/studio-tabs/saved-layout";
  import { EditHandover } from "../lib/workspace/edit-handover";
  import { registerOutsideWrite } from "../lib/workspace/outside-write";
  import type { DocPlace } from "../lib/workspace/open-layout";
  import { provideStudio } from "../lib/workspace/studio-context";
  import type { IncidentNotice } from "../lib/workspace/incident";
  import {
    holdsResult,
    PROFILE_VIEW,
    revisionOf,
    type AidOpening,
    type DocHold,
    type DocPaneApi,
    type SavedOpening,
    type SceneOpening,
    type SearchArrival,
    type SearchOpenings,
    type WritingSeat,
  } from "./doc-pane";
  import { snapshotText } from "./doc-text";
  import DocPane from "./DocPane.svelte";
  import { storyQuotes } from "./story-quotes.svelte";
  import { storySettingsVersion } from "../lib/bridge/story-settings";
  import StudioStatus from "./StudioStatus.svelte";
  import type { Route } from "./router";
  import type { StudioStatusOptions } from "./studio-status";
  import FormatBar from "../lib/editor/FormatBar.svelte";
  import {
    chordOf,
    DEFAULT_BINDINGS,
  } from "../lib/features/settings-general/shortcuts";
  import { FocusHold, type FocusView } from "./focus-mode";
  import { settleSelection } from "../lib/editor/selection";
  import { WINDOW_ACTIVATION } from "./window-activation";
  import { editedDoc } from "./writing-place.svelte";

  interface Props {
    commands: WritingCommands;
    pickExportFolder: () => Promise<string | null>;
    // Doc của địa chỉ; `version` tăng ở mỗi lượt mở, kể cả mở lại đúng Doc đó.
    target: DocTarget;
    version: number;
    // Không gian tab do vỏ giữ, trống ở lần đầu mở Doc.
    space: Workspace | null;
    onspace: (space: Workspace) => void;
    // Có khi lượt mở này trở lại bố cục của lần mở app trước (phiếu P-E68), kèm chỗ của các Doc trong đó.
    restored: readonly DocPlace[] | null;
    // Chỗ đang đọc của từng khung, do vỏ giữ (phiếu P-E68).
    readingOf: (frameId: string) => ReadingPlace | null;
    onreading: (frameId: string, place: ReadingPlace | null) => void;
    // Doc vừa có lượt lưu bền tạo revision mới, hoặc vừa mở bằng Viết tiếp (phiếu P-E81).
    onwrite: (target: DocTarget) => void;
    // Khung Chính đổi: địa chỉ đi theo.
    onmain: (target: DocTarget) => void;
    // Đường dẫn của tài liệu đang viết, cho dải khung cửa sổ; `null` khi chưa đọc xong.
    onplace: (place: string[] | null) => void;
    // Truyện của khung đang dùng; `null` là tài liệu không thuộc Truyện nào, `undefined` khi chưa biết.
    onstory: (story: StoryId | null | undefined) => void;
    // Khoảng cách khung là thiết lập `ui.frame_gap`; giá trị trong `space` không dùng.
    frameGap: FrameGap;
    onframegap: (frameGap: FrameGap) => void;
    // Rời Soạn thảo sang một màn, như bấm liên kết của màn đó.
    onopenview: (viewId: string, params?: URLSearchParams) => void;
    // Điểm của không gian khi Studio mở từ Viết tiếp lúc khởi động, cùng đích với `target`.
    resume: StartupResume | null;
    // Kết quả vừa chọn ở Tìm kiếm, và kết quả mà từng khung đang hiện (phiếu P-F39).
    searchArrival: SearchArrival | null;
    searchOpenings: SearchOpenings;
    // Kết quả đã có khung; `null` là không mở được.
    onsearchplaced: (frameId: string | null, opening: SearchOpenTarget) => void;
    // Bài này không còn theo đoạn tìm được, ở mọi khung đang mở nó.
    onsearchleft: (doc: DocTarget) => void;
    // Ở lại sau khi phiên viết đã khép: khung đang xem thì vẫn chỉ xem.
    staying: boolean;
    // Cảnh vừa bấm ở Timeline: tô và cuộn tới khi Chương mở xong.
    sceneOpening: SceneOpening | null;
    // Bản đã lưu vừa bấm ở Tiến độ: mở cạnh Chương khi Chương mở xong.
    savedOpening: SavedOpening | null;
    // Cột hay bảng mở kèm, chạy một lần khi Doc đó mở xong.
    aidOpening: AidOpening | null;
    status: StudioStatusOptions;
    features: ScopeFeatures;
    // Trình soạn đã nhận được chữ (phiếu P-B61).
    oneditable?: () => void;
    // Dò kết quả ở bản chính hiện tại.
    onopenmain: (
      opening: SearchOpenTarget,
    ) => Promise<TargetResult["status"] | SearchOpenTarget | undefined>;
    // Kho chỉ đọc: không đổi tên được. Khác `can_edit`, vốn còn sai khi khung khác giữ quyền.
    readOnly: boolean;
    libraryHref: string;
    // Trang đã mở Doc; `null` là mở thẳng, khi đó Doc thuộc Truyện nào thì về Truyện đó.
    docOpener: { href: string; label: string } | null;
    storyHref: (storyId: StoryId) => string;
    // Lối về Chương đang viết khi đang xem một kết quả Tìm kiếm; `name` trống khi chưa đọc được tên. `inPlace`: Chương
    // đó đang ở khung sửa nên địa chỉ không đổi, bấm chỉ đưa focus về vùng viết.
    writingBack: {
      target: DocTarget;
      href: string;
      name: string | null;
      inPlace: boolean;
    } | null;
    // Hai lệnh của bản thảo (phiếu P-B60). Vỏ gọi `holdDoc` quanh lượt dời và `rereadDoc` khi bản thảo thành Chương.
    moveDraft: (draft: DraftRef) => void;
    draftToChapter: (draft: DraftRef, independent: boolean) => void;
    notice: IncidentNotice | null;
    onacknowledge: () => void;
    // Sang Tìm kiếm với câu này, trong cả Truyện (phiếu P-F39, ca 16b).
    onsearchstory: (query: string) => void;
    // Chế độ Tập trung: cờ ở vỏ app vì thanh điều hướng và dải khung cũng cất (P-E87).
    focusing: boolean;
    onfocusing: (on: boolean) => void;
  }

  interface ExportIntent {
    readonly contextId: DocTarget["context_id"];
    readonly storyId: StoryId;
    readonly chapterId: ChapterId;
    readonly title: string;
    readonly includeArchived: boolean;
    readonly directory: string;
  }

  interface ExportRun {
    readonly opId: OpId;
    readonly replaceExisting: boolean;
    // Chưa biết lượt gửi tới đâu: gửi lại phải dùng `op_id` cũ (MHT-06).
    readonly unanswered: boolean;
  }

  interface ExportJob extends JobTrouble {
    readonly intent: ExportIntent;
    // Vắng khi hộp chọn thư mục lỗi nên chưa gửi gì.
    readonly run: ExportRun | null;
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
    version,
    space,
    onspace,
    restored,
    readingOf,
    onreading,
    onwrite,
    frameGap,
    onframegap,
    onmain,
    onplace,
    onstory,
    onopenview,
    resume,
    searchArrival,
    searchOpenings,
    onsearchplaced,
    onsearchleft,
    staying,
    sceneOpening,
    savedOpening,
    aidOpening,
    status,
    features,
    oneditable,
    onopenmain,
    readOnly,
    libraryHref,
    docOpener,
    storyHref,
    writingBack,
    moveDraft,
    draftToChapter,
    notice,
    onacknowledge,
    onsearchstory,
    focusing,
    onfocusing,
  }: Props = $props();

  let backLink = $state<HTMLAnchorElement>();
  // Hộp xác nhận đóng cửa sổ và bỏ phần chưa lưu (17 §5.2, bất biến 2).
  let confirmClose = $state(false);
  // Khung giữ phiên chưa lưu mà hộp đóng cửa sổ đang hỏi, có thể là khung bên.
  let closingFrame = $state<string | null>(null);
  let closeCopyNotice = $state<string | null>(null);
  let closeCopyError = $state<string | null>(null);
  // Đoạn mô tả trong hộp xác nhận đóng; dùng để tìm lại hộp khi đưa focus về (P-B13).
  let keepButton = $state<HTMLSpanElement>();
  const CLOCK = new Intl.DateTimeFormat("vi", {
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
  });
  const docKey = (doc: DocTarget) =>
    JSON.stringify([doc.context_id, doc.doc_id]);
  // Doc là Chương hay Bản thảo, và tên hiện hành, theo từng Doc: nguồn chung cho đầu trang, nhãn khung và tên lúc xuất.
  const places = new SvelteMap<string, LibDocPlaceGetRes>();
  // Chỗ của Doc đã biết trong phiên, để tên đúng ngay từ khung hình đầu (phiếu P-E79).
  const knownPlaces = placeMemory(appCommands());
  function keepPlace(key: string, place: LibDocPlaceGetRes): void {
    places.set(key, place);
    knownPlaces.set(key, place);
  }
  // Mở lại bố cục (phiếu P-E68) thì chỗ của các Doc vừa đọc xong, mới hơn bộ nhớ.
  untrack(() => restored)?.forEach(({ doc, home }) =>
    keepPlace(docKey(doc), home),
  );
  // Vùng viết, tên và các thanh hiện cùng một nhịp.
  const paint = firstPaint();
  const settleMain = paint.part();
  const placeErrors = new SvelteMap<string, AppError>();
  // Trạng thái sao chép và xuất Chương từ menu ⋯ (P-B51). Lỗi dựng Markdown hiện ở khung của chính Doc đó.
  let markdownError = $state.raw<{ key: string; error: AppError } | null>(null);
  let copyBusy = $state(false);
  let copyNotice = $state<string | null>(null);
  let copyError = $state<string | null>(null);
  let exportJob = $state.raw<ExportJob | null>(null);
  let exportMinimized = $state(false);
  let exportCancelling = $state(false);
  let exportSubmitting = $state(false);
  let exportPicking = $state(false);
  let exportToggle = $state<HTMLButtonElement>();
  let exportSlot = $state<HTMLDivElement>();
  // Tăng lên để hỏi tiếp tiến độ sau khi lượt hỏi đã dừng vì lỗi.
  let exportChecks = $state(0);
  let replacePrompt = $state.raw<ReplacePrompt | null>(null);
  let replaceOpen = $state(false);
  let alive = true;

  // ---------- tab, khung và quyền sửa ----------

  // Khung đã dựng, theo ID khung.
  const panes = new SvelteMap<string, DocPaneApi>();
  // Khung đang chờ nhận quyền sửa.
  let moving = $state<string | null>(null);
  // Điểm Viết tiếp lúc khởi động chỉ đặt con trỏ một lần, kể cả khi khung được dựng lại.
  let resumed = $state(false);
  // Lượt mở của vỏ đã giao cho bộ chuyển quyền; còn lệch thì chưa khung nào được tự mở.
  let requested = $state<number | null>(null);

  // Mọi khung của app thật đều có ngữ cảnh; bản mẫu thì không.
  const targetOf = (frame: Frame) =>
    ({
      context_id: frame.contextId ?? target.context_id,
      doc_id: frame.docId,
    }) as DocTarget;

  function docFrame(doc: DocTarget): NewFrame {
    return {
      docId: doc.doc_id,
      contextId: doc.context_id,
      // Tên đọc được sau khi khung mở xong.
      title: t("studio.page.title"),
      label: t("studio.page.title"),
      role: "side",
    };
  }

  // Tên tài liệu đang sửa, cho chú giải của «Trở lại vùng viết».
  export function writingName(): string | null {
    return statusFrame && places.has(docKey(targetOf(statusFrame)))
      ? namesOf(statusFrame).label
      : null;
  }

  // Chữ để điền sẵn khi sang Tìm kiếm (phiếu P-F39, ca 16).
  export function searchText(): string {
    return (barPane ?? editPane)?.searchText() ?? "";
  }

  // Đưa focus về vùng viết, con trỏ giữ nguyên. Khung đó ở tab khác hoặc đang bị che thì tới khung đó; chỗ của nó đang
  // hiện mốc cũ của chính bài đó thì mở lại bài, vì địa chỉ không đổi nên không có lượt mở nào khác.
  export function focusWriting(): void {
    if (writingBack?.inPlace && openWritten.length === 0) {
      const doc = docFrame(writingBack.target);
      void askEdit((now) => {
        const placed = placeDoc(now, doc);
        const held = findHeld(placed, doc)?.frame;
        return held ? takeEdit(placed, held.id) : placed;
      });
    } else if (statusFrame && statusPane?.isShown() === false)
      studioTabs?.requestFrame(docFrame(targetOf(statusFrame)));
    else studioTabs?.focusWriting(focusedId);
  }

  const profileFrame = (id: string, title: string): NewFrame => ({
    docId: "",
    screen: { id: PROFILE_VIEW, params: { id } },
    title,
    label: title,
    role: "doc",
  });
  const openProfilePage = (id: string) =>
    onopenview(PROFILE_VIEW, new URLSearchParams({ id }));

  // Bản chính của một mốc cũ, trong lúc khung của nó đang đổi sang.
  let tip = $state.raw<SearchOpenTarget | null>(null);
  const arriving = $derived(tip ?? searchArrival?.opening ?? null);
  const openingOf = (frame: Frame): SearchOpenTarget | null =>
    arriving && holdsResult(frame, arriving)
      ? arriving
      : (searchOpenings.get(frame.id) ?? null);
  const resultFrame = (opening: SearchOpenTarget): NewFrame => ({
    ...docFrame(opening.target),
    oldRevision: revisionOf(opening),
  });
  // Từ lúc tác giả chọn bản để viết hay ghi phiên bản, khung theo lựa chọn đó chứ không theo đoạn tìm được (P-F46).
  const leaveSearch = (doc: DocTarget) => onsearchleft(doc);

  // Mở lại địa chỉ của khung Chính thì về nơi đang viết, trừ khi Lùi, Tiến về
  // một mục lịch sử rời đi lúc đang ở tab màn (phiếu P-E99). Mở lại bố cục đã nhớ thì không gian đã đúng chỗ.
  const openTarget: SpaceChange = (now) => {
    if (restored) return now;
    const main = findMain(now)?.frame;
    const viewing = main && (main.openedBy || main.oldRevision !== undefined);
    if (staying && viewing && now.editFrameId === null) return now;
    return returnToTab(returnToDoc(leaveOldRevisions(now), docFrame(target)));
  };
  // Đặt Doc của địa chỉ vào không gian ngay lúc dựng, khi chưa có phiên nào, để khung không mở hai lần.
  // Kết quả Tìm kiếm thì chờ đo được vùng khung rồi mới chọn chỗ.
  const initial = untrack(() => {
    if (!searchArrival)
      return space ? openTarget(space) : createDocWorkspace(docFrame(target));
    const { opening, writing } = searchArrival;
    return (
      space ??
      createDocWorkspace(writing ? docFrame(writing) : resultFrame(opening))
    );
  });
  untrack(() => onspace(initial));

  const current = $derived<Workspace>({ ...(space ?? initial), frameGap });
  const mainFrame = $derived(findMain(current)?.frame ?? null);
  const mainTarget = $derived(mainFrame ? targetOf(mainFrame) : null);
  const mainKey = $derived(mainTarget ? docKey(mainTarget) : "");
  const pane = $derived(mainFrame ? panes.get(mainFrame.id) : undefined);
  const closingPane = $derived(
    closingFrame === null ? undefined : panes.get(closingFrame),
  );
  // App tự lưu lại được trong lúc hộp đóng còn mở: hộp không nói là còn phần chưa lưu (P-E93).
  const savedWhileAsking = $derived(closingPane?.saveState() === "saved");
  const closeCause = $derived(closingPane?.saveError() ?? null);
  const closeSavedAt = $derived(closingPane?.savedAt() ?? null);
  const editPane = $derived(
    current.editFrameId === null ? undefined : panes.get(current.editFrameId),
  );
  const formatEditor = $derived(
    moving === null ? (editPane?.formatEditor() ?? null) : null,
  );
  // Vì sao thanh định dạng mờ; đang chờ mở hay đang chuyển quyền thì không nêu lý do.
  const formatLock = $derived(
    readOnly
      ? "vault"
      : moving === null && editPane?.isShown() === false
        ? "other_frame"
        : moving === null && editPane?.isForeign()
          ? "newer_version"
          : null,
  );
  const allFrames = $derived(current.tabs.flatMap((tab) => tab.frames));
  // Khung của Doc; khung mốc chỉ hiện nội dung cũ (P-E25, P-F39), khung màn không có Doc (P-F15), nên không tham gia việc nào
  // dưới đây.
  const frames = $derived(
    allFrames.filter(
      ({ snapshot, screen, oldRevision, role }) =>
        !snapshot && !screen && (oldRevision === undefined || role === "main"),
    ),
  );

  // ---------- dải báo của Viết tiếp và thanh trạng thái ----------

  // Khung đang sửa; kho chỉ đọc hay chưa khung nào mở được để sửa thì là khung Chính.
  // Trạng thái lưu luôn là của khung đang sửa, kể cả khi Tập trung vào khung khác.
  const statusFrame = $derived(
    frames.find(({ id }) => id === current.editFrameId) ?? mainFrame,
  );
  const statusTarget = $derived(statusFrame ? targetOf(statusFrame) : null);
  const statusPane = $derived(
    statusFrame ? panes.get(statusFrame.id) : undefined,
  );
  const tabOf = (frameId: string | undefined) => {
    const tab = current.tabs.find((entry) =>
      entry.frames.some(({ id }) => id === frameId),
    );
    return tab ? (tab.customName ?? documentName(tab) ?? "") : "";
  };

  // Điểm chỉ báo một lần, ở đúng Doc vừa mở tới.
  const resumeKey = untrack(() => (resume ? docKey(resume.target) : null));
  const resumeCase = untrack(() =>
    resume ? resumeNotice(resume.outcome) : null,
  );
  // Hàng của Lưu trữ đang giữ tài liệu của điểm; `null` thì dải không có nút (phiếu P-F20).
  const resumeArchive = untrack(() =>
    resume && inArchive(resume.outcome)
      ? resume.outcome.lost_archive_item
      : null,
  );
  const resumePanes = $derived(
    frames
      .filter((frame) => docKey(targetOf(frame)) === resumeKey)
      .map(({ id }) => panes.get(id))
      .filter((found) => found !== undefined),
  );
  const resumePane = $derived(resumePanes[0]);
  // Viết tiếp và đã lưu được ở đúng tài liệu vừa mở tới thì dải hết việc. Nhớ ở đây chứ không đọc lại từ khung: đổi
  // tab dựng khung mới, giờ lưu của khung mới lại trống (phiếu P-F20, hàng 1).
  let resumeSaved = $state(false);
  $effect(() => {
    if (resumePanes.some((found) => found.savedAt() !== null))
      resumeSaved = true;
  });
  // `undefined` là chưa đọc xong: dải chờ tên phiên bản để câu không đổi trước mắt tác giả.
  let resumeVersions = $state.raw<VerListRes | null | undefined>();
  // Đoạn đã mở tới, chụp một lần để câu không đổi theo con trỏ.
  let resumeParagraph = $state<number | null>(null);
  $effect(() => {
    const paragraph = resumePane?.counts()?.paragraph;
    if (resumeCase === null || resumeParagraph !== null) return;
    if (paragraph !== undefined && resumed) resumeParagraph = paragraph;
  });
  $effect(() => {
    if (resumeCase === null || resumeKey === null) return;
    const [context_id, doc_id] = JSON.parse(resumeKey) as [
      DocTarget["context_id"],
      DocTarget["doc_id"],
    ];
    // Đọc lỗi thì dải vẫn hiện, chỉ thiếu số phiên bản.
    void commands
      .verList({ context_id, doc_id })
      .catch(() => null)
      .then((res) => (resumeVersions = res));
  });
  const resumeLabels = $derived.by(() => {
    const named = (id: string | undefined) => {
      const found = resumeVersions?.versions.find(
        ({ version_id }) => version_id === id,
      );
      return found ? versionName(found) : "";
    };
    const frame = frames.find(
      (candidate) => docKey(targetOf(candidate)) === resumeKey,
    );
    return {
      version: named(resumePane?.openedDoc()?.version_id),
      main: named(resumeVersions?.main_version_id),
      doc: frame ? namesOf(frame).label : "",
      paragraph: resumeParagraph ?? 1,
    };
  });

  // ---------- không còn khung Chính (phiếu P-F10) ----------

  let closedMain = $state.raw<DocTarget | null>(null);
  // Điểm Viết tiếp đã lưu, đọc lại mỗi lần khung Chính vừa đóng.
  let savedPoint = $state.raw<{ target: DocTarget; name: string } | null>(null);
  const noMain = $derived(mainTarget === null);

  $effect(() => {
    if (!noMain) return;
    let stopped = false;
    savedPoint = null;
    // Đọc lỗi hay Doc của điểm không còn thì vẫn có «Chọn Chương…».
    void (async () => {
      const { point } = await commands.edResumeGet({
        workspace_key: WORKSPACE_KEY,
        scope: { kind: "space" },
      });
      if (!point) return;
      const home = await commands.libDocPlaceGet(point.target);
      const untitled =
        home.kind === "chapter"
          ? t("library.chapter.untitled")
          : draftStandIn("");
      if (!stopped)
        savedPoint = { target: point.target, name: home.title || untitled };
    })()
      .catch(() => undefined)
      // Không có bản chính thì không còn phần nào khác để đợi (phiếu P-E79).
      .then(() => {
        if (!stopped) paint.finish();
      });
    return () => {
      stopped = true;
    };
  });

  // Mở làm khung Chính qua `placeDoc`, không qua `requestFrame`: lối đó ra khung chỉ đọc.
  const reopen = $derived.by<MainReopener | undefined>(() => {
    if (!noMain) return undefined;
    const point = savedPoint;
    return {
      resume: point && {
        name: point.name,
        open: () => openFromPalette(point.target, true),
      },
      pick: () => openPalette("quick"),
    };
  });

  // Truyện mà ＋ và Bảng lệnh mở màn cho nó: của khung vừa viết, giữ cả khi khung đó hay khung Chính vừa đóng (P-E99).
  let lastWritten = $state.raw<DocTarget | null>(null);
  const writtenStory = $derived.by(() => {
    const doc = statusTarget ?? lastWritten;
    return doc ? (places.get(docKey(doc))?.story_id ?? null) : null;
  });
  // Đang viết bản thảo ở Thư viện, không thuộc Truyện nào.
  const writingLoose = $derived.by(() => {
    const doc = statusTarget ?? lastWritten;
    return doc !== null && places.get(docKey(doc))?.story_id === null;
  });
  const tabViews = realFeatureViews("tab");
  // Màn đang tắt với Truyện đó. `null` là chưa đọc xong: chưa có lối mở. Đọc lỗi thì vẫn cho mở, màn tự nói.
  let viewsOff = $state.raw<{
    // Trống khi đang viết nháp rời: chỉ biết màn nào tắt ở cả Thư viện.
    readonly story: StoryId | null;
    readonly ids: readonly string[];
  } | null>(null);
  // Một kho có một Thư viện, và Soạn thảo dựng lại khi mở kho khác, nên chỉ hỏi ID một lần; đọc lỗi thì hỏi lại.
  let libraryId: Promise<LibraryId | null> | null = null;
  function readLibraryId(): Promise<LibraryId | null> {
    libraryId ??= commands
      .libShelfList({ title_filter: null, sort: null, offset: 0, limit: 1 })
      .then(
        ({ library_id }) => library_id,
        (error: unknown) => {
          libraryId = null;
          throw error;
        },
      );
    return libraryId;
  }
  async function isViewOff(
    { feature, featureScope }: FeatureView,
    story: StoryId | null,
  ): Promise<boolean> {
    if (feature === undefined) return false;
    if (featureScope !== "library")
      return (
        story !== null &&
        !(await features.isEnabled({ kind: "story", id: story }, feature))
      );
    const id = await readLibraryId();
    return (
      id !== null &&
      !(await features.isEnabled({ kind: "library", id }, feature))
    );
  }
  $effect(() => {
    // Bộ đọc có nhớ, nên hỏi lại mỗi lần chuyển tab hay mở Bảng lệnh là rẻ, và thấy được lượt tắt vừa xảy ra.
    void current.activeId;
    void paletteMode;
    const story = writtenStory;
    if (story === null && !writingLoose) return;
    let stopped = false;
    void Promise.all(
      tabViews.map((view) => isViewOff(view, story).catch(() => false)),
    ).then((off) => {
      if (!stopped)
        viewsOff = {
          story,
          ids: tabViews.filter((_, index) => off[index]).map(({ id }) => id),
        };
    });
    return () => {
      stopped = true;
    };
  });
  const unavailableViews = $derived(
    new Set(
      tabViews
        .filter(
          ({ id, needsStory, feature }) =>
            needsStory &&
            (writtenStory === null ||
              (feature !== undefined &&
                (viewsOff?.story !== writtenStory ||
                  viewsOff.ids.includes(id)))),
        )
        .map(({ id }) => id),
    ),
  );
  // Tên Truyện của các tab màn; chỉ hiện khi có hai tab cùng loại.
  const storyTitles = new SvelteMap<StoryId, string>();
  $effect(() => {
    for (const { storyId } of current.tabs) {
      if (storyId === null || untrack(() => storyTitles.has(storyId))) continue;
      void commands
        .libStoryGet({ story_id: storyId })
        .then(({ story }) =>
          storyTitles.set(storyId, story.title || t("library.story.untitled")),
        )
        .catch(() => undefined);
    }
  });
  // Ghi tab đang mở theo mục lịch sử, để Lùi, Tiến về đúng tab lúc rời mà không thêm mục nào.
  $effect(() => rememberTab(current));

  function setSpace(next: Workspace) {
    lastWritten = statusTarget ?? lastWritten;
    const before = mainKey;
    const leaving = mainTarget;
    onspace(next);
    const main = findMain(next)?.frame;
    if (!main) {
      closedMain = leaving ?? closedMain;
      return;
    }
    const doc = targetOf(main);
    if (docKey(doc) === before) return;
    copyNotice = null;
    copyError = null;
    markdownError = null;
    onmain(doc);
  }

  const handover = new EditHandover({
    space: () => current,
    setSpace,
    pane: async (frameId) => {
      await tick();
      return panes.get(frameId) ?? null;
    },
    onmoving: (frameId) => (moving = frameId),
  });

  // Lượt ghi phiên bản khép phiên viết rồi mới ghi: thao tác xin quyền trong lúc đó chờ tới khi khung mở lại, để
  // không phiên nào mở giữa chừng (P-E25, Bất biến 2).
  let exclusive: Promise<unknown> | null = null;
  async function whenFree(run: () => Promise<boolean>): Promise<boolean> {
    while (exclusive !== null) await exclusive.catch(() => undefined);
    return alive ? run() : false;
  }
  // Lượt chuyển quyền đang chạy, để lượt dời bài chờ tới khi biết chắc bài nào đang viết.
  let handing: Promise<unknown> | null = null;
  function handOver(turn: Promise<boolean>): Promise<boolean> {
    const done = turn.finally(() => {
      if (handing === done) handing = null;
    });
    handing = done;
    return done;
  }
  const askEdit = (change: SpaceChange) =>
    exclusive === null
      ? handOver(handover.request(change))
      : whenFree(() => handOver(handover.request(change)));

  function runExclusive<T>(run: () => Promise<T>): Promise<T> {
    const done = run().finally(() => {
      if (exclusive === done) exclusive = null;
    });
    exclusive = done;
    return done;
  }

  // Khép phiên viết của bài và không cho phiên nào mở tới khi gọi `release`, để vỏ dời bài sang ngữ cảnh khác (phiếu
  // P-F89). Bài không ở khung đang sửa thì không có phiên nào để khép. `null`: chữ chưa lưu được, phiên còn nguyên.
  // `kept` là khung và chỗ đang viết của lượt giữ trước trong cùng lượt dời: lượt đó mất phản hồi thì bài đã ở ngữ cảnh
  // mới, khung không mở lại được ở chỗ cũ nên mất quyền, và lượt gửi lại phải trả quyền về đúng đó (MHT-06).
  export async function holdDoc(
    doc: DocTarget,
    kept: WritingSeat | null,
  ): Promise<DocHold | null> {
    while (alive && (exclusive ?? handing) !== null)
      await (exclusive ?? handing)?.catch(() => undefined);
    if (!alive) return { seat: null, release: () => undefined };
    let free = () => {};
    const held = new Promise<void>((resolve) => (free = resolve));
    exclusive = held;
    const unlock = () => {
      if (exclusive === held) exclusive = null;
      free();
    };
    const frameId = current.editFrameId;
    let seat: WritingSeat | null = null;
    if (frameId !== null && docKey(doc) === editKey) {
      await editPane?.settle();
      seat = { frameId, point: editPane?.writingPoint() ?? null };
      if (!(await endActiveSession())) {
        unlock();
        return null;
      }
    } else if (frameId === null && kept !== null) {
      const frame = frames.find(({ id }) => id === kept.frameId);
      if (frame && docKey(targetOf(frame)) === docKey(doc)) seat = kept;
    }
    if (seat === null) return { seat, release: unlock };
    const { frameId: home, point } = seat;
    return {
      seat,
      release: () => {
        // Trả quyền trước lượt vẽ kế, để khung dựng lại là khung đang sửa chứ không đọc bài ở chế độ chỉ đọc.
        if (alive && current.editFrameId === null)
          setSpace(takeEdit(current, home));
        // Bài đã dời thì khung của nó dựng lại ở lượt vẽ kế, mới nhận được chỗ đang viết.
        void tick().then(() => {
          if (alive) {
            if (point) panes.get(home)?.continueAt(point);
            // Yêu cầu xin quyền đã chờ trong lúc giữ chạy sau lượt này nên thắng.
            void handOver(handover.resume());
          }
          unlock();
        });
      },
    };
  }

  // Bài vừa đổi tên hay đổi loại từ nơi khác: đọc lại chỗ của nó và số Chương.
  export function rereadDoc(doc: DocTarget): void {
    void loadPlace(doc);
    chapterReads += 1;
  }

  $effect(() => {
    const opening = version;
    untrack(() => {
      if (searchArrival) void openArrival(searchArrival);
      else
        void askEdit(openTarget).then((done) => {
          if (done) viewDoc(target);
        });
      requested = opening;
    });
  });

  // Mở kết quả vừa chọn ở Tìm kiếm (phiếu P-F39): app tự chọn chỗ, không hỏi. Khung của Chương đang viết không mở được
  // thì kết quả vẫn có chỗ.
  async function openArrival({ opening, writing }: SearchArrival) {
    const result = resultFrame(opening);
    const size = studioTabs?.areaSize() ?? { width: 0, height: 0 };
    await askEdit((now) =>
      placeResult(now, writing && docFrame(writing), result, size),
    );
    placed(opening);
  }

  function placed(opening: SearchOpenTarget) {
    if (!alive) return;
    const frame = findHeld(current, resultFrame(opening))?.frame;
    onsearchplaced(frame?.id ?? null, opening);
    viewDoc(opening.target);
    if (!frame || frame.id === current.editFrameId) return;
    // Khung đang viết nhận tiêu điểm ở khung hình kế, lúc phiên viết mở xong: đọc kết quả thì tiêu điểm ở khung của nó.
    globalThis.requestAnimationFrame(() => {
      globalThis.requestAnimationFrame(() => {
        if (alive)
          globalThis.document
            .querySelector<HTMLElement>(
              `[data-frame="${frame.id}"] [data-frame-body]`,
            )
            ?.focus({ preventScroll: true });
      });
    });
  }

  // «Mở bản chính hiện tại» ở khung mốc cũ chỉ đổi khung đó; bài đã có khung khác thì tới khung kia.
  async function openTip(
    frameId: string,
  ): Promise<TargetResult["status"] | undefined> {
    const frame = findFrame(current, frameId)?.frame;
    const opening = frame && openingOf(frame);
    if (!opening) return;
    const found = await onopenmain(opening);
    if (found === undefined || typeof found === "string") return found;
    if (!alive || !findFrame(current, frameId)) return;
    tip = found;
    await askEdit((now) => {
      const doc = docFrame(found.target);
      const held = findHeld(now, doc)?.frame;
      if (!held && findFrame(now, frameId)?.frame.role !== "main")
        return showCurrent(now, frameId);
      return held && held.role !== "main"
        ? revealFrame(
            now,
            held.id,
            studioTabs?.areaSize() ?? { width: 0, height: 0 },
          )
        : placeDoc(now, doc);
    });
    placed(found);
    tip = null;
  }

  function register(frameId: string, api: DocPaneApi): () => void {
    panes.set(frameId, api);
    return () => {
      if (panes.get(frameId) === api) panes.delete(frameId);
    };
  }

  // Gợi ý bản thảo ở ô trống chỉ cần khi có hơn một khung hoặc còn ô trống.
  const crowded = $derived(
    current.tabs.length > 1 ||
      frames.length > 1 ||
      current.tabs[0]?.layout !== "one",
  );
  const mainHome = $derived.by(() => {
    if (!mainTarget) return null;
    const home = places.get(mainKey);
    return home
      ? { context_id: mainTarget.context_id, volume_id: home.volume_id }
      : null;
  });
  // Chương của các Truyện đang có khung, theo ngữ cảnh và Truyện.
  let chapters = $state.raw<ReadonlyMap<string, readonly Chapter[]>>(new Map());
  let chapterErrors = $state.raw<ReadonlyMap<string, AppError>>(new Map());
  // Tăng thì đọc lại danh sách Chương, dù tập Truyện không đổi.
  let chapterReads = $state(0);
  let volumes = $state.raw<ReadonlyMap<string, readonly Volume[]>>(new Map());
  let drafts = $state.raw<readonly Draft[]>([]);
  const chapterKey = (context: string, story: string) =>
    JSON.stringify([context, story]);
  // Chuỗi để lượt đọc chỉ chạy lại khi tập Truyện đổi thật.
  const storyKeys = $derived(
    JSON.stringify(
      [
        ...new Set(
          frames.flatMap((frame) => {
            const home = places.get(docKey(targetOf(frame)));
            // Bản thảo trong Truyện cũng cần: cột Timeline phải biết Truyện đã có Chương chưa.
            return home && home.story_id !== null
              ? [chapterKey(targetOf(frame).context_id, home.story_id)]
              : [];
          }),
        ),
      ].sort(),
    ),
  );
  const homeKey = $derived(JSON.stringify(mainHome));

  // Khung vừa mở lấy ngay tên đã biết; lượt đọc khi mở xong thay bằng tên mới nhất.
  $effect.pre(() => {
    const docs = frames.map(targetOf);
    if (mainTarget) docs.push(mainTarget);
    untrack(() => {
      for (const key of docs.map(docKey)) {
        const known = knownPlaces.get(key);
        if (known && !places.has(key)) places.set(key, known);
      }
    });
  });

  // Đọc lỗi thì khung chỉ thiếu số Chương và gợi ý; cột Cảnh của bản thảo báo lỗi đó, lỗi mở Doc đã có chỗ hiện riêng.
  $effect(() => {
    void version;
    void chapterReads;
    void storySettingsVersion();
    const keys = JSON.parse(storyKeys) as string[];
    let stopped = false;
    void Promise.all(
      keys.map(async (key) => {
        const [context_id, story_id] = JSON.parse(key) as [
          DocTarget["context_id"],
          StoryId,
        ];
        let error: AppError | null = null;
        const [listed, story] = await Promise.all([
          commands
            .libChapterList({
              story_id,
              context_id,
              scope: "story",
              volume_id: null,
            })
            .catch((reason: unknown) => {
              error = asAppError(reason);
              return null;
            }),
          commands.libStoryGet({ story_id }).catch(() => null),
        ]);
        return {
          key,
          error: error as AppError | null,
          chapters: listed?.chapters ?? [],
          volumes: story?.volumes ?? [],
        };
      }),
    ).then((lists) => {
      if (stopped) return;
      chapters = new Map(lists.map((list) => [list.key, list.chapters]));
      volumes = new Map(lists.map((list) => [list.key, list.volumes]));
      chapterErrors = new Map(
        lists.flatMap(({ key, error }) => (error ? [[key, error]] : [])),
      );
    });
    return () => {
      stopped = true;
    };
  });

  $effect(() => {
    void version;
    void chapterReads;
    const home = JSON.parse(homeKey) as typeof mainHome;
    if (!crowded || home === null) return;
    let stopped = false;
    void commands
      .libDraftList({ ...home, offset: 0, limit: null })
      .catch(() => null)
      .then((res) => {
        if (!stopped) drafts = res?.drafts ?? [];
      });
    return () => {
      stopped = true;
    };
  });

  const storyIds = $derived(
    (JSON.parse(storyKeys) as string[])
      .map((key) => (JSON.parse(key) as [string, string])[1])
      .join(" "),
  );
  const quoteStyleOf = storyQuotes(
    untrack(() => commands),
    () => storyIds,
    () => version,
  );

  function chapterNames(chapter: Pick<Chapter, "title" | "chapter_no">) {
    const title = chapter.title || t("library.chapter.untitled");
    return {
      title,
      label:
        chapter.chapter_no === null
          ? title
          : `${t("library.chapter.number", { number: chapter.chapter_no })} · ${title}`,
    };
  }

  // Doc gợi ý ở ô trống: Chương liền trước, liền sau của khung Chính, rồi bản thảo cùng chỗ chứa, mới sửa trước.
  const documents = $derived.by<NewFrame[]>(() => {
    if (!mainTarget) return [];
    const { context_id, doc_id } = mainTarget;
    const home = places.get(mainKey);
    const list =
      home?.kind === "chapter"
        ? (chapters.get(chapterKey(context_id, home.story_id)) ?? [])
        : [];
    const at = list.findIndex((chapter) => chapter.doc_id === doc_id);
    const beside = at < 0 ? [] : [list[at - 1], list[at + 1]];
    return [
      ...beside.flatMap((chapter) =>
        chapter?.doc_id
          ? [{ docId: chapter.doc_id, ...chapterNames(chapter) }]
          : [],
      ),
      ...drafts
        .toSorted((a, b) => b.updated_utc_ms - a.updated_utc_ms)
        .map((draft) => {
          const name = draft.title || draftStandIn(draft.first_line);
          return { docId: draft.doc_id, title: name, label: name };
        }),
    ].map((doc) => ({ ...doc, contextId: context_id, role: "side" as const }));
  });

  function namesOf(frame: Frame): Pick<Frame, "title" | "label"> {
    const doc = targetOf(frame);
    const home = places.get(docKey(doc));
    if (!home) return frame;
    if (frame.snapshot) {
      const names = namesOf({ ...frame, snapshot: undefined });
      return {
        title: `${names.title} · ${frame.snapshot.name}`,
        label: `${names.label} · ${frame.snapshot.name}`,
      };
    }
    if (home.kind === "chapter") {
      const listed = chapters
        .get(chapterKey(doc.context_id, home.story_id))
        ?.find((chapter) => chapter.doc_id === doc.doc_id);
      return chapterNames({
        title: home.title,
        chapter_no: listed?.chapter_no ?? null,
      });
    }
    const name =
      home.title || draftStandIn(panes.get(frame.id)?.openingLine() ?? "");
    return { title: name, label: name };
  }

  // Dòng nhỏ và tên bài ở đầu giấy, chân khung (A0 `.pk`, `.ff`); chưa đọc được chỗ của Doc thì chưa hiện.
  function paperOf(frame: Frame) {
    const doc = targetOf(frame);
    const home = places.get(docKey(doc));
    if (!home) return null;
    const { title } = namesOf(frame);
    const list =
      home.kind === "chapter"
        ? (chapters.get(chapterKey(doc.context_id, home.story_id)) ?? [])
        : [];
    const listed = list.find(({ doc_id }) => doc_id === doc.doc_id);
    const number = listed?.chapter_no;
    const chapter =
      home.kind === "draft"
        ? t("studio.paper.draft")
        : typeof number === "number"
          ? t("library.chapter.number", { number })
          : null;
    const story = home.story_title || t("library.story.untitled");
    const volume =
      home.volume_title === null
        ? null
        : home.volume_title || t("library.story.volume_untitled");
    const place =
      volume === null
        ? story
        : t("library.cover.crumb", { parent: story, name: volume });
    return {
      head: {
        kicker:
          home.story_id === null
            ? t("studio.paper.independent")
            : [place, chapter].filter((part) => part !== null).join(" · "),
        title,
        standIn: home.title === "",
      },
      // Đường dẫn trên dải khung cửa sổ, đoạn cuối là tên (phiếu P-F63).
      path: (home.kind === "chapter"
        ? [story, volume, chapter, title]
        : [home.story_id === null ? chapter : story, title]
      ).filter((part) => part !== null),
      foot: t("studio.paper.foot", { doc: chapter ?? title }),
      // Theo thứ tự kể, không theo số của Chương: Truyện bắt đầu từ Chương 41 vẫn là «1 / 20».
      position:
        typeof listed?.position_no === "number"
          ? t("studio.paper.position", {
              number: listed.position_no,
              count: list.filter(({ position_no }) => position_no !== null)
                .length,
            })
          : "",
    };
  }

  function namingOf(doc: DocTarget) {
    const home = places.get(docKey(doc));
    return home
      ? {
          place: home,
          onrenamed: (renamed: DocTarget, named: LibDocPlaceGetRes) =>
            keepPlace(docKey(renamed), named),
        }
      : null;
  }

  $effect(() => {
    const named = allFrames.reduce(
      (now, frame) => nameFrame(now, frame.id, namesOf(frame)),
      current,
    );
    if (named !== current) untrack(() => onspace(named));
  });

  // ---------- nơi đang viết, cho ray công cụ và thanh nổi (phiếu P-B48) ----------

  const allTools = realFeatureViews("tool");
  const NO_PARAMS = new URLSearchParams();
  // Khung nhận focus sau cùng.
  let focusedId = $state<string | null>(null);
  const seen = (id: string | null | undefined) =>
    id && panes.get(id)?.isShown() ? id : undefined;
  // Mở một màn thì mọi khung bị ẩn: vẫn là khung vừa dùng, không lùi về bản chính (phiếu P-E42).
  const stillOpen = (id: string | null | undefined) =>
    frames.some((frame) => frame.id === id && !panes.get(frame.id)?.isShown())
      ? (id ?? undefined)
      : undefined;
  const noneShown = $derived(
    frames.every(({ id }) => !panes.get(id)?.isShown()),
  );
  const nearId = $derived(
    seen(focusedId) ??
      seen(current.editFrameId) ??
      (noneShown
        ? (stillOpen(focusedId) ?? stillOpen(current.editFrameId))
        : undefined) ??
      mainFrame?.id,
  );
  // Không còn khung nào thì về Doc của địa chỉ.
  const near = $derived.by(() => {
    const frame = frames.find(({ id }) => id === nearId);
    return frame ? targetOf(frame) : target;
  });

  // Ray chỉ hiện công cụ đang bật ở Truyện đang viết (phiếu P-F14). Chưa đọc được thì giữ nút: bảng tự nói tính năng
  // đang tắt.
  const nearStory = $derived(places.get(docKey(near))?.story_id ?? null);
  const nearKnown = $derived(places.has(docKey(near)));
  // Đang đọc chỗ của tài liệu kế thì giữ điều đã báo.
  $effect(() => {
    if (nearKnown) onstory(nearStory);
  });
  $effect(() => () => onstory(undefined));
  let toolsOff = $state.raw<ReadonlySet<string>>(new Set());
  $effect(() => {
    const id = nearStory;
    const keys = allTools.flatMap(({ feature }) => (feature ? [feature] : []));
    if (id === null || keys.length === 0) {
      toolsOff = new Set();
      return;
    }
    let active = true;
    void features.read({ kind: "story", id }, keys).then(
      (enabled) => {
        if (active) toolsOff = new Set(keys.filter((key) => !enabled[key]));
      },
      () => {
        if (active) toolsOff = new Set();
      },
    );
    return () => {
      active = false;
    };
  });
  const tools = $derived(
    allTools.filter(({ feature }) => !feature || !toolsOff.has(feature)),
  );
  const toolMemory = railMemory(appCommands());

  // Bấm vào bài chỉ đọc không đưa focus vào khung đó, nên cú bấm cũng tính.
  function noteFocus(event: Event) {
    const id =
      event.target instanceof Element
        ? event.target.closest<HTMLElement>("[data-frame]")?.dataset.frame
        : undefined;
    if (id !== undefined) focusedId = id;
  }

  // ---------- Tập trung (phiếu P-E87) ----------

  const shownTab = $derived(tabOnScreen(current));
  // Khung chứa màn (hồ sơ Wiki, P-F15) không phải bài viết, nên không bao giờ là khung duy nhất còn hiện.
  const focusFrames = $derived(shownTab.frames.filter(({ screen }) => !screen));
  // Tab là một màn hoặc còn trống thì không có Tập trung.
  const canFocusMode = $derived(
    shownTab.viewId === null && focusFrames.length > 0,
  );
  // Khung được chọn để xem; không nằm ở tab đang mở thì tính lại: khung đang sửa, rồi khung có focus.
  let viewedChoice = $state<string | null>(null);
  const viewedId = $derived.by(() => {
    const holds = (id: string | null) =>
      focusFrames.some((frame) => frame.id === id) ? id : null;
    return (
      holds(viewedChoice) ??
      holds(current.editFrameId) ??
      holds(focusedId) ??
      focusFrames[0]?.id ??
      null
    );
  });
  const solo = $derived(focusing && canFocusMode ? viewedId : null);
  const soloPane = $derived(solo === null ? undefined : panes.get(solo));
  // Câu báo cho trình đọc màn hình.
  let focusSaid = $state("");
  const focusHold = new FocusHold();
  let focusTurn: Promise<void> = Promise.resolve();

  const viewedArea = () =>
    work?.querySelector<HTMLElement>(
      `[data-frame="${viewedId}"] [data-frame-body]`,
    );
  $effect(() => {
    const area = solo === null ? null : viewedArea();
    if (area) focusHold.viewed(area);
  });

  function focusView(): FocusView | null {
    const area = viewedArea();
    if (!area || viewedId === null || !canFocusMode) return null;
    const shown = panes.get(viewedId);
    return {
      area,
      editor: shown?.editor() ?? null,
      covered: () => shown?.coveredTop() ?? 0,
    };
  }

  // Bấm nhanh nhiều lần thì từng lượt chạy xong mới tới lượt kế, để mỗi lượt đo trên bố cục đã yên.
  function setFocusMode(on: boolean): Promise<void> {
    const turn = focusTurn.then(async () => {
      if (!alive || focusing === on || (on && !canFocusMode)) return;
      if (on) {
        const inTab = (id: string | null) =>
          focusFrames.some((frame) => frame.id === id);
        viewedChoice = inTab(current.editFrameId) ? current.editFrameId : null;
        if (viewedChoice === null && inTab(focusedId)) viewedChoice = focusedId;
        await focusHold.enter(
          focusView(),
          work?.querySelectorAll<HTMLElement>("[data-frame-body]") ?? [],
          () => onfocusing(true),
        );
      } else await focusHold.leave(focusView(), () => onfocusing(false));
      if (!alive) return;
      focusSaid = t(on ? "studio.focus.entered" : "studio.focus.left");
      // Nơi đang giữ focus vừa bị cất, hoặc nút thoát vừa biến mất.
      const { activeElement, body } = globalThis.document;
      if (
        !activeElement ||
        activeElement === body ||
        activeElement.closest("[inert]")
      )
        studioTabs?.focusWriting(viewedId);
    });
    focusTurn = turn.catch(() => undefined);
    return turn;
  }

  // Chương vừa mở là khung đang xem, kể cả khi nó đã mở sẵn ở khung chỉ xem.
  function viewDoc(doc: DocTarget) {
    if (!focusing) return;
    focusHold.dropLead();
    viewedChoice = findDoc(current, doc.doc_id)?.frame.id ?? null;
  }

  $effect(() => {
    if (focusing && !canFocusMode) void setFocusMode(false);
  });

  function focusKeys(event: KeyboardEvent) {
    // Lớp mở sẵn rồi bị cất cùng các thanh thì vẫn còn trên trang; chỉ lớp nhìn thấy được mới giữ phím.
    const { body } = globalThis.document;
    const overlay = firstSeen(body, 'dialog[open], [role="menu"]');
    // Đang ghép chữ thì Windows báo `key` là «Process»; đổi chế độ không chạm vào từ đang ghép.
    if (
      chordOf(event) === DEFAULT_BINDINGS.focus_mode ||
      (event.isComposing && event.code === DEFAULT_BINDINGS.focus_mode)
    ) {
      event.preventDefault();
      if (!event.repeat && !overlay) void setFocusMode(!focusing);
      return;
    }
    // Esc đóng thứ đang mở trước. Xét trạng thái đang mở ở bước bắt sự kiện, nên không phụ thuộc bộ nghe nào gắn trước.
    if (!focusing || event.key !== "Escape" || isComposing(event)) return;
    // Lớp nổi đang mở (`Floating`, như ô ghi ý) tự nhận Esc; thanh nổi của vùng chọn do `closeTopLayer` đóng.
    // Nhãn nổi của nút (`iconTip`) không nhận Esc nên không tính.
    if (
      overlay ||
      firstSeen(
        body,
        ":popover-open:not([data-selection-bar], [data-icon-tip])",
      )
    )
      return;
    // Ô đổi tên trên giấy (P-F63) cũng tự nhận Esc để bỏ chữ đang sửa.
    if (
      event.target instanceof HTMLInputElement &&
      event.target.closest("[data-paper-name]")
    )
      return;
    event.preventDefault();
    event.stopPropagation();
    if (event.repeat) return;
    if (!soloPane?.closeTopLayer()) void setFocusMode(false);
  }

  function captureKeys(event: KeyboardEvent) {
    focusKeys(event);
    paletteKeys(event);
  }

  // ---------- vùng ngoài các khung cho F6 (phiếu P-F03) ----------

  let work = $state<HTMLElement>();
  const firstSeen = (region: HTMLElement, selector: string) =>
    Array.from(region.querySelectorAll<HTMLElement>(selector)).find((item) =>
      item.checkVisibility({ visibilityProperty: true }),
    );
  // Thanh điều hướng thuộc vỏ của app nên tìm trên trang.
  const regionsBefore: readonly FocusRegion[] = [
    {
      root: () =>
        globalThis.document.querySelector<HTMLElement>("nav[data-position]"),
      stop: (region) =>
        firstSeen(region, "[aria-current]") ?? firstSeen(region, "a[href]"),
    },
  ];
  const regionsAfter: readonly FocusRegion[] = [
    {
      root: () => work?.querySelector<HTMLElement>(":scope > aside"),
      stop: (region) =>
        firstSeen(region, '[data-tool-button][aria-pressed="true"]') ??
        firstSeen(region, "nav button"),
    },
    {
      root: () =>
        globalThis.document.querySelector<HTMLElement>("[data-status-bar]"),
      stop: (region) => firstSeen(region, "button:not(:disabled)"),
    },
  ];

  // Đang mở trên màn thì thôi; đang ở tab khác thì tới tab đó; chưa mở thì mở như một Doc mới.
  async function showDoc(doc: DocTarget): Promise<boolean> {
    const open = frames.find(
      (frame) => docKey(targetOf(frame)) === docKey(doc),
    );
    if (open && panes.get(open.id)?.isShown()) return true;
    const tab = open && findFrame(current, open.id)?.tab;
    if (tab && tab.id !== current.activeId) {
      setSpace(activateTab(current, tab.id));
      return true;
    }
    return askEdit((now) => placeDoc(now, docFrame(doc)));
  }

  provideStudio({
    get target() {
      return near;
    },
    get editor() {
      return nearId === undefined
        ? null
        : (panes.get(nearId)?.editor() ?? null);
    },
    get writing() {
      const frame = frames.find(({ id }) => id === current.editFrameId);
      return frame && formatEditor
        ? { target: targetOf(frame), editor: formatEditor.editor }
        : null;
    },
    homeOf(doc) {
      const place = places.get(docKey(doc)) ?? null;
      const key =
        place !== null && place.story_id !== null
          ? chapterKey(doc.context_id, place.story_id)
          : null;
      return {
        place,
        error: placeErrors.get(docKey(doc)) ?? null,
        // Tên vừa đổi ở đầu trang có trong chỗ của Doc trước khi danh sách được đọc lại.
        chapters:
          (key !== null &&
            chapters.get(key)?.map((chapter) => {
              const { context_id } = doc;
              const named =
                chapter.doc_id &&
                places.get(docKey({ context_id, doc_id: chapter.doc_id }));
              return named ? { ...chapter, title: named.title } : chapter;
            })) ||
          null,
        chaptersError: (key !== null && chapterErrors.get(key)) || null,
        volumes: (key !== null && volumes.get(key)) || [],
        openingLine:
          place?.kind === "draft" && !place.title
            ? panes
                .get(
                  frames.find(
                    (frame) => docKey(targetOf(frame)) === docKey(doc),
                  )?.id ?? "",
                )
                ?.openingLine()
            : undefined,
      };
    },
    retryHome(doc) {
      if (placeErrors.has(docKey(doc))) void loadPlace(doc);
      else chapterReads += 1;
    },
    save: () =>
      editPane?.save() ?? Promise.reject(new Error("No frame is being edited")),
    show: showDoc,
  });
  provideChecksHost({
    get target() {
      return statusTarget ?? target;
    },
    get editor() {
      return statusPane?.editor() ?? null;
    },
    // Như `DocPane` đặt cho vùng viết.
    get lang() {
      return statusPane?.openedDoc()?.language_tag ?? pageLanguage();
    },
    get chapterLength() {
      return status.chapterLength;
    },
    get place() {
      return places.get(docKey(statusTarget ?? target)) ?? null;
    },
    get placeError() {
      return placeErrors.get(docKey(statusTarget ?? target)) ?? null;
    },
    retryPlace: () => void loadPlace(statusTarget ?? target),
    get readOnly() {
      return readOnly;
    },
  });
  const scenes = new SceneBook(untrack(() => commands));
  provideSceneBook(scenes);

  // Tô đoạn bằng đúng cách của cột Timeline (phiếu P-F26).
  $effect(() => {
    if (!sceneOpening) return;
    const { target: doc, scene } = sceneOpening;
    const { chapter_id, scene_id } = scene;
    untrack(() => {
      scenes.pick(chapter_id, scene_id);
      void scenes.load({
        context_id: doc.context_id,
        chapter_id,
        volume_id: null,
      });
    });
    // Nút «Bỏ tô» nằm ở cột; cột đang đóng thì bấm hay gõ vào bài là bỏ tô.
    const page = globalThis.document;
    const drop = ({ target: at }: Event) => {
      if (!(at instanceof Element) || !at.closest(".ProseMirror")) return;
      if (!page.querySelector("[data-scene-panel]"))
        scenes.pick(chapter_id, null);
      stop();
    };
    const stop = () => {
      page.removeEventListener("pointerdown", drop, true);
      page.removeEventListener("beforeinput", drop, true);
    };
    page.addEventListener("pointerdown", drop, true);
    page.addEventListener("beforeinput", drop, true);
    return () => {
      stop();
      // Rời bài khi chưa bấm vào bài: sau lượt này không còn gì gỡ chỗ tô (phiếu P-F71).
      const { picked } = scenes;
      if (
        picked?.chapterId === chapter_id &&
        picked.key === scene_id &&
        !page.querySelector("[data-scene-panel]")
      )
        scenes.pick(chapter_id, null);
    };
  });

  // ---------- phiên bản (phiếu P-E25) ----------

  // Lượt ghi của màn khác làm đổi chữ trong bài đang mở (phiếu P-F21, ca 5): lưu và khép phiên trước, ghi, rồi mở lại
  // đúng khung ở bản mới. Trình soạn dựng lại nên Ctrl+Z không lùi qua lượt thay.
  onMount(() =>
    registerOutsideWrite(async (run, changedDocs) => {
      while (exclusive !== null) await exclusive.catch(() => undefined);
      await handover.settled();
      return runExclusive(async () => {
        const writing = hasActiveSession();
        if (writing) {
          const editing = editPane;
          await editing?.settle();
          // Chưa lưu được chữ đang gõ thì chưa ghi gì.
          // eslint-disable-next-line @typescript-eslint/only-throw-error -- Lỗi lưu là AppError của lõi.
          if (!(await endActiveSession())) throw editing?.saveError();
        }
        try {
          const result = await run();
          for (const doc of changedDocs(result))
            for (const frame of frames)
              if (docKey(targetOf(frame)) === docKey(doc)) {
                leaveSearch(doc);
                panes.get(frame.id)?.textReplaced(doc.edits);
              }
          return result;
        } finally {
          if (writing) await handover.resume();
        }
      });
    }),
  );

  const editKey = $derived.by(() => {
    const doc = editedDoc(current);
    return doc ? docKey(doc) : "";
  });
  const editingPane = (doc: DocTarget) =>
    docKey(doc) === editKey ? editPane : undefined;

  // Khung của Doc đang hiện bản khác với bản đang viết (phiếu P-F46, ca 12c).
  const behindFrame = (doc: DocTarget) =>
    frames.find(
      (frame) =>
        docKey(targetOf(frame)) === docKey(doc) &&
        panes.get(frame.id)?.isBehind(),
    );

  // Khép phiên, rồi mở lại đúng khung đó ở bản đang viết. `frameId`: khung chưa giữ quyền sửa, mở lại thì nhận.
  const versionPane = (pane: DocPaneApi, doc: DocTarget, frameId?: string) => ({
    shownVersionId: () => pane.openedDoc()?.version_id,
    caret: () => pane.caret(),
    async endSession(keepMark: boolean) {
      await pane.settle();
      if (!(await endActiveSession())) return false;
      if (!keepMark) return true;
      try {
        const { checkpoints } = await answered(commands.verList(doc));
        const saved = pane.revisionId();
        if (!checkpoints.some(({ revision_id }) => revision_id === saved))
          await pane.markSaved();
        return true;
      } catch (reason) {
        // Chưa giữ được bản cũ thì chưa khôi phục; phiên đã khép nên mở lại đúng bài. Lỗi và Thử lại do `LiveVersions`
        // báo.
        await handover.resume();
        throw reason;
      }
    },
    reopen() {
      leaveSearch(doc);
      pane.openWorkingNext();
      return frameId === undefined
        ? handover.resume()
        : handover.request((now) => takeEdit(now, frameId));
    },
  });
  const behindPane = (doc: DocTarget) => {
    const frame = moving === null ? behindFrame(doc) : undefined;
    const pane = frame && panes.get(frame.id);
    return pane ? versionPane(pane, doc, frame.id) : null;
  };

  // Ghi phiên bản cũng dời điểm Viết tiếp của không gian: báo vỏ như một lượt lưu bền (phiếu P-E68).
  const versionCommands = {
    ...untrack(() => commands),
    async edResumeSet(req: EdResumeSetReq) {
      const res = await commands.edResumeSet(req);
      if (req.scope.kind === "space") onwrite(req.point.target);
      return res;
    },
    // Đặt bản chính không mở lại khung, nên rời kết quả ngay ở đây.
    async verSetMain(req: VerSetMainReq) {
      const res = await commands.verSetMain(req);
      leaveSearch(req);
      return res;
    },
  };
  const versionBook = new LiveVersions({
    commands: versionCommands,
    readOnly: () => readOnly,
    pane(doc) {
      // Quyền sửa đang chuyển sang khung khác thì chưa ghi: hai việc cùng khép và mở phiên.
      const pane = moving === null ? editingPane(doc) : undefined;
      if (pane?.openedDoc()?.can_edit) return versionPane(pane, doc);
      // Không khung nào đang sửa thì lượt ghi chép hay ghi vào đúng bản trên màn.
      return current.editFrameId === null ? behindPane(doc) : null;
    },
    behind: behindPane,
    exclusive: runExclusive,
    async save(doc) {
      await editingPane(doc)?.save();
    },
    openFrame(doc, snapshot) {
      studioTabs?.requestFrame({
        docId: doc.doc_id,
        contextId: doc.context_id,
        title: snapshot.name,
        label: snapshot.name,
        role: "side",
        snapshot,
      });
    },
    focus(doc) {
      editingPane(doc)?.editor()?.commands.focus();
    },
  });

  // Đóng khung mốc hay So sánh thì về nút đã mở nó (A24 mục 9 «Đóng về hàng»).
  function focusOpener({ snapshot }: Frame): boolean {
    // Đang Tập trung thì cột chứa nút đó đã cất, không nhận được tiêu điểm.
    if (focusing) return false;
    const button =
      snapshot?.opener && openerButton(globalThis.document, snapshot.opener);
    button?.focus();
    button?.scrollIntoView({ block: "nearest" });
    return button !== undefined;
  }

  provideLiveVersions(versionBook);

  // Khung chỉ đọc cần biết chỗ trống cạnh Chương, nên đợi Chương hiện xong (phiếu P-F46, ca 1). Mỗi lượt bấm mở một lần.
  // Chương vừa dựng còn đặt con trỏ vào bài ở khung hình kế: chạy sau lượt ấy, để khung bản cũ giữ focus (HD-539).
  let openedSaved: SavedOpening | null = null;
  $effect(() => {
    const opening = savedOpening;
    if (opening === null || opening === openedSaved) return;
    if (docKey(opening.target) !== mainKey || !pane?.openedDoc()) return;
    openedSaved = opening;
    globalThis.requestAnimationFrame(() => {
      globalThis.requestAnimationFrame(() => {
        if (alive && docKey(opening.target) === mainKey)
          void versionBook.openSaved(opening.target, opening);
      });
    });
  });
  onMount(() => () => versionBook.leave());

  // Doc cần danh sách phiên bản: khung cột đang nói tới, khung đang sửa, và khung có mốc đang mở.
  const versionKeys = $derived(
    JSON.stringify(
      [
        ...new Set([
          docKey(near),
          ...(editKey ? [editKey] : []),
          ...allFrames.flatMap((frame) =>
            frame.snapshot ? [docKey(targetOf(frame))] : [],
          ),
        ]),
      ].sort(),
    ),
  );
  $effect(() => {
    const keys = JSON.parse(versionKeys) as string[];
    // Đọc lại khi có lượt lưu mới hoặc khung mở bản khác.
    void editPane?.savedAt();
    void editPane?.openedDoc()?.revision_id;
    untrack(() => {
      if (versionBook.writing) return;
      for (const key of keys) {
        const [context_id, doc_id] = JSON.parse(key) as [
          DocTarget["context_id"],
          DocTarget["doc_id"],
        ];
        void versionBook.load({ context_id, doc_id });
      }
    });
  });
  $effect(() => {
    void editKey;
    void readOnly;
    return () => versionBook.dropUndo();
  });

  // Mở từ mục lục thì khung hiện bản chính chỉ đọc, còn chỗ viết ở bản khác: tác giả chọn bản để viết.
  const otherWorking = $derived.by(() => {
    const frame = behindFrame(near);
    const doc = frame && panes.get(frame.id)?.openedDoc();
    if (!doc || versionBook.writing || moving !== null) return null;
    const list = versionBook.listOf(near);
    const working = list && versionOf(list, workingVersionId(list) ?? "");
    const shown = list && versionOf(list, doc.version_id);
    return working && shown && working !== shown
      ? { frameId: frame.id, working, shown }
      : null;
  });

  // Đang Tập trung đúng vào khung ấy.
  const choosesVersion = $derived(
    otherWorking !== null && solo === otherWorking.frameId,
  );

  function openWorking(frameId: string) {
    leaveSearch(near);
    panes.get(frameId)?.openResumeNext();
    void askEdit((now) => takeEdit(now, frameId));
  }
  let quickIdea = $state<{ show(): Promise<void> }>();
  let canQuickIdea = $state(false);
  // Kho chỉ đọc: lệnh còn trong ⋯ nhưng mờ, kèm lý do (phiếu P-F45, hàng 20).
  let quickIdeaLocked = $state(false);

  // ---------- đầu trang ----------

  // Khung mà dải khung cửa sổ ghi tên và menu ⋯ tác động (phiếu P-F63): khung vừa viết của tab đang mở; tab đó chưa
  // có khung nào viết thì khung Chính, rồi khung đầu. Tab của Tìm kiếm, Timeline không có tài liệu.
  const activeTab = $derived(
    current.tabs.find(({ id }) => id === current.activeId),
  );
  const barFrame = $derived.by(() => {
    const cells = activeTab?.frames ?? [];
    const docs = cells.filter(({ snapshot }) => !snapshot);
    return (
      docs.find(({ id }) => id === current.editFrameId) ??
      docs.find(({ role }) => role === "main") ??
      // Không gian không còn bản chính thì bài chỉ mở để xem không đứng tên cho màn (Bảng ca, ca 9).
      (docs.length > 0 && mainFrame === null ? null : cells[0]) ??
      null
    );
  });
  const barTarget = $derived(barFrame ? targetOf(barFrame) : null);
  const barKey = $derived(barTarget ? docKey(barTarget) : "");
  const barPane = $derived(barFrame ? panes.get(barFrame.id) : undefined);
  const barOpened = $derived(
    barFrame?.snapshot !== undefined || (barPane?.openedDoc() ?? null) !== null,
  );
  // Bản cũ chỉ chép và xuất được, nên không có chỗ để dời hay đổi thành Chương.
  const place = $derived(
    barFrame?.snapshot ? null : (places.get(barKey) ?? null),
  );
  const barPath = $derived.by<string[] | null>(() => {
    const view = tabViews.find(({ id }) => id === activeTab?.viewId);
    if (view) return [t(view.titleKey)];
    const path = barFrame && paperOf(barFrame)?.path;
    if (path) return path;
    return barFrame && !placeErrors.has(barKey)
      ? null
      : [t("studio.page.name")];
  });
  // Dải khung cửa sổ đổi tên cùng nhịp với màn, khi đã có cả số Chương (phiếu P-E79).
  $effect(() => onplace(paint.shown ? barPath : null));
  $effect(() => () => onplace(null));

  // Đủ phần của bản chính cho nhịp hiện đầu: vùng viết, tên, số Chương và số phiên bản. Phần nào lỗi thì không đợi.
  const mainPlace = $derived(places.get(mainKey) ?? null);
  const mainSettled = $derived.by(() => {
    if (!mainTarget || (pane?.openedDoc() ?? null) === null) return false;
    if (mainPlace === null) return placeErrors.has(mainKey);
    const { context_id } = mainTarget;
    return (
      (mainPlace.story_id === null ||
        chapters.has(chapterKey(context_id, mainPlace.story_id))) &&
      versionBook.listOf(mainTarget) !== undefined
    );
  });
  $effect(() => {
    if (mainSettled) settleMain();
  });

  // Nơi về tính theo bản chính, không theo khung đang viết hay tab đang mở.
  const mainStory = $derived(mainPlace?.story_id ?? null);
  const back = $derived(
    docOpener ??
      (mainStory !== null
        ? {
            href: storyHref(mainStory),
            label: t("studio.page.back_story"),
          }
        : { href: libraryHref, label: t("studio.page.back") }),
  );
  // Các khung hiện nội dung hiện hành của Chương đang viết.
  const openWritten = $derived.by(() => {
    if (!writingBack) return [];
    const key = docKey(writingBack.target);
    return allFrames.filter(
      (frame) =>
        !frame.screen && showsCurrent(frame) && docKey(targetOf(frame)) === key,
    );
  });
  // Khung Chính đang mở bài khác hay mốc cũ của chính bài đó, hoặc kết quả Tìm kiếm vừa đưa sang tab không có Chương
  // đang viết, hay đang che nó vì cửa sổ chỉ hiện một khung (P-F39).
  const backToWriting = $derived.by(() => {
    if (!writingBack || noMain) return null;
    if (docKey(writingBack.target) !== mainKey) return writingBack;
    // Chưa có gì để viết mà mở một mốc cũ thì bài đó không phải bài đang viết (hàng 1).
    if (openWritten.length === 0)
      return mainFrame?.openedBy === undefined ? null : writingBack;
    const { frames: seen } = tabOnScreen(current);
    const away = openWritten.every(
      (frame) =>
        !seen.includes(frame) || panes.get(frame.id)?.isShown() === false,
    );
    return away && seen.some(({ id }) => searchOpenings.has(id))
      ? writingBack
      : null;
  });
  // Lõi xuất Doc chính của Chương, nên bản dịch có dòng Xuất mà không bấm được; bản thảo thì không có dòng.
  const barChapter = $derived.by(() => {
    const home = places.get(barKey);
    return home?.kind === "chapter" ? home : null;
  });
  const canExport = $derived(
    barChapter !== null && barChapter.role_code === undefined,
  );
  const views = $derived(
    realFeatureViews().filter(({ id }) => !unavailableViews.has(id)),
  );
  // Hành trình viết tắt ở Thư viện thì không có tab để mở hộp.
  const canSetGoal = $derived(views.some(({ id }) => id === "journey"));
  // Hộp của đúng Truyện đang viết; tab cùng loại của Truyện khác không nhận (phiếu P-U13).
  function openGoal() {
    const story = writtenStory;
    if (story === null) return;
    studioTabs?.showView("journey");
    askForGoal({ story });
  }
  // Nháp rời chưa có phạm vi nào để đặt mục tiêu (ca 4b); Hành trình viết tắt ở Thư viện thì không nhắc tới mục tiêu.
  const goalNeedsStory = $derived(
    writingLoose &&
      viewsOff?.story === null &&
      !viewsOff.ids.includes("journey"),
  );
  const docMenuItems = $derived<MenuItem[]>([
    {
      id: "copy_markdown",
      label: t("studio.menu.copy_markdown"),
      detail: t("studio.menu.copy_markdown.detail"),
      heading: t("studio.menu.heading.doc", {
        title: barPath?.at(-1) ?? t("studio.page.title"),
      }),
    },
    {
      id: "copy_plain",
      label: t("studio.menu.copy_plain"),
      detail: t("studio.menu.copy_plain.detail"),
    },
    ...(barChapter !== null
      ? [
          {
            id: "export_markdown",
            label: t("studio.menu.export_markdown"),
            detail: t("studio.menu.export_markdown.detail"),
            disabled: !canExport,
          },
        ]
      : []),
    ...(place?.kind === "chapter" && canSetGoal
      ? [
          {
            id: "goal",
            label: t("journey.goal.open"),
            disabled: readOnly,
          },
        ]
      : place !== null && goalNeedsStory
        ? [
            {
              id: "goal",
              label: t("journey.goal.open"),
              detail: t("journey.goal.story_only"),
              disabled: true,
            },
          ]
        : []),
    // Lõi chỉ dời bản thảo ở Thư viện, nên bản thảo đã thuộc Truyện không có «Dời vào Truyện…».
    ...(place?.kind === "draft" && mainFrame?.oldRevision === undefined
      ? [
          ...(place.story_id === null
            ? [
                {
                  id: "move_draft",
                  label: t("studio.menu.move_draft"),
                  detail: t("studio.menu.move_draft.detail"),
                  disabled: readOnly,
                  separatorBefore: true,
                },
              ]
            : []),
          {
            id: "draft_to_chapter",
            label: t("library.promote.open"),
            detail: t("studio.menu.draft_to_chapter.detail"),
            disabled: readOnly,
            ...(place.story_id !== null ? { separatorBefore: true } : {}),
          },
        ]
      : []),
  ]);
  const sharedMenuItems = $derived<MenuItem[]>([
    // Tính năng tắt hay không khung nào sửa được thì không có lệnh này (phiếu P-E29).
    ...(canQuickIdea || quickIdeaLocked
      ? [
          {
            id: "quick_idea",
            label: t("idea_capture.quick.title"),
            separatorBefore: true,
            shortcut: t("idea_capture.quick.shortcut"),
            disabled: quickIdeaLocked,
            detail: quickIdeaLocked ? t("loi.vault.read_only") : undefined,
          },
        ]
      : []),
    ...(canFocusMode
      ? [
          {
            id: "focus_mode",
            label: t("studio.menu.focus"),
            separatorBefore: !canQuickIdea && !quickIdeaLocked,
            shortcut: DEFAULT_BINDINGS.focus_mode,
          },
        ]
      : []),
  ]);
  const stripMenu = $derived<StripMenu>({
    label: t(barOpened ? "studio.menu.label" : "studio_tabs.tab.menu"),
    items: barOpened ? docMenuItems : [],
    after: sharedMenuItems,
    onselect: handleDocMenu,
  });
  const showsResume = $derived(
    resumeCase !== null &&
      !resumeSaved &&
      resumeParagraph !== null &&
      resumeVersions !== undefined &&
      resumePane !== undefined,
  );
  const hasNotice = $derived(
    readOnly ||
      copyNotice !== null ||
      copyError !== null ||
      showsResume ||
      otherWorking !== null ||
      versionBook.failure !== null,
  );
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
  const exportTrouble = $derived(exportJob && jobTrouble(exportJob));
  const exportMessage = $derived.by(() => {
    if (!exportJob) return undefined;
    if (exportTrouble) return backupError(exportTrouble).message;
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
    // Cửa sổ có thể được yêu cầu đóng giữa lượt chuyển quyền: khung đang giữ quyền viết tiếp.
    const release = onCloseCancelled(() => {
      // Lượt ghi phiên bản đang chạy tự mở lại khung.
      if (exclusive === null) void handOver(handover.resume());
    });
    return () => {
      alive = false;
      release();
      handover.dispose();
      globalThis.removeEventListener(WINDOW_ACTIVATION, focusCloseDialog);
    };
  });

  // Hỏi tiến độ việc xuất nền theo chu kỳ `[goi] chu_ky_hoi_tien_do`. Lượt hỏi lỗi không nói gì về việc: bận thì hỏi
  // lại, còn lại thì dừng hỏi và để tác giả bấm «Kiểm tra lại» (phiếu P-E56).
  $effect(() => {
    void exportChecks;
    const jobId = exportPolling;
    const currentCommands = commands;
    if (jobId === null || exportMinimized) return;
    let stopped = false;
    let timeout: ReturnType<typeof globalThis.setTimeout> | undefined;
    let busyReads = 0;
    function pollLater(id: string) {
      timeout = globalThis.setTimeout(
        () => void poll(id),
        PARAMS.goi.chu_ky_hoi_tien_do,
      );
    }
    async function poll(id: string) {
      let status: VaultJobStatusRes;
      try {
        status = await currentCommands.vaultJobStatus({ job_id: id });
        busyReads = 0;
      } catch (reason) {
        if (stopped || exportJob?.jobId !== id) return;
        const checkError = asAppError(reason);
        busyReads += 1;
        if (readsAgain(checkError, busyReads)) pollLater(id);
        else exportJob = { ...exportJob, checkError };
        return;
      }
      // Đọc sau khi chờ: lệnh hủy có thể vừa ghi lỗi của nó vào thẻ.
      const current = exportJob;
      if (stopped || current?.jobId !== id) return;
      const conflicts = conflictingFiles(status.error);
      if (status.phase === "failed" && conflicts.length > 0) {
        replacePrompt = { ...current.intent, files: conflicts };
        replaceOpen = true;
        exportJob = null;
        return;
      }
      const active = status.phase === "queued" || status.phase === "running";
      exportJob = {
        ...current,
        status,
        checkError: null,
        cancelError: active ? current.cancelError : null,
      };
      if (active) pollLater(id);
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

  async function loadPlace(doc: DocTarget) {
    const key = docKey(doc);
    placeErrors.delete(key);
    try {
      const res = await commands.libDocPlaceGet({
        context_id: doc.context_id,
        doc_id: doc.doc_id,
      });
      if (alive) keepPlace(key, res);
    } catch (reason) {
      if (alive) placeErrors.set(key, asAppError(reason));
    }
  }

  // Nút «Thử lại» ở khung: đọc lại tên, hoặc chép lại Markdown vừa lỗi.
  function readNamesAgain(doc: DocTarget) {
    const key = docKey(doc);
    if (placeErrors.has(key)) void loadPlace(doc);
    if (markdownError?.key !== key) return;
    markdownError = null;
    if (key === barKey) void copyChapter("markdown");
  }

  // F2 khi con trỏ ở vùng viết của khung Chính, như phím ghi ở lệnh «Đổi tên» (phiếu P-F63). Khung khác không có ô tên.
  function renameKeys(event: KeyboardEvent) {
    if (
      event.key !== "F2" ||
      event.ctrlKey ||
      event.altKey ||
      event.shiftKey ||
      event.metaKey ||
      isComposing(event) ||
      !(event.target instanceof Element)
    )
      return;
    const frameId = event.target
      .closest(".ProseMirror")
      ?.closest<HTMLElement>("[data-frame]")?.dataset.frame;
    if (frameId === undefined || frameId !== mainFrame?.id) return;
    event.preventDefault();
    outsideFocus(() => pane?.rename());
  }

  // Ctrl+F, Ctrl+H của Chương thay cho tìm trong trang của WebView2, dù focus đang ở đâu trong màn (P-B74).
  // Tìm ở khung có focus, không có thì khung đang sửa rồi khung Chính; thay chỉ chạy ở khung đang sửa (P-B95).
  function findKeys(event: KeyboardEvent) {
    // Tab đang xem là một màn: màn đó tự nghe phím, thanh Tìm không mở ở Chương đang bị ẩn (phiếu P-F82).
    if (shownTab.viewId !== null) return;
    const key = event.key.toLowerCase();
    const focused =
      globalThis.document.activeElement?.closest<HTMLElement>("[data-frame]")
        ?.dataset.frame;
    const found =
      (focused === undefined ? undefined : panes.get(focused)) ??
      editPane ??
      pane;
    if (
      !event.ctrlKey ||
      event.shiftKey ||
      event.altKey ||
      (key !== "f" && key !== "h") ||
      !found?.canFind()
    )
      return;
    event.preventDefault();
    if (key === "h" && frames.length > 1 && found !== editPane) return;
    if (globalThis.document.querySelector("dialog[open]") === null)
      void found.find(key === "h");
  }

  // ---------- Bảng lệnh và Mở nhanh (phiếu P-B96) ----------

  const app = appCommands();
  // Hàm mà lệnh gọi của hai thành phần; tệp `.svelte` không cho eslint biết kiểu của hàm xuất.
  let toolRail = $state<{
    show(toolId: string): void;
  }>();
  let studioTabs = $state<{
    requestCloseFrame(frameId: string): void;
    runCommand(command: TabCommand, frameId: string | null): void;
    focusWriting(viewedId: string | null): void;
    requestFrame(doc: NewFrame): void;
    areaSize(): Size;
    showView(viewId: string): void;
  }>();
  let paletteMode = $state<PaletteMode | null>(null);
  // Mở nhanh gọi từ ô trống: Enter cũng mở ở khung phụ. Đổi lối hay mở lại thì tính lại.
  let paletteBeside = $state(false);
  // Khung mà lệnh tác động, ghi lúc mở vì khung lệnh giữ focus: khung có focus, rồi khung đang sửa, rồi khung Chính.
  let paletteFrame = $state<string | null>(null);
  const palettePlace = $derived(
    paletteFrame === null ? null : findFrame(current, paletteFrame),
  );
  const paletteFrames = $derived(palettePlace?.tab.frames.length ?? 0);
  // Số ô đang thấy lúc mở: cửa sổ hẹp có thể gộp các ô của bố cục đã chọn.
  let paletteCells = $state(0);
  // Khung đang sửa có thể ở tab khác, đang ẩn: lệnh dời khung không được đụng tới nó.
  const paletteOnScreen = $derived(
    palettePlace !== null && palettePlace.tab.id === current.activeId,
  );

  function openPalette(mode: PaletteMode, beside = false) {
    const focused =
      globalThis.document.activeElement?.closest<HTMLElement>("[data-frame]")
        ?.dataset.frame;
    if (paletteMode === null) {
      settleSelection(globalThis.document);
      paletteFrame = focused ?? current.editFrameId ?? mainFrame?.id ?? null;
      paletteCells = globalThis.document.querySelectorAll(
        "[data-panel]:not([inert]) [data-cell]",
      ).length;
    }
    if (paletteMode !== mode) paletteBeside = beside;
    paletteMode = mode;
  }

  // Bản thảo cấp Thư viện ở khung Chính thì Mở nhanh chỉ có bản thảo (P-B96).
  const picker = $derived.by<DocPicker>(() => {
    const home = places.get(mainKey);
    return {
      kind:
        home?.kind === "draft" && home.story_id === null ? "draft" : "chapter",
      open: () => openPalette("quick", true),
    };
  });

  function paletteKeys(event: KeyboardEvent) {
    if (!event.ctrlKey || event.altKey || event.metaKey) return;
    if (event.key.toLowerCase() !== "p") return;
    // Luôn chặn, kể cả khi không mở khung, để WebView2 không bật hộp In.
    event.preventDefault();
    if (event.repeat || isComposing(event)) return;
    if (
      paletteMode === null &&
      (globalThis.document.querySelector("dialog[open]") !== null ||
        (event.target instanceof Element &&
          event.target.closest('[role="menu"]') !== null))
    )
      return;
    openPalette(event.shiftKey ? "commands" : "quick");
  }

  // Đang mở thì tới khung đó, chưa mở thì vào khung Chính, như mở từ Thư viện (P-B95).
  // Đang đứng ở tab trống thì vào ô trống của tab đó, chỉ đọc, như «Chọn Chương khác…»: bài đang viết ở tab kia còn
  // nguyên (phiếu P-F39, ca 11).
  // `resuming`: tác giả chọn dòng hay nút Viết tiếp.
  function openFromPalette(doc: DocTarget, resuming = false) {
    const onEmptyTab =
      activeTab?.viewId === null && activeTab.frames.length === 0;
    if (!resuming && !noMain && onEmptyTab) {
      outsideFocus(() => studioTabs?.requestFrame(docFrame(doc)));
      return;
    }
    void askEdit((now) => placeDoc(now, docFrame(doc))).then(async (done) => {
      if (!done) return;
      if (resuming) onwrite(doc);
      await tick();
      viewDoc(doc);
      await tick();
      const frameId = findDoc(current, doc.doc_id)?.frame.id;
      const cell = globalThis.document.querySelector(
        `[data-frame="${frameId}"]`,
      );
      (
        cell?.querySelector<HTMLElement>(
          '.ProseMirror[contenteditable="true"]',
        ) ?? cell?.querySelector<HTMLElement>("[data-frame-body]")
      )?.focus({ preventScroll: true });
    });
  }

  const PLACE_ROUTES: Readonly<Record<PlaceName, Route>> = {
    library: { page: "library" },
    search: { page: "search" },
    settings: { page: "settings" },
    shortcuts: { page: "settings", group: "keys" },
    backup: { page: "settings", group: "data" },
    help: { page: "settings", group: "help" },
  };
  // Bảng đang tắt hoặc tác giả đã ẩn khỏi ray thì không mở được từ Bảng lệnh (phiếu P-F70).
  const shownTools = $derived(
    new Set(visibleTools(tools, toolMemory.arrangement).map(({ id }) => id)),
  );

  // «Thư viện chức năng» đưa về nơi đang viết kèm một cột hay bảng (phiếu P-F70). Khung vừa dựng còn đặt con trỏ vào bài
  // ở khung hình kế: chạy sau lượt ấy, để ô tìm giữ focus và khung lệnh biết chỗ trả focus về.
  let aided: AidOpening | null = null;
  $effect(() => {
    const opening = aidOpening;
    if (opening === null || opening === aided) return;
    const frame = frames.find(
      (shown) => docKey(targetOf(shown)) === docKey(opening.target),
    );
    const found = frame && panes.get(frame.id);
    if (!found?.isShown() || !found.editor() || !found.canFind()) return;
    aided = opening;
    globalThis.requestAnimationFrame(() => {
      globalThis.requestAnimationFrame(() => {
        if (alive && aidOpening === opening) runAid(opening.aid, found);
      });
    });
  });

  function runAid(aid: WritingAid, found: DocPaneApi) {
    switch (aid) {
      case "versions":
      case "writing-checks":
        toolRail?.show(aid);
        break;
      case "commands":
      case "quick":
        focusWriting();
        openPalette(aid);
        break;
      case "find":
        // Khung chỉ xem thì tìm được, không thay được.
        void found.find(found.openedDoc()?.can_edit === true);
        break;
      case "two_panes":
        // Đang xem nhiều khung thì giữ nguyên cách xếp của tác giả.
        if (activeTab?.layout === "one")
          studioTabs?.runCommand({ layout: "col2" }, null);
        break;
      case "focus":
        void setFocusMode(true);
    }
  }

  // Hộp tạo cảnh nằm ở khung đang sửa và chỉ có sau khi đọc xong cảnh của Chương.
  async function attachScene() {
    toolRail?.show("scene-panel");
    const writing = formatEditor?.editor;
    const frame = frames.find(({ id }) => id === current.editFrameId);
    if (!writing || !frame) return;
    const doc = targetOf(frame);
    const home = places.get(docKey(doc));
    if (home?.kind !== "chapter") return;
    await scenes.load({
      context_id: doc.context_id,
      chapter_id: home.chapter_id,
      volume_id: null,
    });
    await tick();
    if (!alive || writing.isDestroyed || !editPane?.isShown()) return;
    if (scenes.creator(doc.doc_id)?.(null, writing.view.dom) === false)
      copyNotice = t("scene_forms.create.empty_paragraph");
  }

  function outsideFocus(run: () => void) {
    if (focusing)
      void tick()
        .then(() => setFocusMode(false))
        .then(run);
    else run();
  }

  // Ô đổi tên nằm trên giấy của khung Chính: khung đang khuất thì đưa ra trước (phiếu P-F63).
  async function renameMain() {
    if (!mainTarget || !(await showDoc(mainTarget))) return;
    await tick();
    pane?.rename();
  }

  const paletteActions: StudioActions = {
    format: (command) => formatEditor?.format.run(command, true),
    findReplace: () => void editPane?.find(true),
    // Lệnh cần đầu trang, dải tab hay nhiều khung thì thoát Tập trung trước.
    tabs: (command) =>
      command === "close_tab"
        ? studioTabs?.runCommand(command, paletteFrame)
        : outsideFocus(() => studioTabs?.runCommand(command, paletteFrame)),
    focusMode: (on) => void tick().then(() => setFocusMode(on)),
    // Khung cũ gỡ xong mới dựng khung mới, để nó nhớ đúng chỗ trả focus.
    quickOpen: () => void tick().then(() => openPalette("quick")),
    quickIdea: () => void tick().then(() => quickIdea?.show()),
    renameDocument: () => outsideFocus(() => void renameMain()),
    copyDocument: (format) => void copyChapter(format),
    exportMarkdown: () => void exportChapter(),
    openView: (view: FeatureView) =>
      view.place === "tab"
        ? studioTabs?.showView(view.id)
        : onopenview(view.id),
    openToolset: () => {
      if (writtenStory !== null)
        app.navigate({
          page: "feature",
          id: "toolset",
          params: new URLSearchParams({ story: writtenStory }),
        });
    },
    openGoal: () => outsideFocus(openGoal),
    openPlace: (place) => app.navigate(PLACE_ROUTES[place]),
    openVersions: () => toolRail?.show("versions"),
    planScene: () => {
      toolRail?.show("scene-panel");
      scenes.planAsked = true;
    },
    attachScene: () => outsideFocus(() => void attachScene()),
  };

  async function putOnClipboard(text: string): Promise<boolean> {
    try {
      if (typeof globalThis.navigator.clipboard?.writeText !== "function")
        return false;
      await globalThis.navigator.clipboard.writeText(text);
      return true;
    } catch {
      return false;
    }
  }

  async function writeClipboard(text: string): Promise<boolean> {
    const done = await putOnClipboard(text);
    if (!done) copyError = t("studio.copy.clipboard_error");
    return done;
  }

  // Chỉ dựng Markdown khi chép: Chương dài thì mỗi lượt là cả bài qua cầu (phiếu P-F89, ca 7).
  async function readMarkdown(
    doc: DocTarget,
    revision_id: string,
  ): Promise<string | null> {
    markdownError = null;
    try {
      const { markdown } = await commands.vaultChapterMarkdownGet({
        ...doc,
        revision_id,
      });
      return alive ? markdown : null;
    } catch (reason) {
      if (!alive) return null;
      const error = asAppError(reason);
      // Bản cũ đứng một mình thì không có khung nào của Doc để hiện lỗi.
      if (frames.some((frame) => docKey(targetOf(frame)) === docKey(doc)))
        markdownError = { key: docKey(doc), error };
      else copyError = backupError(error).message;
      return null;
    }
  }

  // Khung bản cũ không có trình soạn nên đọc thẳng mốc của nó.
  async function snapshotBody(doc: DocTarget, revisionId: string) {
    const { content } = await commands.verRevisionGet({
      ...doc,
      revision_id: revisionId,
    });
    return {
      revisionId,
      plainText: () =>
        snapshotText(content as Parameters<typeof snapshotText>[0]),
    };
  }

  async function copyChapter(format: "markdown" | "plain") {
    const frame = barFrame;
    if (!frame || !barOpened || copyBusy) return;
    const doc = targetOf(frame);
    const source = frame.snapshot ? undefined : barPane;
    // Khung đã đóng hay đã mở bài khác thì bỏ lượt chép.
    const left = () => {
      const now = allFrames.find(({ id }) => id === frame.id);
      return !alive || !now || docKey(targetOf(now)) !== docKey(doc);
    };
    copyBusy = true;
    copyError = null;
    // Đang lỗi thì chữ thuần lấy thẳng từ màn, không chờ kho (P-E93).
    const fromScreen =
      format === "plain" && source !== undefined && source.saveError() !== null;
    copyNotice =
      source?.hasUnsaved() && !fromScreen ? t("studio.copy.saving") : null;
    try {
      const saved = frame.snapshot
        ? await snapshotBody(doc, frame.snapshot.revisionId)
        : fromScreen || !source
          ? null
          : await source.savedBody();
      if (left()) return;
      if (saved === null) {
        copyNotice = null;
        if (!source || source.saveError() === null) return;
        if (format === "markdown") {
          copyError = t("studio.copy.markdown_unsaved");
          return;
        }
        const text = await source.screenText();
        if (left() || text === null) return;
        if (await writeClipboard(text))
          copyNotice = t("studio.copy.unsaved_done");
        return;
      }
      const text =
        format === "markdown"
          ? await readMarkdown(doc, saved.revisionId)
          : saved.plainText();
      if (!alive) return;
      copyNotice =
        text !== null && (await writeClipboard(text))
          ? t(`studio.copy.${format}_done`)
          : null;
    } catch (reason) {
      if (!alive) return;
      copyNotice = null;
      copyError = backupError(asAppError(reason)).message;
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
    intent: ExportIntent,
    run: ExportRun | null,
    reason: unknown,
  ) {
    exportJob = {
      intent,
      run,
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
    const doc = barTarget;
    const chapter = barChapter;
    if (!doc || !chapter || !canExport) return;
    await chooseExportFolder({
      contextId: doc.context_id,
      storyId: chapter.story_id,
      chapterId: chapter.chapter_id,
      title: chapter.title,
      includeArchived: chapter.archived ?? false,
      directory: "",
    });
  }

  // Chọn nơi lưu rồi xuất thành lượt mới; bỏ hộp chọn thì thẻ đang hiện giữ nguyên.
  async function chooseExportFolder(intent: ExportIntent) {
    if (exportPicking || exportSubmitting || exportPolling) return;
    exportPicking = true;
    let directory: string | null;
    try {
      directory = await pickExportFolder();
    } catch (reason) {
      if (alive) failExport(intent, null, reason);
      return;
    } finally {
      exportPicking = false;
    }
    if (!alive || directory === null) return;
    await startExport({ ...intent, directory }, false);
  }

  // Như `ExportSession.retry`: chưa có trả lời thì gửi lại đúng lượt đó, việc đã hỏng thì là lượt mới để xuất chữ hiện
  // tại, chưa chọn được nơi lưu thì mở lại hộp chọn.
  function retryExport() {
    if (!exportJob || exportSubmitting || exportPolling) return;
    const { intent, run } = exportJob;
    if (run === null) void chooseExportFolder(intent);
    else
      void startExport(
        intent,
        run.replaceExisting,
        run.unanswered ? run.opId : newOpId(),
      );
  }

  async function startExport(
    intent: ExportIntent,
    replaceExisting: boolean,
    opId = newOpId(),
  ) {
    const run = { opId, replaceExisting, unanswered: false };
    exportSubmitting = true;
    exportMinimized = false;
    try {
      const submission = await commands.vaultExport({
        op_id: opId,
        story_id: intent.storyId,
        context_id: intent.contextId,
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
        run,
        jobId: submission.job_id,
        status: { phase: "queued", item_count: 0, receipt: null, error: null },
      };
    } catch (reason) {
      if (!alive) return;
      const unanswered = asAppError(reason).code === "op.timeout";
      failExport(intent, { ...run, unanswered }, reason);
    } finally {
      exportSubmitting = false;
    }
  }

  // Chỉ đọc lại việc cũ, không gửi lượt xuất mới.
  function checkExportAgain() {
    if (!exportJob?.checkError) return;
    exportJob = { ...exportJob, checkError: null };
    exportChecks += 1;
  }

  async function cancelExportJob() {
    const jobId = exportPolling;
    if (!exportJob || !jobId || exportCancelling) return;
    exportCancelling = true;
    exportJob = { ...exportJob, cancelError: null };
    try {
      await commands.vaultJobCancel({ job_id: jobId, op_id: newOpId() });
      // Đang thôi hỏi tiến độ thì phải hỏi tiếp mới biết việc đã dừng.
      if (alive && exportPolling === jobId) checkExportAgain();
    } catch (reason) {
      // Việc còn chạy: chỉ báo lỗi của lệnh hủy, tác giả bấm Hủy lại được.
      if (alive && exportPolling === jobId)
        exportJob = { ...exportJob, cancelError: asAppError(reason) };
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
    if (id === "focus_mode") {
      void tick().then(() => setFocusMode(true));
      return;
    }
    // Menu trả focus về nút ⋯ trước, ô ghi ý nhận sau.
    if (id === "quick_idea") void tick().then(() => quickIdea?.show());
    else if (id === "copy_markdown") void copyChapter("markdown");
    else if (id === "copy_plain") void copyChapter("plain");
    else if (id === "goal") openGoal();
    else if (id === "export_markdown") void exportChapter();
    else if (place?.kind === "draft" && barTarget) {
      const draft = { target: barTarget, title: place.title };
      if (id === "move_draft") moveDraft(draft);
      else if (id === "draft_to_chapter")
        draftToChapter(draft, place.story_id === null);
    }
  }

  function keepWriting() {
    confirmClose = false;
    cancelWindowClose();
  }

  // Yêu cầu đóng khi hộp xác nhận đang mở: chỉ đưa focus về hộp (P-B13, bất biến 3). Focus còn trong hộp thì
  // giữ nguyên; nếu không, về nút chính như lúc hộp mở (P-F28).
  function focusCloseDialog() {
    const dialog = keepButton?.closest("dialog");
    if (!dialog?.open || dialog.contains(dialog.ownerDocument.activeElement))
      return;
    focusKeepWriting();
  }

  // Câu chung của ổ đầy nói chữ «vẫn được giữ lại», trái với câu sẽ mất ở ngay sau đó trong hộp này (A19 hình 2e).
  function closeReason(code: string): string {
    return code === ERROR_CODE["db.disk_full"]
      ? t("studio.close.disk_full")
      : errorMessage(code);
  }

  function focusKeepWriting() {
    if (confirmClose) keepButton?.querySelector("button")?.focus();
  }

  // Lần đóng trước đã phải ở lại vì lưu lỗi: hỏi, hoặc đưa focus về hộp đang mở.
  function askToClose(frameId: string) {
    closingFrame = frameId;
    if (confirmClose) {
      focusCloseDialog();
      return;
    }
    closeCopyNotice = null;
    closeCopyError = null;
    confirmClose = true;
    // Hộp mở thì focus vào ×, phần tử đầu tiên; nút chính nhận sau đó, để Enter là viết tiếp (A19 hình 2e).
    void tick().then(focusKeepWriting);
  }

  // Chữ của khung đang giữ phiên chưa lưu; hộp còn mở để tác giả chọn tiếp.
  async function copyUnsaved() {
    closeCopyNotice = null;
    closeCopyError = null;
    const text = await closingPane?.screenText();
    if (text !== undefined && text !== null && (await putOnClipboard(text)))
      closeCopyNotice = t("studio.copy.unsaved_done");
    else closeCopyError = t("studio.copy.clipboard_error");
  }

  // Tác giả chọn đóng và bỏ phần chưa lưu: các màn khác lưu trước, bỏ phiên sau cùng (P-E60), chốt mẫu SD-02 đang chờ
  // rồi hủy cửa sổ khi yêu cầu còn hiệu lực. Màn khác chưa lưu được thì bản văn còn nguyên và vùng viết mở lại.
  async function discard() {
    confirmClose = false;
    if (await discardAndClose()) await destroyWindow();
  }
</script>

<svelte:window
  onkeydown={(event: KeyboardEvent) => {
    findKeys(event);
    renameKeys(event);
  }}
  onkeydowncapture={captureKeys}
/>

<article
  class="studio"
  class:focusing
  class:waiting={!paint.shown}
  aria-labelledby="studio-title"
>
  <p class="said" role="status" data-focus-said>{focusSaid}</p>
  <h1 id="studio-title">
    {(mainFrame && paperOf(mainFrame)?.head.title) ??
      t(noMain ? "studio.page.no_main" : "studio.page.title")}
  </h1>

  <div class="work" data-studio-body bind:this={work}>
    <div
      class="frames"
      role="presentation"
      onfocusin={noteFocus}
      onpointerdown={noteFocus}
    >
      <StudioTabs
        bind:this={studioTabs}
        space={current}
        onspace={setSpace}
        request={(change: SpaceChange) => askEdit(change)}
        close={(change: SpaceChange) =>
          exclusive === null
            ? handOver(handover.close(change))
            : whenFree(() => handOver(handover.close(change)))}
        {moving}
        {documents}
        {picker}
        {reopen}
        {onframegap}
        views={tabViews}
        unavailable={unavailableViews}
        stories={{
          current: writtenStory,
          titleOf: (story: StoryId) => storyTitles.get(story) ?? null,
        }}
        bareSingle
        {readOnly}
        behind={(frameId: string) => panes.get(frameId)?.isBehind() ?? false}
        {regionsBefore}
        {regionsAfter}
        {solo}
        onleavesolo={() => setFocusMode(false)}
        menu={stripMenu}
        onclosed={focusOpener}
      >
        {#snippet before(crowded: boolean)}
          <a
            class="back"
            href={back.href}
            aria-label={back.label}
            {@attach iconTip(back.label)}
            bind:this={backLink}
          >
            <span aria-hidden="true">←</span>
          </a>
          {#if backToWriting}
            {@const label =
              backToWriting.name === null
                ? t("studio.page.back_writing_unnamed")
                : t("studio.page.back_writing", { doc: backToWriting.name })}
            <a
              class="back writing"
              href={backToWriting.href}
              title={label}
              data-writing-back
              onmousedown={(event) => {
                if (backToWriting.inPlace) event.preventDefault();
              }}
              onclick={(event) => {
                if (!backToWriting.inPlace) return;
                event.preventDefault();
                focusWriting();
              }}
            >
              {label}
            </a>
          {/if}
          {#if reopen && crowded}
            <span class="reopen">
              {#if reopen.resume}
                <button type="button" onclick={reopen.resume.open}>
                  {t("studio_tabs.empty.resume", { doc: reopen.resume.name })}
                </button>
              {/if}
              <button
                type="button"
                aria-haspopup="dialog"
                onclick={reopen.pick}
              >
                {t("studio_tabs.empty.pick_main")}
              </button>
            </span>
          {/if}
        {/snippet}
        {#snippet notices()}
          {#if hasNotice}
            <div
              class="notices"
              class:tucked={focusing &&
                copyError === null &&
                versionBook.failure === null &&
                !choosesVersion}
              data-studio-notices
            >
              <div class="tuck" inert={focusing}>
                {#if readOnly}<ViewStateNotice state="read_only" />{/if}
                {#if copyNotice !== null}
                  <p class="notice" role="status">{copyNotice}</p>
                {/if}
              </div>
              {#if copyError !== null}
                <p class="copy-error" role="alert">{copyError}</p>
              {/if}

              <div class="tuck" inert={focusing}>
                {#if showsResume && resumeCase !== null}
                  <ResumeNotice
                    name={resumeCase}
                    labels={resumeLabels}
                    onarchive={resumeArchive
                      ? () =>
                          onopenview(
                            "archive",
                            new URLSearchParams({ focus: resumeArchive.id }),
                          )
                      : undefined}
                  />
                {/if}
              </div>
              <!-- Khung đang Tập trung không nhận chữ thì hai lối chọn bản vẫn đứng đó (phiếu P-F95, ca 4d). -->
              <div
                class:tuck={!choosesVersion}
                inert={focusing && !choosesVersion}
              >
                {#if otherWorking}
                  <div class="working" role="status" data-working-notice>
                    <p class="notice">
                      {t("versions.working.notice", {
                        version: versionNumber(otherWorking.working),
                        shown: versionNumber(otherWorking.shown),
                      })}
                    </p>
                    <Button
                      label={t("versions.working.open", {
                        version: versionNumber(otherWorking.working),
                      })}
                      onclick={() => openWorking(otherWorking.frameId)}
                    />
                    <Button
                      label={t("versions.panel.write_here")}
                      onclick={() =>
                        void versionBook.write(near, {
                          kind: "set_working",
                          versionId: otherWorking.shown.version_id,
                        })}
                    />
                  </div>
                {/if}
              </div>
              {#if versionBook.failure}
                <ErrorState
                  error={versionBook.failure.error}
                  onretry={versionBook.failure.retry ?? undefined}
                />
              {/if}
            </div>
          {/if}
        {/snippet}
        {#snippet frameCommands(frame: Frame)}
          {#if frame.snapshot && frame.snapshot.compareWith === null}
            <RestoreMark
              target={targetOf(frame)}
              revisionId={frame.snapshot.revisionId}
            />
          {/if}
        {/snippet}
        {#snippet toolbar()}
          <FormatBar
            docEditor={() => formatEditor}
            onsearch={() => void editPane?.find(false)}
            locked={formatLock}
          />
        {/snippet}
        {#snippet foot(frame: Frame)}
          {@const paper =
            frame.snapshot || frame.screen ? null : paperOf(frame)}
          {#if paper}
            <footer class="foot">
              <span>{paper.foot}</span>
              <span>{paper.position}</span>
            </footer>
          {/if}
        {/snippet}
        {#snippet body(frame: Frame, editing: boolean, shown: boolean)}
          {@const doc = targetOf(frame)}
          {@const key = docKey(doc)}
          {@const isMain = frame.role === "main"}
          {#if frame.screen}
            {@const { params } = frame.screen}
            <WikiProfileView
              params={new URLSearchParams(params)}
              onback={() => setSpace(closeFrame(current, frame.id))}
              beside={{
                story: places.get(mainKey)?.story_id ?? null,
                onopenprofile: (id: string, title: string) =>
                  onspace(
                    setFrameScreen(
                      current,
                      frame.id,
                      { id: PROFILE_VIEW, params: { id } },
                      title,
                    ),
                  ),
                oncompose: () => openProfilePage(params.id),
                onnamed: (title: string) =>
                  onspace(
                    nameFrame(current, frame.id, { title, label: title }),
                  ),
              }}
            />
          {:else if frame.snapshot}
            <RevisionFrame
              {commands}
              target={doc}
              revisionId={frame.snapshot.revisionId}
              compareWith={frame.snapshot.compareWith}
              name={frame.snapshot.name}
              opener={frame.snapshot.opener}
              onclose={() => studioTabs?.requestCloseFrame(frame.id)}
            />
          {:else}{#key `${key}${frame.oldRevision ?? ""}`}
              <DocPane
                {commands}
                frameId={frame.id}
                target={doc}
                owner={editing}
                claimed={current.editFrameId === frame.id ||
                  moving === frame.id ||
                  requested !== version}
                vaultReadOnly={readOnly}
                {shown}
                {focusing}
                {register}
                {readingOf}
                {onreading}
                resume={!resumed && resume && docKey(resume.target) === key
                  ? resume
                  : null}
                searchOpening={openingOf(frame)}
                returnable={arriving !== null &&
                  searchArrival?.writing != null &&
                  docKey(searchArrival.writing) === key &&
                  holdsResult(frame, arriving)}
                notice={isMain ? notice : null}
                namesError={placeErrors.get(key) ??
                  (markdownError?.key === key ? markdownError.error : null)}
                head={paperOf(frame)?.head ?? null}
                naming={isMain ? namingOf(doc) : null}
                quoteStyle={quoteStyleOf(places.get(key)?.story_id)}
                findTarget={places.get(key)?.title || t("studio.find.target")}
                focusFallback={backLink}
                {oneditable}
                onopenmain={() => openTip(frame.id)}
                {onacknowledge}
                onsearchstory={places.get(key)?.story_id
                  ? onsearchstory
                  : undefined}
                onretrynames={() => readNamesAgain(doc)}
                onretryedit={() =>
                  void askEdit((now) => takeEdit(now, frame.id))}
                onresumed={() => (resumed = true)}
                onopened={() => void loadPlace(doc)}
                onedited={() => (copyNotice = null)}
                onsavededit={() => onwrite(doc)}
                oncloseblocked={() => askToClose(frame.id)}
              />
            {/key}{/if}
        {/snippet}
      </StudioTabs>
    </div>
    {#if allTools.length > 0}<ToolRail
        bind:this={toolRail}
        {tools}
        params={NO_PARAMS}
        tucked={focusing}
        memory={toolMemory}
        tabId={current.activeId}
        leastRoom={LARGE_MIN}
        coverTop={STRIP_HEIGHT}
        onleave={() => studioTabs?.focusWriting(focusedId)}
      />{/if}
  </div>

  <LiveQuickIdea
    bind:this={quickIdea}
    bind:available={canQuickIdea}
    bind:locked={quickIdeaLocked}
    onview={shownTools.has("idea-panel")
      ? () => outsideFocus(() => toolRail?.show("idea-panel"))
      : undefined}
  />

  <StudioStatus
    {commands}
    {features}
    {...status}
    pane={statusPane}
    viewed={soloPane}
    onexit={focusing ? () => void setFocusMode(false) : undefined}
    target={statusTarget}
    story={statusTarget
      ? places.get(docKey(statusTarget))?.story_id
      : undefined}
    frames={frames.length}
    tabs={current.tabs.length}
    editDoc={statusFrame ? namesOf(statusFrame).title : ""}
    editTab={tabOf(statusFrame?.id)}
    mainTab={tabOf(mainFrame?.id)}
    {readOnly}
    versionWrites={versionBook.writes}
    onversions={() => toolRail?.show("versions")}
    onwords={() => toolRail?.show("writing-checks")}
    onleave={() => statusPane?.formatEditor()?.editor.commands.focus()}
  />

  {#if paletteMode !== null}
    <StudioPalette
      mode={paletteMode}
      {commands}
      main={mainTarget ?? savedPoint?.target ?? closedMain}
      {views}
      situation={{
        canRename: places.has(mainKey) && pane?.openedDoc() !== null,
        canCopy: barOpened,
        canQuickIdea,
        canExport,
        canFocusMode: canFocusMode && !focusing,
        inFocusMode: focusing,
        canMakeMain:
          paletteOnScreen &&
          palettePlace?.frame.role === "side" &&
          isWritable(palettePlace.frame),
        canSwap: paletteOnScreen && paletteCells > 1 && paletteFrames > 1,
        hasStory: writtenStory !== null,
        canSetGoal: writtenStory !== null && canSetGoal,
        goalNeedsStory,
        hasVersions: shownTools.has("versions"),
        hasScenes:
          shownTools.has("scene-panel") &&
          places.get(docKey(near))?.kind === "chapter",
      }}
      {readOnly}
      paneEditable={formatEditor !== null}
      focusEditable={formatEditor !== null &&
        paletteFrame === current.editFrameId}
      actions={paletteActions}
      beside={paletteBeside}
      onopendoc={(doc: DocTarget) => openFromPalette(doc)}
      onresume={(doc: DocTarget) => openFromPalette(doc, true)}
      onopenbeside={(doc: DocTarget) =>
        outsideFocus(() => studioTabs?.requestFrame(docFrame(doc)))}
      onopenprofile={({ id }: ProfileItem) => openProfilePage(id)}
      onprofilebeside={({ id, title }: ProfileItem) =>
        outsideFocus(() =>
          studioTabs?.requestFrame({
            ...profileFrame(id, title),
            openedBy: "mention",
          }),
        )}
      onclose={() => (paletteMode = null)}
    />
  {/if}
</article>

{#if exportJob && !exportMinimized}
  <div class="job-slot" bind:this={exportSlot} tabindex="-1">
    <BackgroundJob
      title={exportTitle}
      status={exportJob.status.phase === "done"
        ? t("studio.export.job_done", { count: exportJob.status.item_count })
        : t(`settings.job.${exportJob.status.phase}`, {
            count: exportJob.status.item_count,
          })}
      running={exportJob.status.phase === "running"}
      failed={exportJob.status.phase === "failed" || exportTrouble !== null}
      message={exportMessage}
      onminimize={() => void minimizeExportJob()}
    >
      {#snippet actions()}
        {#if exportPolling}
          {#if exportJob?.checkError}
            <Button
              label={t("settings.job.check_again")}
              onclick={() => {
                checkExportAgain();
                // Nút vừa bấm biến mất: giữ tiêu điểm ở thẻ.
                exportSlot?.focus();
              }}
            />
          {/if}
          <Button
            label={t("settings.common.cancel")}
            busy={exportCancelling}
            onclick={() => void cancelExportJob()}
          />
        {:else}
          {#if exportJob?.status.phase === "failed"}
            {@const { intent } = exportJob}
            <!-- Gửi được thì hai nút này biến mất: giữ tiêu điểm ở thẻ. -->
            <Button
              label={t("settings.backup.change_destination")}
              disabled={exportSubmitting || exportPicking}
              onclick={() => {
                exportSlot?.focus();
                void chooseExportFolder(intent);
              }}
            />
            <Button
              label={t("settings.backup.retry")}
              disabled={exportSubmitting || exportPicking}
              onclick={() => {
                exportSlot?.focus();
                retryExport();
              }}
            />
          {/if}
          <Button
            label={t("settings.common.close")}
            disabled={exportSubmitting}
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
  title={savedWhileAsking
    ? t("studio.close.title_saved")
    : t("studio.close.title_failed")}
  oncancel={keepWriting}
>
  <p>
    {#if savedWhileAsking}
      {t("studio.close.description_saved")}
    {:else if closeCause === null}
      {t("studio.close.description")}
    {:else}
      {t("studio.close.failed", { cause: closeReason(closeCause.code) })}
      {closeSavedAt === null
        ? t("studio.close.lost")
        : t("studio.close.lost_since", { time: CLOCK.format(closeSavedAt) })}
    {/if}
  </p>
  <p>
    <button type="button" class="copy-link" onclick={() => void copyUnsaved()}>
      {t("studio.close.copy")}
    </button>
  </p>
  {#if closeCopyNotice !== null}
    <p class="notice" role="status">{closeCopyNotice}</p>
  {/if}
  {#if closeCopyError !== null}
    <p class="copy-error" role="alert">{closeCopyError}</p>
  {/if}
  {#snippet footer()}
    <Button
      variant={savedWhileAsking ? "secondary" : "danger"}
      label={savedWhileAsking
        ? t("studio.close.close")
        : t("studio.close.discard")}
      onclick={() => void discard()}
    />
    <span bind:this={keepButton}>
      <Button
        variant="primary"
        label={t("studio.close.keep")}
        onclick={keepWriting}
      />
    </span>
  {/snippet}
</Dialog>

<style>
  .studio {
    position: relative;
    display: flex;
    flex-direction: column;
    flex: 1;
    min-block-size: 0;
    font-family: var(--font-ui);
    color: var(--color-text);
  }

  /* Trong suốt chứ không gỡ: vùng viết vẫn nhận focus trong lúc đợi (phiếu P-E79). */
  .waiting > :global(*) {
    opacity: 0;
  }

  div.tuck {
    display: contents;
  }

  /* Cất mà không gỡ khỏi trang; vùng `inert` không nhận focus, không đọc ra. */
  .focusing .tuck,
  .notices.tucked {
    display: none;
  }

  .work {
    position: relative;
    display: flex;
    flex: 1;
    min-block-size: 0;
  }

  /* Lớp riêng: thanh dính trong khung không nổi lên trên cột công cụ đang nằm đè. */
  .frames {
    isolation: isolate;
    flex: 1;
    min-inline-size: 0;
    min-block-size: 0;
  }

  .foot {
    flex: none;
    display: flex;
    justify-content: space-between;
    gap: var(--space-3);
    margin-inline: var(--frame-side);
    padding-block: var(--space-2) var(--space-3);
    border-block-start: var(--border-width) solid var(--color-line);
    color: var(--color-text-muted);
    font-family: var(--font-writing);
    font-size: var(--font-size-label);
    font-style: italic;
    line-height: var(--line-height-label);
  }

  /* Tên của trang chỉ cho trình đọc màn hình: chỗ đang viết đã có trên dải khung cửa sổ và trên giấy. */
  h1,
  .said {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    margin: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .back {
    display: grid;
    place-items: center;
    inline-size: var(--compact-control);
    block-size: var(--compact-control);
    border-radius: var(--radius-control);
    color: var(--color-accent);
    font-size: var(--font-size-body);
    text-decoration: none;
  }

  /* Lối về Chương đang viết ghi đủ chữ; tên dài thì cắt cuối để tab, bố cục và ⋯ còn chỗ. */
  /* Lối mở lại khung Chính, cạnh tiêu đề khi không còn ô trống (P-F39, ca 10). */
  .reopen {
    display: flex;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  .reopen button {
    overflow: hidden;
    min-inline-size: 0;
    block-size: var(--compact-control);
    padding-inline: var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: none;
    color: var(--color-accent);
    font: inherit;
    font-size: var(--font-size-secondary);
    text-overflow: ellipsis;
    white-space: nowrap;
    cursor: pointer;
  }

  .reopen button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .back.writing {
    display: block;
    inline-size: auto;
    max-inline-size: calc(var(--space-8) * 4);
    padding-inline: var(--space-2);
    overflow: hidden;
    line-height: var(--compact-control);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .back:hover {
    background: var(--color-selected);
  }

  .back:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .notices {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-4);
  }

  .working {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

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

  .job-slot:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .job-slot {
    position: fixed;
    z-index: 2;
    inset-inline-end: var(--job-inset-end);
    inset-block-end: calc(var(--space-6) + var(--space-3));
    inline-size: var(--job-width);
  }

  .outside-status {
    position: fixed;
    inset-inline-end: var(--job-inset-end);
    inset-block-end: 0;
    max-inline-size: var(--job-max-width);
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

  .copy-link {
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    text-decoration: underline;
    cursor: pointer;
  }

  .copy-link:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
</style>
