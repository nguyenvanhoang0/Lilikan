<!-- Vỏ app (phiếu P-B03): thanh điều hướng và vùng trang theo tuyến hash. Mọi lệnh đi qua `WritingCommands`:
     trong Tauri là lõi thật, trên trình duyệt là bản mẫu cùng kiểu (phiếu P-B10). Khởi động (B05-R3): mở kho
     rồi đọc điểm Viết tiếp của không gian; có điểm thì vào Studio, không thì vào Thư viện. Địa chỉ đã chỉ định
     trang (tải lại một tuyến) thì giữ trang đó. Vỏ giữ lượt tạo bản thảo của mọi màn và phím Ctrl+N (P-B59). -->
<script lang="ts">
  import IconTipLayer from "../lib/ui/overlay/IconTipLayer.svelte";
  import { provideGoalOnStatusBar } from "../lib/features/journey/goal-request.svelte";
  import { onMount, tick, untrack, type Snippet } from "svelte";
  import {
    askedDiscards,
    hasPendingSaves,
    registerPendingSave,
    sendPendingSaves,
  } from "../lib/workspace/pending-saves";
  import { withDeadline } from "../lib/workspace/autosave";
  import { provideCommands } from "../lib/bridge/app-commands";
  import {
    createScopeFeatures,
    type ScopeFeatures,
  } from "../lib/bridge/scope-features";
  import type {
    ActiveBackupListing,
    BackupFailure,
    BackupSample,
    BackupScope,
  } from "../lib/bridge/backup-commands";
  import { destroyWindow, isTauri } from "../lib/bridge/runtime";
  import { tauriBackup } from "../lib/bridge/tauri-backup";
  import {
    backupError,
    folderInUse,
  } from "../lib/features/settings/backup-text";
  import { folderName } from "../lib/features/settings/vault-path";
  import {
    LIVE_STATUS_ITEMS,
    type StatusItemId,
  } from "../lib/features/resume/status";
  import CaptureDialog from "../lib/features/ideas/CaptureDialog.svelte";
  import SettingsGeneral from "../lib/features/settings-general/SettingsGeneral.svelte";
  import {
    DEFAULT_APPEARANCE,
    PAGE_SIZES,
    type Group,
  } from "../lib/features/settings-general/settings";
  import {
    DEFAULT_BINDINGS,
    chordOf,
  } from "../lib/features/settings-general/shortcuts";
  import { liveSettings } from "../lib/features/settings-general/live";
  import LiveWritingSettings from "../lib/features/settings-writing/LiveWritingSettings.svelte";
  import { provideTyping } from "../lib/editor/typing-settings";
  import { RecoveryRun } from "../lib/features/settings/recovery-run.svelte";
  import SettingsPage from "../lib/features/settings/SettingsPage.svelte";
  import { transferWork } from "../lib/features/transfer/transfer-work";
  import VaultRestore from "../lib/features/settings/VaultRestore.svelte";
  import {
    VaultDamage,
    mayBeDamaged,
    provideVaultDamage,
  } from "../lib/features/settings/vault-damage.svelte";
  import type { VaultRegistryItem } from "../lib/types/gen/VaultRegistryItem";
  import type { VaultRegistryListRes } from "../lib/types/gen/VaultRegistryListRes";
  import type { VaultRegistrySetPrimaryReq } from "../lib/types/gen/VaultRegistrySetPrimaryReq";
  import { newOpId, type WritingCommands } from "../lib/bridge/commands";
  import type {
    SearchCommands,
    SearchHint,
    SearchOpenTarget,
  } from "../lib/bridge/search";
  import SearchPage from "../lib/features/search/SearchPage.svelte";
  import { initialSearch } from "../lib/features/search/results";
  import { pickVaultFolder } from "../lib/bridge/vault";
  import { t } from "../lib/i18n/translate";
  import {
    libraryAdapter,
    type DraftHome,
    type LibraryAdapter,
  } from "../lib/features/library/library-adapter";
  import DraftChapterDialog from "../lib/features/library/DraftChapterDialog.svelte";
  import DraftMoveDialog from "../lib/features/library/DraftMoveDialog.svelte";
  import {
    draftName,
    type DraftMoved,
    type DraftPromoted,
    type DraftRef,
  } from "../lib/features/library/draft-moves";
  import {
    hideSameDriveNotice,
    hideWrittenCopy,
    isPlaceHidden,
    rememberPlaceHidden,
    sameDriveDue,
    writtenCopyOf,
  } from "../lib/features/library/vault-notices";
  import LibraryPage from "../lib/features/library/LibraryPage.svelte";
  import {
    NO_SHELF_FILTER,
    type ShelfFilter,
    type ShelfReturn,
  } from "../lib/features/library/page-size";
  import type { ChapterBlock } from "../lib/features/library/chapter-block";
  import { resetWrites } from "../lib/features/review-queue/resolve";
  import { remembered as reviewFilters } from "../lib/features/review-queue/queue-state";
  import StoryPage from "../lib/features/library/StoryPage.svelte";
  import VolumePage from "../lib/features/library/VolumePage.svelte";
  import LiveArchive from "../lib/features/archive/LiveArchive.svelte";
  import type { ArchiveRequest } from "../lib/bridge/archive-request";
  import { readPublished } from "../lib/features/progress/published";
  import LiveChapters from "../lib/features/structure/LiveChapters.svelte";
  import type { AppError } from "../lib/types/gen/AppError";
  import { ERROR_CODE } from "../lib/types/gen/codes";
  import type { ContextId } from "../lib/types/gen/ContextId";
  import type { DocId } from "../lib/types/gen/DocId";
  import type { DocTarget } from "../lib/types/gen/DocTarget";
  import type { OpId } from "../lib/types/gen/OpId";
  import type { ScopeTarget } from "../lib/types/gen/ScopeTarget";
  import type { StoryId } from "../lib/types/gen/StoryId";
  import type { VaultBackupTrigger } from "../lib/types/gen/VaultBackupTrigger";
  import type { VaultFolderBackup } from "../lib/types/gen/VaultFolderBackup";
  import type { VaultFolderGeneration } from "../lib/types/gen/VaultFolderGeneration";
  import type { VaultLastGetRes } from "../lib/types/gen/VaultLastGetRes";
  import type { VaultOpenReq } from "../lib/types/gen/VaultOpenReq";
  import type { VolumeId } from "../lib/types/gen/VolumeId";
  import Button from "../lib/ui/basic/Button.svelte";
  import ErrorState from "../lib/ui/basic/ErrorState.svelte";
  import LoadingState from "../lib/ui/basic/LoadingState.svelte";
  import {
    finishTitleEdits,
    watchTitleEdits,
  } from "../lib/ui/basic/title-edits";
  import Dialog from "../lib/ui/overlay/Dialog.svelte";
  import {
    isStartupLibrary,
    markReady,
    type StartupScreen,
  } from "../lib/workspace/diagnostics";
  import {
    cancelWindowClose,
    discardScreensAndClose,
    dropActiveSession,
    endActiveSession,
    findStartupResume,
    isWindowClosing,
    onScreensAsked,
    onWindowClosing,
    type StartupResume,
  } from "../lib/workspace/writing-session";
  import { DraftMoves } from "./draft-move.svelte";
  import IncidentBanner from "./IncidentBanner.svelte";
  import IncidentOpening from "./IncidentOpening.svelte";
  import {
    incidentNotice,
    markIncidentShown,
    type IncidentNotice,
  } from "../lib/workspace/incident";
  import {
    keepOpenings,
    PROFILE_VIEW,
    rehomeOpenings,
    snapshotsOnly,
    type AidOpening,
    type DocHold,
    type SavedOpening,
    type SceneOpening,
    type SearchArrival,
    type SearchOpenings,
    type WritingSeat,
  } from "./doc-pane";
  import LeaveQuestion from "./LeaveQuestion.svelte";
  import Navbar from "./Navbar.svelte";
  import { placeName } from "./place-name";
  import { rememberPageScroll, type PageScroll } from "./page-scroll";
  import {
    historyKey,
    navigate,
    parseRoute,
    replaceRoute,
    returnTo,
    routeHref,
    awaitsSampleViews,
    savedTrail,
    type Route,
  } from "./router";
  import type { ResumeHead } from "../lib/features/library/resume-head";
  import LiveResumeCard from "./LiveResumeCard.svelte";
  import {
    failedName,
    onBackupsSettled,
    readBackupFailure,
    readLastBackup,
    type StudioStatusOptions,
  } from "./studio-status";
  import StudioPage from "./StudioPage.svelte";
  import TitleBar from "./TitleBar.svelte";
  import VaultGate from "./VaultGate.svelte";
  import VaultHelp from "./VaultHelp.svelte";
  import type { VaultPurpose } from "./vault-purpose";
  import VaultCopyStrip from "./VaultCopyStrip.svelte";
  import VaultQuestion from "./VaultQuestion.svelte";
  import VaultStatusPage from "./VaultStatusPage.svelte";
  import type { WindowFrame } from "./window-frame";
  import { sameDoc, WritingPlace } from "./writing-place.svelte";
  import FeatureFrame from "../lib/shell/FeatureFrame.svelte";
  import FeatureList from "../lib/shell/FeatureList.svelte";
  import type { LibraryArrival } from "../lib/shell/library-arrival";
  import {
    findFeatureView,
    loadSampleViews,
    realFeatureViews,
    storyTabViews,
    type FeatureView,
    type OpenedScene,
    type WritingAid,
  } from "../lib/shell/registry";
  import type { FrameGap } from "../lib/features/studio-tabs/layout";
  import {
    writeLayout,
    type ReadingPlace,
  } from "../lib/features/studio-tabs/saved-layout";
  import {
    findMain,
    rehomeDoc,
    rememberReplaced,
    settleReplaced,
    type DocRef,
    type Workspace,
  } from "../lib/features/studio-tabs/tabs";
  import { LayoutKeeper } from "../lib/workspace/layout-keeper";
  import {
    openLayout,
    reopenStudio,
    type DocPlace,
    type OpenedLayout,
  } from "../lib/workspace/open-layout";
  import {
    focusPane,
    releasePane,
    rememberPress,
    scrollByKey,
  } from "../lib/shell/scroll-pane";
  import Toast from "../lib/shell/Toast.svelte";
  import { currentToast, dismissToast, showToast } from "../lib/shell/toast";

  type VaultLanding = "startup" | "library";

  interface Props {
    commands: WritingCommands;
    searchCommands: SearchCommands | null;
    backupSample?: BackupSample;
    pickExportFolder?: () => Promise<string | null>;
    // `location.hash` lúc mở app; sau đó tuyến đổi theo sự kiện hashchange.
    initialHash: string;
    // Ba nút và tiêu đề của dải khung riêng (P-B23).
    frame: WindowFrame;
  }

  let {
    commands,
    searchCommands,
    backupSample,
    pickExportFolder,
    initialHash,
    frame,
  }: Props = $props();

  const shelfAdapter = libraryAdapter(untrack(() => commands));
  let shelfLoad = 0;
  const library: LibraryAdapter = {
    ...shelfAdapter,
    async createChapter(chapter) {
      const created = await shelfAdapter.createChapter(chapter);
      freshDoc = { context_id: chapter.context_id, doc_id: created.doc_id };
      return created;
    },
    async listShelf(query) {
      const load = ++shelfLoad;
      try {
        return await shelfAdapter.listShelf(query);
      } catch (error) {
        // Đo lỗi của lượt tải Kệ đang hiện. Trang vẫn nhận cùng lỗi để xử lý như cũ.
        if (
          load === shelfLoad &&
          phase === "ready" &&
          route.page === "library"
        ) {
          observeStartupScreen("error");
        }
        throw error;
      }
    },
  };
  let route = $state<Route>(parseRoute(untrack(() => initialHash)));
  // Mở app bằng địa chỉ cũ của một tab trang Truyện: thay ngay bằng địa chỉ hiện tại (phiếu P-F18).
  untrack(() => {
    if (
      initialHash.startsWith("#/p/") &&
      (route.page === "story" || route.page === "library")
    )
      replaceRoute(route);
  });
  // Mở kho: đang mở, tác giả bấm Hủy hộp chọn, lỗi, đọc điểm Viết tiếp lỗi, hoặc đã mở.
  let phase = $state<
    | "opening"
    | "closed"
    | "locked"
    | "missing"
    | "failed"
    | "resume_failed"
    | "ready"
  >("opening");
  let startError = $state<unknown>(null);
  let notice = $state<IncidentNotice | null>(null);
  let reopening = $state(false);
  let incidentRead: Promise<void> | undefined;

  function dismissNotice() {
    if (notice === "forced_close") markIncidentShown(notice);
    notice = null;
  }

  // Dải ở đầu vùng trang, dùng chung cho mọi trang; Soạn thảo đặt dải trong khung của nó (P-F28, hàng 3).
  const pageNotice = $derived(route.page === "studio" ? null : notice);

  async function acknowledgeNotice() {
    dismissNotice();
    // Chờ dải gỡ xong: nút vừa bấm còn trong vùng trang thì `focusPane` coi như trang đã có focus.
    await tick();
    const title = globalThis.document.getElementById("library-title");
    if (title) title.focus();
    else if (pane) focusPane(pane);
  }
  // Đã rời Studio hay Hành trình viết mà chưa báo: Cài đặt và Tìm kiếm chỉ là chỗ ghé (P-B61, bất biến 2; P-G65).
  let unreportedLeave: VaultBackupTrigger | null = null;

  // Hai màn mà lúc rời có thể có điều mới cần sao lưu.
  function leaveTrigger(place: Route): VaultBackupTrigger | null {
    if (place.page === "studio") return "left_studio";
    return place.page === "feature" && place.id === "journey"
      ? "left_journey"
      : null;
  }
  // Đã báo kho dùng được trong lượt mở kho này.
  let openingReported = false;
  // Lượt báo sau cùng; kết quả của lượt cũ hay của kho trước thì bỏ.
  let backupReport = 0;
  let noDestination = $state(false);
  let vaultSynced = $state(false);
  let backupNoticeHidden = $state(false);
  let gateBackupPaused = $state(false);
  // Nơi lưu cùng ổ với bản đang viết và đã tới ngày nhắc; `null` khi chưa đọc xong (phiếu P-E78, ca 9–11).
  let sameDrive = $state<boolean | null>(null);
  let sameDriveReads = 0;
  let placeHidden = $state(isPlaceHidden());

  // Chỉ báo thời điểm, adapter tự chọn phạm vi. Lỗi không hiện ở đây: thẻ sao lưu của Cài đặt nói thay.
  function reportBackup(trigger: VaultBackupTrigger) {
    const report = ++backupReport;
    commands
      .vaultBackupAuto({ op_id: newOpId(), trigger })
      .then(async ({ no_destination }) => {
        // Đọc lý do trước khi hiện dòng nhắc, để câu không đổi trước mắt tác giả.
        const listing = no_destination ? await readActiveBackup() : null;
        if (report !== backupReport) return;
        vaultSynced = listing?.unavailable === "synced";
        noDestination = no_destination;
      })
      .catch(() => undefined);
  }

  // Kho dùng được: Kệ đã hiện hoặc trình soạn đã nhận chữ. Khi chưa có nơi lưu thì mỗi lần Kệ hiện lại hỏi lại,
  // để dòng nhắc theo kịp nơi lưu vừa chọn.
  function vaultUsable() {
    if (openingReported && !noDestination) return;
    openingReported = true;
    reportBackup("opened");
  }

  // Mỗi lần Kệ hiện là một lần tính ngày và đọc lại nơi lưu, để dòng nhắc theo kịp chỗ vừa đổi ở Cài đặt và app
  // mở qua đêm vẫn đếm.
  async function checkSameDrive() {
    const id = vaultId;
    const read = ++sameDriveReads;
    if (id === null || !sameDriveDue(id)) {
      sameDrive = false;
      return;
    }
    const listing = await readActiveBackup();
    if (read === sameDriveReads) sameDrive = listing?.same_drive === true;
  }

  function hideSameDrive() {
    if (vaultId !== null) hideSameDriveNotice(vaultId);
    sameDriveReads += 1;
    sameDrive = false;
  }

  function hidePlace() {
    rememberPlaceHidden();
    placeHidden = true;
  }

  // Nơi lưu đang dùng, hoặc lý do chưa có; `null` khi không đọc được.
  async function readActiveBackup(): Promise<ActiveBackupListing | null> {
    try {
      const listing = await settingsBackup?.commands.vaultBackupList({
        scope: { kind: "library" },
      });
      return listing ?? null;
    } catch {
      return null;
    }
  }

  // Đọc lại mỗi khi cần nói về thư mục kho: ổ có thể rút hay cắm lại lúc app đang mở (P-E90).
  async function checkFolder() {
    const folder = vaultFolder;
    const exists = await settingsBackup?.folderExists().catch(() => undefined);
    if (exists !== undefined && folder === vaultFolder)
      folderAvailable = exists;
  }

  // Vừa nối hoặc dựng lại thư mục kho: vẫn là kho đang mở, nên không đổi `vaultKey` và không rời màn đang đứng.
  function folderConnected(folder: string) {
    vaultFolder = folder;
    folderAvailable = true;
    openingReported = true;
    // Thanh trạng thái đang ghi «tạm dừng»: đọc lại ngay, không chờ lượt sao lưu kế.
    backupChanges += 1;
    reportBackup("opened");
  }

  // Tuyến đích đang chờ cổng kết phiên: rời Studio chỉ sau khi phiên cũ chốt xong (17 §5.2).
  let leavingTo: Route | null = null;
  // Mục lịch sử của màn đang hiện. Bị giữ lại thì về đúng mục này (phiếu P-F95, ca 3).
  let shownEntry: string | null = null;
  // Tăng mỗi lần đổi tuyến, để Studio mở lại kể cả khi quay về đúng Doc vừa rời.
  let routeVersion = $state(0);
  // Tab, bố cục và Doc của từng khung ở Soạn thảo, giữ suốt lần mở app nên rời đi rồi quay lại còn nguyên (P-B95).
  let studioSpace = $state.raw<Workspace | null>(null);
  // Nơi «Trở lại vùng viết» dẫn về (phiếu P-E81).
  const writingPlace = untrack(
    () => new WritingPlace(commands, () => studioSpace),
  );
  let studioPage = $state<{
    focusWriting(): void;
    writingName(): string | null;
    searchText(): string;
    holdDoc(doc: DocTarget, kept: WritingSeat | null): Promise<DocHold | null>;
    rereadDoc(doc: DocTarget): void;
  }>();

  const refOf = ({ doc_id, context_id }: DocTarget): DocRef => ({
    docId: doc_id,
    contextId: context_id,
  });

  function keepSpace(changed: Workspace) {
    writingPlace.spaceChanged(studioSpace, changed);
    const { written } = writingPlace;
    const main = findMain(changed)?.frame;
    // Chương vừa tạo thay chỗ bài đang viết là để viết, không phải để xem.
    const fresh = main !== undefined && main.docId === freshDoc?.doc_id;
    const next = rememberReplaced(
      studioSpace,
      changed,
      written && !fresh ? refOf(written) : null,
    );
    studioSpace = next;
    searchOpenings = keepOpenings(
      searchOpenings,
      next.tabs.flatMap(({ frames }) => frames),
    );
    rememberLayout(next);
  }

  // Bố cục nhớ theo máy cho từng kho, để lần mở app sau trở lại đúng tab và khung (phiếu P-E68).
  const layoutKeeper = untrack(() => new LayoutKeeper(commands));
  let openedLayout: OpenedLayout | null = null;
  // Doc của điểm Viết tiếp cấp không gian, theo lượt lưu bền gần nhất.
  let pointDoc: DocTarget | null = null;
  // Có khi Soạn thảo đang mở lại bố cục đã nhớ: giữ nguyên vai trò và khung đang sửa, không đi theo địa chỉ. Kèm chỗ
  // của các Doc vừa đọc lúc mở kho.
  let restoredPlaces = $state.raw<readonly DocPlace[] | null>(null);

  // Chỗ đang đọc theo ID khung: còn nguyên khi sang màn khác rồi về, và ghi cùng bố cục.
  let readingPlaces: ReadonlyMap<string, ReadingPlace> = new Map();

  function rememberLayout(space: Workspace) {
    layoutKeeper.changed(() =>
      writeLayout({
        space,
        reading: readingPlaces,
        resume: pointDoc,
      }),
    );
  }

  function keepReading(frameId: string, place: ReadingPlace | null) {
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Chỉ đọc lúc mở khung và lúc ghi, không vẽ theo.
    const next = new Map(readingPlaces);
    if (place === null) next.delete(frameId);
    else next.set(frameId, place);
    readingPlaces = next;
    if (studioSpace) rememberLayout(studioSpace);
  }

  function docWritten(target: DocTarget) {
    pointDoc = target;
    writingPlace.write(target);
    const settled = studioSpace && settleReplaced(studioSpace, refOf(target));
    if (settled !== studioSpace && settled) keepSpace(settled);
    // Chữ mới đầu tiên ở kho bản sao: đọc lại sổ để dải nói lần sau app vào đâu (phiếu P-F88, ca 24).
    if (currentVault?.copy_of && currentVault.last_written_utc_ms === null)
      void readVaultItems();
  }
  // Mỗi lần đổi đích là ý định mới, trừ khi dùng đích mà hộp chọn đã trả cho lần thử lại (MHT-06).
  let lastOpen = $state.raw<{
    request: VaultOpenReq;
    landing: VaultLanding;
    purpose: VaultPurpose;
  } | null>(null);
  // Thư mục chưa có trong sổ, đang chờ tác giả chọn (P-E71). `request` giữ `op_id` để tạo kho là cùng một lượt.
  let vaultQuestion = $state.raw<{
    request: VaultOpenReq;
    landing: VaultLanding;
    purpose: VaultPurpose;
    folder: string;
    backup: VaultFolderBackup;
    // Thư mục trùng hay lồng với kho đã có trên máy nên không dựng được kho ở đây (phiếu P-F88, ca 4b).
    refused?: AppError;
  } | null>(null);
  // Nơi đặt kho mới, giữ khi phải tìm bản sao lưu ở thư mục khác (phiếu P-F88, ca 1b).
  let restorePlace = $state<string | null>(null);
  let restoreOpen = $state(false);
  let restoreGenerations = $state.raw<VaultFolderGeneration[]>([]);
  let restoring = $state(false);
  // Các kho trên máy (phiếu P-G43): danh sách ở Cài đặt và dải «Đây là bản sao» cùng đọc.
  let vaultItems = $state.raw<readonly VaultRegistryItem[]>([]);
  let vaultItemsError = $state.raw<AppError | null>(null);
  let vaultItemsRead = 0;
  const currentVault = $derived(vaultItems.find((item) => item.is_current));
  // Kho bản sao hay kho cũ đã có dải riêng, không nhắc nơi lưu (phiếu P-F88, ca 4); chưa đọc xong sổ kho thì chưa
  // biết, nên chưa hiện gì.
  const shownSameDrive = $derived(
    sameDrive !== true || vaultItemsError !== null
      ? sameDrive
      : currentVault === undefined
        ? null
        : currentVault.primary_folder === null,
  );
  // Kho bản sao có chữ mới, chỉ nhắc khi đang ở kho chính của nó (phiếu P-F88, ca 24b).
  let copyNoticesHidden = $state(0);
  const writtenCopy = $derived.by(() => {
    void copyNoticesHidden;
    return currentVault === undefined
      ? null
      : writtenCopyOf(vaultItems, currentVault.vault_folder);
  });

  function hideCopyNotice() {
    if (writtenCopy === null) return;
    hideWrittenCopy(writtenCopy.vault_folder, writtenCopy.last_written_utc_ms);
    copyNoticesHidden += 1;
  }

  let gateView = $state<{ focusBack: () => void }>();
  let gatePressed = $state<string | null>(null);
  let activeVaultAction = $state<symbol | null>(null);
  let vaultLookupError = $state<unknown>(null);
  // Hộp chọn hỏng khi đang ở màn lỗi chung; VaultGate tự giữ lỗi của các màn 4a–4c.
  let vaultPickError = $state<unknown>(null);
  let vaultTargets = $state<VaultLastGetRes | null>(null);
  let workspaceOpened = $state(false);
  let vaultFolder = $state<string | null>(null);
  // Thư mục lúc mở kho, dùng để nhận ra đã sang kho khác. Nối lại thư mục giữa phiên không đổi giá trị này, nếu
  // không thì hồ sơ hay ý đang viết dở sẽ bị coi là của kho trước (P-E90).
  let vaultKey = $state<string | null>(null);
  // Kho chỉ đọc cũ có thể chưa có mã.
  let vaultId = $state<string | null>(null);
  // `vault_status.read_only` của lượt mở kho: khai báo trước `provideCommands` để màn đăng ký đọc được ngay (P-C26).
  // Trang Truyện, trang Quyển và Studio không cho đổi tên (P-B57), mọi màn không cho tạo bản thảo (P-B59).
  let vaultReadOnly = $state(false);
  // Tăng khi một màn báo cờ đã nhớ không còn đúng, để trang Truyện đọc lại các tab (phiếu P-F18).
  let flagsVersion = $state(0);
  const featureCache = untrack(() =>
    createScopeFeatures({
      cfgScopeGet: (req) => commands.cfgScopeGet(req),
      vaultFolder: () => vaultKey,
    }),
  );
  const scopeFeatures: ScopeFeatures = {
    ...featureCache,
    invalidate(target) {
      featureCache.invalidate(target);
      flagsVersion += 1;
    },
  };
  // Số lượt ghi đã xong của các màn đăng ký, để số trên tab của Thư viện theo kịp (phiếu P-E73).
  let viewWrites = $state(0);
  function countWrites(all: WritingCommands): WritingCommands {
    const counted = Object.entries(all).map(([name, run]) => [
      name,
      (...args: unknown[]) => {
        const result = (run as (...args: unknown[]) => unknown)(...args);
        const [req] = args;
        if (typeof req === "object" && req !== null && "op_id" in req) {
          const done = () => (viewWrites += 1);
          // Lượt lỗi có thể đã tới kho, nên cũng đếm lại.
          void Promise.resolve(result).then(done, done);
        }
        return result;
      },
    ]);
    return Object.fromEntries(counted) as WritingCommands;
  }
  // Lệnh cho các màn ở `register.ts` (phiếu P-B97).
  const screenCommands = untrack(() =>
    provideCommands({
      navigate,
      ...countWrites(commands),
      pickFolder: pickExportFolder ?? pickVaultFolder,
      backupError: (error) => backupError(error),
      vaultFolder: () => vaultKey,
      readOnly: () => vaultReadOnly,
      features: scopeFeatures,
    }),
  );
  let folderAvailable = $state(true);
  const settingsBackup = untrack(
    () =>
      backupSample ??
      (isTauri()
        ? tauriBackup({
            folder: () => vaultFolder,
          })
        : undefined),
  );
  // Nối lại, dựng lại thư mục kho chạy nền (phiếu P-F42). Sang kho khác thì bỏ lượt của kho trước.
  const recoveryRun = $derived.by(() => {
    void vaultKey;
    return settingsBackup && new RecoveryRun(settingsBackup.commands);
  });
  const awayWork = $derived(
    transferWork(screenCommands, (id) =>
      navigate({ page: "feature", id, params: new URLSearchParams() }),
    ),
  );
  // Kho có bản làm việc hỏng: màn không mở được kho và khung Chương đọc lỗi cùng dùng (phiếu P-G11).
  const damage = new VaultDamage(
    (req) => commands.vaultWorkspaceCheck(req),
    () => settingsBackup?.chooseFolder("restore") ?? pickVaultFolder(),
  );
  provideVaultDamage(damage);
  // Số lượt sao lưu đã kết thúc, để thanh trạng thái và Thư viện đọc lại đúng lúc (phiếu P-E94).
  let backupChanges = $state(0);
  let backupFailure = $state.raw<BackupFailure | null>(null);
  $effect(
    () =>
      settingsBackup &&
      onBackupsSettled(settingsBackup, () => (backupChanges += 1)),
  );
  $effect(() => {
    void backupChanges;
    void vaultFolder;
    const backup = settingsBackup?.commands;
    if (!backup || phase !== "ready" || route.page !== "library") return;
    let stopped = false;
    void readBackupFailure(backup)
      .catch(() => null)
      .then((failure) => {
        if (!stopped) backupFailure = failure;
      });
    return () => {
      stopped = true;
    };
  });
  let settingsReturn = $state.raw<Route>({ page: "library" });
  let settingsReturnLabel = $state(t("settings.page.return_library"));
  const vaultGate = $derived(
    phase === "closed" ||
      phase === "locked" ||
      phase === "missing" ||
      phase === "failed"
      ? phase
      : null,
  );
  // Kho chưa mở được thì vẫn có thanh điều hướng với «Trợ giúp» (phiếu P-F70).
  const vaultClosed = $derived(
    vaultGate !== null && route.page !== "vault_status",
  );
  let helpOpen = $state(false);
  // Trợ giúp thay chỗ màn đang đứng; sang màn khác thì đóng.
  $effect(() => {
    void phase;
    helpOpen = false;
  });
  const readVersion = () => commands.vaultAppInfoGet({});
  const readFailures = async () =>
    (await commands.cfgDiagReportGet({})).failures;
  // Điểm Viết tiếp lúc khởi động, chỉ dùng cho lần mở Studio đầu tiên.
  let startupResume = $state<StartupResume | null>(null);
  // Điểm của lượt bấm thẻ Viết tiếp, chờ địa chỉ đổi sang Soạn thảo.
  let cardResume: StartupResume | null = null;
  // Trang và cỡ trang của Thư viện giữ ở vỏ: quay lại từ Truyện về đúng trang (16 §2).
  let shelfPage = $state(1);
  let shelfFilter = $state.raw<ShelfFilter>(NO_SHELF_FILTER);
  let appearance = $state.raw(DEFAULT_APPEARANCE);
  const preferences = untrack(() =>
    liveSettings(
      commands,
      DEFAULT_APPEARANCE,
      (next) => {
        if (next.pageSize !== appearance.pageSize) shelfPage = 1;
        appearance = next;
      },
      (operation, retry) =>
        showToast({
          message: t(
            operation === "read"
              ? "settings_general.read_failed"
              : "settings_general.save_failed",
          ),
          ...(retry && {
            viewLabel: t("settings_general.retry"),
            onview: retry,
          }),
        }),
      () => vaultReadOnly,
    ),
  );
  provideTyping(() => appearance);
  let group = $state<Group>(
    untrack(() => (route.page === "settings" && route.group) || "look"),
  );
  let settingsQuery = $state("");
  const dataActive = $derived(
    route.page === "settings" && group === "data" && !settingsQuery.trim(),
  );

  $effect(() => {
    void backupChanges;
    if (dataActive) untrack(() => void checkFolder());
  });

  let shelfReturn = $state<ShelfReturn | null>(null);
  // Tab của Thư viện mà địa chỉ vừa mở (phiếu P-F97). `fresh`: vừa tới, không phải Lùi, Tiến hay tải lại trang, nên
  // dải tab được đưa vào khung nhìn.
  const arrivalAt = (place: Route): LibraryArrival | undefined =>
    place.page === "library" && place.params
      ? { params: place.params, fresh: savedTrail() === null }
      : undefined;
  let arrival = $state.raw(untrack(() => arrivalAt(route)));
  // Tác giả đổi tab: ghi vào mục lịch sử đang đứng, để Lùi về đúng tab đó.
  function keepLibraryTab(id: string | null) {
    if (route.page !== "library") return;
    route = {
      page: "library",
      ...(id !== null && { params: new URLSearchParams({ tab: id }) }),
    };
    replaceRoute(route, []);
    arrival = undefined;
  }
  // Tăng khi Hoàn tác vừa đổi Truyện từ một trang đã rời, để trang đang hiện đọc lại (phiếu P-E02).
  let storyVersion = $state(0);
  // Luồng Lưu trữ của trang Truyện hay trang Quyển đang hiện (phiếu P-E33).
  let archiver = $state<{ archive: (request: ArchiveRequest) => void }>();
  // Tăng khi vừa lưu trữ hay hoàn tác lưu trữ, để hỏi lại nơi đang viết (phiếu P-E81).
  let placeChecks = $state(0);
  const archiveItem = (request: ArchiveRequest) =>
    archiver?.archive({
      ...request,
      // Lượt hoàn tác lỗi có thể đã tới kho.
      refresh: () => {
        placeChecks += 1;
        return request.refresh();
      },
      onarchived: (result) => {
        placeChecks += 1;
        return request.onarchived(result);
      },
      onundone: () => {
        placeChecks += 1;
        return request.onundone();
      },
    });

  let searchPreferences = $state(initialSearch());
  let searchReturn = $state<Route>({ page: "library" });
  // Tên của `searchReturn`, ghi lúc rời trang đó vì trang Truyện chỉ báo tên khi đang mở.
  let searchReturnName = $state(placeName({ page: "library" }, null));
  let searchHint = $state<SearchHint>({});
  let searchPage = $state<{ focusQuery(): void }>();
  // Tới Tìm kiếm bằng Ctrl+Shift+F thì gõ câu mới ngay; lối khác thì về dòng đang xem (phiếu P-F39, ca 14).
  let searchFocusRow = $state(true);
  // Lượt kế tiếp tìm trong cả Truyện đang mở, không theo nơi đã chọn lần trước.
  let wholeStory = false;

  function searchFor(text: string) {
    if (text === "") return;
    searchPreferences.query = text;
    searchPreferences.override = null;
    searchPreferences.aliasProfile = null;
  }

  function searchStory(text: string) {
    searchFor(text);
    wholeStory = true;
    searchFocusRow = false;
    navigate({ page: "search" });
  }
  // Kết quả vừa chọn, chờ Soạn thảo tìm chỗ; rồi kết quả mà từng khung đang hiện, theo ID khung (phiếu P-F39).
  let searchArrival = $state.raw<SearchArrival | null>(null);
  let searchOpenings = $state.raw<SearchOpenings>(new Map());
  // Chương vừa tạo: mở ra để viết, không phải ghé xem, nên không cần lối về chỗ cũ.
  let freshDoc = $state.raw<DocTarget | null>(null);
  type StudioRoute = Extract<Route, { page: "studio" }>;
  let lastStudio = $state<StudioRoute | null>(null);

  // Truyện của khung đang dùng trong Soạn thảo, và của lần ở Soạn thảo gần nhất (phiếu P-C47).
  let studioStory = $state<StoryId | null | undefined>(undefined);
  let lastStudioStory = $state<StoryId | null>(null);

  function studioStoryKnown(story: StoryId | null | undefined) {
    studioStory = story;
    if (story !== undefined) lastStudioStory = story;
  }

  function visitStudio(place: StudioRoute) {
    lastStudio = place;
    if (freshDoc && !sameDoc(freshDoc, place.target)) freshDoc = null;
    writingPlace.visit(place.target);
  }

  // Các nơi đã đi qua để tới trang đang xem, gần nhất trước; trang thường là điểm đầu nên không có.
  let trail = $state.raw<readonly Route[]>([]);
  const inFeature = $derived(route.page === "feature");
  const storyViews = realFeatureViews("story");
  // Đổi tab đổi tuyến nhưng không đổi Truyện, nên cờ chỉ đọc lại khi vào trang hay khi có màn báo (phiếu P-F18).
  // Lõi từ chối đọc khi kho chưa mở.
  const flagStory = $derived(
    route.page === "story" && phase === "ready" ? route.storyId : null,
  );
  let storyFlags = $state.raw<Record<string, boolean> | "unread" | "failed">(
    "unread",
  );
  let flagsOf: StoryId | null = null;
  $effect(() => {
    const id = flagStory;
    void flagsVersion;
    if (id !== flagsOf) {
      flagsOf = id;
      storyFlags = "unread";
    }
    const keys = storyViews.flatMap((v) => (v.feature ? [v.feature] : []));
    if (id === null || keys.length === 0) return;
    let active = true;
    // Đọc lỗi thì tab cần cờ biến mất. Đã biết cờ thì giữ; màn đang mở còn phần chưa lưu thì chưa gỡ.
    const failed = async () => {
      if (!active || storyFlags !== "unread") return;
      if (hasPendingSaves() && (await sendPendingSaves()) !== "done") return;
      if (active && storyFlags === "unread") storyFlags = "failed";
    };
    void scopeFeatures.read({ kind: "story", id }, keys).then(
      (enabled) => {
        if (active) storyFlags = enabled;
      },
      () => void failed(),
    );
    return () => {
      active = false;
    };
  });

  // `null`: chưa đọc xong.
  function viewEnabled({ feature }: FeatureView): boolean | null {
    if (!feature) return true;
    if (storyFlags === "unread") return null;
    return storyFlags !== "failed" && storyFlags[feature] === true;
  }

  const storyLinks = $derived(
    storyViews.filter((view) => !view.storyTab && viewEnabled(view)),
  );
  // Tab mà địa chỉ nêu còn hiện khi chưa đọc xong cờ, và khi công cụ đã tắt mà cổng chờ còn giữ màn lại.
  const storyTabs = $derived.by(() => {
    const open = route.page === "story" ? route.tab : undefined;
    return storyTabViews().filter(
      (view) =>
        viewEnabled(view) || (view.id === open && storyFlags !== "failed"),
    );
  });
  // Công cụ của tab đang mở đã tắt: về tab đầu qua cổng chờ. Còn lượt ghi bị từ chối thì cổng giữ lại, và màn báo
  // cờ lần nữa khi tác giả bấm «Tiếp tục».
  $effect(() => {
    if (route.page !== "story" || typeof storyFlags === "string") return;
    const { storyId, tab } = route;
    const view = storyTabViews().find(({ id }) => id === tab);
    if (view === undefined || viewEnabled(view)) return;
    untrack(() => {
      if (leavingTo === null) leaveFor({ page: "story", storyId });
    });
  });

  async function timelineReachable(
    storyId: StoryId,
    volumes: readonly VolumeId[],
  ): Promise<boolean> {
    const on = (target: ScopeTarget) =>
      scopeFeatures.isEnabled(target, "tl.lin");
    if (await on({ kind: "story", id: storyId })) return true;
    const each = volumes.map((id) => on({ kind: "volume", id }));
    return (await Promise.all(each)).includes(true);
  }
  const libraryGroups = realFeatureViews("library");
  // Chưa có màn nhập gói thì Thư viện không có lối vào (phiếu P-E28).
  const importView = realFeatureViews().find(
    ({ id }) => id === "import-package",
  );
  const openImport =
    importView &&
    (() =>
      navigate({
        page: "feature",
        id: importView.id,
        params: new URLSearchParams(),
      }));
  const toast = $derived(currentToast());

  const libraryHref = routeHref({ page: "library" });
  const searchHref = routeHref({ page: "search" });
  const inSearch = $derived(route.page === "search");
  const inStudio = $derived(route.page === "studio");
  // Soạn thảo có lối về Chương đang viết khi một bài khác đang che nó.
  const writingBack = $derived.by(() => {
    const { address, name, target } = writingPlace;
    if (route.page !== "studio" || !address || !target) return null;
    const fresh = freshDoc !== null && sameDoc(freshDoc, route.target);
    if (fresh && !sameDoc(target, route.target)) return null;
    const href = docHref(address);
    return {
      target,
      href,
      name: name?.short ?? null,
      inPlace: href === routeHref(route),
    };
  });
  // Ở Soạn thảo mà bài đang viết không còn ở khung nào, vì bài khác đã thay chỗ nó để xem (phiếu P-F39, ca 11b).
  const writingAway = $derived(
    inStudio &&
      writingBack !== null &&
      !writingPlace.isOpen(writingBack.target),
  );
  // Ở Soạn thảo thì mục này là mục đang ở; ở trang khác, hay khi bài đang viết đã bị thay chỗ, thì dẫn về nơi đang viết.
  const writeHref = $derived(
    inStudio && !writingAway
      ? routeHref(route)
      : writingPlace.address
        ? docHref(writingPlace.address)
        : undefined,
  );
  const writeName = $derived(
    inStudio && !writingAway
      ? (studioPage?.writingName() ?? null)
      : (writingPlace.name?.full ?? null),
  );
  // Nút quay lại của Tìm kiếm: nơi đang viết, không có thì trang đã mở Tìm kiếm (phiếu P-F43).
  const searchBackLabel = $derived.by(() => {
    const place = writingPlace.address
      ? writingPlace.name?.full
      : searchReturnName;
    if (place) return t("search.back_to", { place });
    return t(writingPlace.address ? "search.back_writing" : "search.back_page");
  });
  // Hỏi lại khi sang trang khác và khi có tài liệu vừa vào hay ra khỏi Lưu trữ. Soạn thảo tự đọc tên tài liệu của nó.
  $effect(() => {
    void routeVersion;
    void storyVersion;
    void placeChecks;
    if (phase !== "ready") return;
    untrack(() => {
      const { target } = writingPlace;
      if (route.page === "studio" && (!target || sameDoc(target, route.target)))
        return;
      void writingPlace.check();
    });
  });

  // Nơi đã mở Doc đang viết, Chương hay bản thảo, cho nút quay lại của Studio (P-B59). `null`: không biết, như lúc mở
  // lại app vào thẳng Doc.
  const docOpener = $derived.by(() => {
    const from = trail[0];
    if (from === undefined) return null;
    if (from?.page === "story")
      return { href: routeHref(from), label: t("studio.page.back_story") };
    if (from?.page === "volume")
      return { href: routeHref(from), label: t("studio.page.back_volume") };
    if (isTimeline(from))
      return { href: routeHref(from), label: t("studio.page.back_timeline") };
    return { href: libraryHref, label: t("studio.page.back") };
  });

  const settingsHref = routeHref({ page: "settings" });
  const inSettings = $derived(route.page === "settings");
  // Vỏ có thanh điều hướng: kho đã mở và không ở trang thử lệnh.
  const inShell = $derived(route.page !== "vault_status" && phase === "ready");
  // Tập trung (P-E87): không nhớ qua lần mở app, rời Soạn thảo thì ra.
  let focusing = $state(false);
  $effect(() => {
    if (!inStudio || !inShell) focusing = false;
  });
  const inLibrary = $derived(
    route.page === "library" ||
      route.page === "story" ||
      route.page === "volume",
  );
  // Mục đang ở trên thanh điều hướng (P-F22): màn mô-đun thuộc Cài đặt khi đăng ký ở đó, còn lại thuộc Thư viện.
  // Tách khỏi `inLibrary`, `inSettings` vì hai biến đó còn quyết định tiêu đề và nội dung trang.
  const featureInSettings = $derived(
    route.page === "feature" && findFeatureView(route.id)?.place === "settings",
  );
  const libraryCurrent = $derived(
    inLibrary || (inFeature && !featureInSettings),
  );
  const settingsCurrent = $derived(inSettings || featureInSettings);
  // Đường dẫn mà trang Truyện, trang Quyển và Soạn thảo báo lên khi đọc xong tên (phiếu P-F63).
  let pagePlace = $state.raw<string[] | null>(null);
  const reportPlace = (next: string[] | null) => (pagePlace = next);
  // Chỗ đang ở trên dải khung và thanh tác vụ (A19 mục 1, số 2); `null` khi Soạn thảo chưa đọc xong tên.
  // Màn mô-đun là tab của trang Truyện (Cần xử lý, Tiến độ) vẫn thuộc Thư viện như ở thanh điều hướng (P-F22), nên
  // giữ «Thư viện» đứng trước tên Truyện.
  const placeNow = $derived(
    inShell && inStudio
      ? pagePlace
      : inShell && inLibrary
        ? route.page === "library" || pagePlace === null
          ? [t("shell.nav.library")]
          : route.page === "story" && route.tab !== undefined
            ? [t("shell.nav.library"), ...pagePlace]
            : pagePlace
        : inShell && inSearch
          ? [t("shell.nav.search")]
          : inShell && inSettings
            ? [
                t("shell.nav.settings"),
                t(`settings_general.group.${group}`),
                // Nhóm Dữ liệu chỉ có một mục con đang chạy (B4, tiêu đề khung).
                ...(group === "data" ? [t("settings.backup.tab")] : []),
              ]
            : [t("shell.frame.app_name")],
  );
  // Chưa đọc xong thì giữ chữ đang hiện, không nháy qua tên ứng dụng.
  let place = $state.raw(
    untrack(() => placeNow) ?? [t("shell.frame.app_name")],
  );
  $effect.pre(() => {
    if (placeNow !== null) place = placeNow;
  });

  function storyHref(storyId: StoryId): string {
    return routeHref({ page: "story", storyId });
  }

  function volumeHrefIn(storyId: StoryId): (volumeId: VolumeId) => string {
    return (volumeId) => routeHref({ page: "volume", storyId, volumeId });
  }

  function docHref(target: DocTarget): string {
    return routeHref({ page: "studio", target });
  }

  function openStory(storyId: StoryId) {
    navigate({ page: "story", storyId });
  }

  function openDoc(target: DocTarget) {
    navigate({ page: "studio", target });
  }

  // Cảnh vừa bấm ở Timeline, để Soạn thảo tô và cuộn tới (phiếu P-F26).
  let sceneOpening = $state.raw<SceneOpening | null>(null);
  // Bản đã lưu vừa bấm ở Tiến độ (phiếu P-F46).
  let savedOpening = $state.raw<SavedOpening | null>(null);
  // Cột hay bảng mở kèm khi «Thư viện chức năng» đưa về nơi đang viết (phiếu P-F70).
  let aidOpening = $state.raw<AidOpening | null>(null);

  // Ghi chỗ đang xem vào mục lịch sử của màn trước khi đi, nên Lùi và nút quay lại đều về đúng chỗ.
  function openFromFeature(
    id: string,
    target: DocTarget,
    scene: OpenedScene | null,
    returnTo: URLSearchParams,
    aid?: WritingAid,
  ) {
    if (route.page !== "feature" || route.id !== id || isWindowClosing())
      return;
    setFeatureParams(id, returnTo);
    sceneOpening = scene && { target, scene };
    aidOpening = aid ? { target, aid } : null;
    openDoc(target);
  }

  function openSearchResult(opening: SearchOpenTarget) {
    if (route.page !== "search" || isWindowClosing()) return;
    const { target: writing, address } = writingPlace;
    // Xem kết quả không đổi chỗ đang viết, kể cả khi chỗ đó chỉ là bài mở sau cùng.
    if (writing) writingPlace.write(writing);
    searchArrival = { opening, writing };
    openDoc(address ?? opening.target);
  }

  function searchPlaced(frameId: string | null, opening: SearchOpenTarget) {
    if (searchArrival?.opening === opening) searchArrival = null;
    if (frameId === null) return;
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Thay cả bảng, không sửa tại chỗ.
    searchOpenings = new Map(searchOpenings).set(frameId, opening);
  }

  // Khung đang hiện mốc cũ thì vẫn khóa bằng mốc đó.
  function searchLeft(doc: DocTarget) {
    searchOpenings = new Map(
      [...searchOpenings].filter(
        ([, { snapshot, target }]) =>
          snapshot !== null || !sameDoc(target, doc),
      ),
    );
  }

  async function openMainFromSnapshot(opening: SearchOpenTarget) {
    const adapter = searchCommands;
    if (!opening.snapshot || !adapter || isWindowClosing()) return;
    const { target, open } = await adapter.searchTargetResolve({
      hit: opening.hit,
      version: "main_tip",
    });
    if (route.page !== "studio" || isWindowClosing()) return;
    return open ?? target.status;
  }

  // Lượt tạo bản thảo của trang đang xem; `home` trống là Thư viện. Chưa có kết quả thì bấm lại cùng chỗ gửi lại
  // cùng `op_id` (MHT-06); rời trang là ý định mới.
  let draftRequest: { home: DraftHome | null; opId: OpId } | null = null;
  let creatingDraft = $state(false);
  let draftError = $state.raw<unknown>(null);
  let draftErrorSlot = $state<HTMLElement>();

  function requestDraft(home: DraftHome | null): OpId {
    if (
      draftRequest?.home?.context_id !== home?.context_id ||
      draftRequest?.home?.volume_id !== home?.volume_id
    )
      draftRequest = null;
    draftRequest ??= { home, opId: newOpId() };
    return draftRequest.opId;
  }

  // Tạo bản thảo rồi vào thẳng vùng viết. Tên đang sửa được lưu trước (Ctrl+N không làm ô tên mất focus), rồi tới
  // cổng kết phiên nếu đang ở Studio (17 §5.2): lưu lỗi thì ở lại, không để lại bản trống thừa. Tác giả đã đi
  // nơi khác trong lúc chờ thì không kéo họ về.
  async function newDraft(home: DraftHome | null) {
    if (creatingDraft || leavingTo !== null || isWindowClosing()) return;
    if (vaultReadOnly) {
      // Thư viện đã có dải báo chỉ đọc: nói cùng một câu.
      showToast({
        message: t(
          route.page === "library"
            ? "loi.vault.read_only"
            : "library.draft.locked",
        ),
      });
      return;
    }
    creatingDraft = true;
    draftError = null;
    const from = routeVersion;
    const moved = () =>
      routeVersion !== from || leavingTo !== null || isWindowClosing();
    let gated = false;
    try {
      if (!(await finishTitleEdits()) || moved()) return;
      if (route.page === "studio") {
        // Các màn còn chữ chưa lưu được hỏi trước khi khép phiên viết (P-E29).
        const left = (await leaveScreen()) === "left";
        leaveQuestion?.finish();
        if (!left || moved()) return;
        gated = true;
      }
      const target = await library.createDraft(requestDraft(home), home);
      if (moved()) return;
      if (target === null) {
        showToast({ message: t("library.draft.locked") });
        if (gated) reopenDoc();
        return;
      }
      freshDoc = target;
      const next: Route = { page: "studio", target };
      // Bản trống được mở lại có thể chính là Doc vừa kết phiên: địa chỉ không đổi nên không có hashchange.
      if (routeHref(next) === routeHref(route)) show(next);
      else navigate(next);
    } catch (received) {
      if (moved()) return;
      draftError = received;
      if (gated) reopenDoc();
      await tick();
      draftErrorSlot?.scrollIntoView({ block: "nearest" });
    } finally {
      creatingDraft = false;
    }
  }

  // Địa chỉ đi theo bản chính của Soạn thảo, không thêm mục lịch sử (P-B95, Bất biến 8). Đang chờ rời Studio thì địa
  // chỉ đã là đích mới, chỉ ghi lại chỗ sẽ ở lại.
  function followMain(target: DocTarget) {
    if (route.page !== "studio" || docHref(target) === routeHref(route)) return;
    const place: StudioRoute = { page: "studio", target };
    route = place;
    visitStudio(place);
    // Lối về bài đang viết cần tên hiện hành của nó.
    placeChecks += 1;
    if (leavingTo === null) replaceRoute(route, trail);
  }

  // Phiên đã khép mà không có bản thảo để sang: khung đang sửa nhận lại quyền để viết tiếp. Kết quả Tìm kiếm đang xem ở
  // khung Chính thì giữ nguyên.
  let staying = $state(false);
  function reopenDoc() {
    staying = true;
    searchOpenings = snapshotsOnly(searchOpenings);
    startupResume = null;
    restoredPlaces = null;
    routeVersion += 1;
  }

  // Ngữ cảnh mới của các Doc đã dời trong phiên. Lịch sử, đường quay lại và nút Viết còn giữ đích cũ; đổi khi
  // nhận tuyến thay vì sửa từng mục.
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Chỉ đọc trong lượt xử lý, không vẽ theo.
  const movedDocs = new Map<DocId, ContextId>();

  function settled(target: DocTarget): DocTarget {
    const context_id = movedDocs.get(target.doc_id);
    return context_id === undefined ? target : { ...target, context_id };
  }

  function settle<T extends Route>(place: T): T {
    return place.page === "studio"
      ? { ...place, target: settled(place.target) }
      : place;
  }

  // Bài vừa sang ngữ cảnh khác, dù ở khung nào; bài ở địa chỉ thì địa chỉ và nút quay lại theo nơi vừa nhận.
  function rehome({ target, story_id, volume_id }: DraftMoved) {
    movedDocs.set(target.doc_id, target.context_id);
    if (pointDoc) pointDoc = settled(pointDoc);
    if (studioSpace) {
      studioSpace = rehomeDoc(studioSpace, target);
      rememberLayout(studioSpace);
    }
    trail = trail.map(settle);
    if (lastStudio) lastStudio = settle(lastStudio);
    writingPlace.rehome(settled);
    searchReturn = settle(searchReturn);
    settingsReturn = settle(settingsReturn);
    if (searchHint.target)
      searchHint = { ...searchHint, target: settled(searchHint.target) };
    searchOpenings = rehomeOpenings(searchOpenings, target);
    if (route.page !== "studio" || route.target.doc_id !== target.doc_id)
      return;
    trail = [
      volume_id === null
        ? { page: "story", storyId: story_id }
        : { page: "volume", storyId: story_id, volumeId: volume_id },
    ];
    const place: StudioRoute = { page: "studio", target };
    route = place;
    visitStudio(place);
    if (leavingTo === null) replaceRoute(route, trail);
  }

  // Hai hộp của bản thảo (phiếu P-B60); luật của lượt dời ở `draft-move.svelte.ts`.
  const draftMoves = new DraftMoves({
    finishTitles: finishTitleEdits,
    hold: (doc, kept) =>
      studioPage?.holdDoc(doc, kept) ??
      Promise.resolve({ seat: null, release: () => undefined }),
    rehome,
    isOpen: ({ doc_id }) =>
      route.page === "studio" &&
      (studioSpace?.tabs ?? []).some(({ frames }) =>
        frames.some(({ docId, snapshot }) => docId === doc_id && !snapshot),
      ),
    reread: (doc) => studioPage?.rereadDoc(doc),
    openDoc,
    focusEditor,
    toast: showToast,
  });

  function focusEditor(back: boolean) {
    void tick().then(() => {
      const { document } = globalThis;
      if (
        route.page === "studio" &&
        (back || document.activeElement === document.body)
      )
        document
          .querySelector<HTMLElement>("main [contenteditable=true]")
          ?.focus();
    });
  }

  // F11 là phím Tập trung của Soạn thảo; ở đâu cũng không cho WebView2 bật toàn màn hình (P-E87).
  function blockFullScreen(event: KeyboardEvent) {
    if (event.key === "F11" || event.code === "F11") event.preventDefault();
  }

  // Luôn chặn mặc định: WebView2 mở cửa sổ mới khi nhận Ctrl+N.
  function windowKeys(event: KeyboardEvent) {
    if (captureKey(event)) return;
    draftKey(event);
    // Soạn thảo cuộn trong từng khung.
    if (pane && !(inStudio && inShell)) scrollByKey(event, pane);
  }

  function draftKey(event: KeyboardEvent) {
    if (
      event.ctrlKey &&
      event.key === "," &&
      !event.altKey &&
      !event.metaKey &&
      !event.shiftKey
    ) {
      if (
        !event.repeat &&
        !event.isComposing &&
        workspaceOpened &&
        inShell &&
        !globalThis.document.querySelector("dialog[open]")
      ) {
        event.preventDefault();
        navigate({ page: "settings" });
      }
      return;
    }
    // Đang ghép chữ thì Windows báo `key` là «Process», chỉ `code` còn cho biết phím nào.
    if (
      event.ctrlKey &&
      event.shiftKey &&
      !event.altKey &&
      !event.metaKey &&
      (event.key.toLowerCase() === "f" ||
        (event.isComposing && event.code === "KeyF"))
    ) {
      event.preventDefault();
      if (
        event.repeat ||
        !inShell ||
        globalThis.document.querySelector("dialog[open]") !== null
      )
        return;
      void (event.isComposing ? commitWord() : Promise.resolve()).then(() => {
        if (route.page === "search") {
          searchPage?.focusQuery();
          return;
        }
        if (route.page === "studio") searchFor(studioPage?.searchText() ?? "");
        searchFocusRow = false;
        navigate({ page: "search" });
      });
      return;
    }
    if (
      !event.ctrlKey ||
      event.shiftKey ||
      event.altKey ||
      event.metaKey ||
      event.key.toLowerCase() !== "n"
    )
      return;
    event.preventDefault();
    const { document } = globalThis;
    if (
      event.repeat ||
      !inShell ||
      document.querySelector("dialog[open]") !== null
    )
      return;
    void (event.isComposing ? commitWord() : Promise.resolve()).then(() =>
      newDraft(null),
    );
  }

  // Hộp «Ghi ý» ở mọi màn ngoài Soạn thảo (P-F11); trong Soạn thảo ô ở con trỏ bắt phím trước (P-E29).
  let captureDialog = $state<{
    show(scope: string): Promise<void>;
    close(): void;
  }>();

  // Hộp thuộc màn đang đứng: đổi màn thì đóng.
  $effect(() => {
    void routeVersion;
    captureDialog?.close();
  });

  function captureKey(event: KeyboardEvent): boolean {
    if (inStudio || chordOf(event) !== DEFAULT_BINDINGS["quick_idea"])
      return false;
    event.preventDefault();
    const { document } = globalThis;
    if (event.repeat || !inShell || document.querySelector("dialog[open]"))
      return true;
    const focused = document.activeElement;
    void (event.isComposing ? commitWord() : Promise.resolve()).then(() => {
      // Trả focus trước khi mở, để hộp biết chỗ quay về.
      if (event.isComposing && focused instanceof HTMLElement) focused.focus();
      void captureDialog?.show(storyOf(route));
    });
    return true;
  }

  // Truyện của trang đang đứng; rỗng khi trang không thuộc Truyện nào.
  function storyOf(at: Route): string {
    if (at.page === "story" || at.page === "volume") return at.storyId;
    // Tab của Thư viện mở bằng địa chỉ cũng mang Truyện, như trang riêng trước đây (phiếu P-F97).
    if (at.page !== "feature" && at.page !== "library") return "";
    return at.params?.get("story") ?? "";
  }

  // Truyện mà phần sửa ở màn đang mở thuộc về; `null` là màn chung, `undefined` là chưa biết. Trang hồ sơ, Timeline
  // không ghi Truyện trong địa chỉ nên theo nơi đã mở trang đó.
  const screenStory = $derived.by((): StoryId | null | undefined => {
    if (phase !== "ready") return undefined;
    if (route.page === "studio") return studioStory;
    const shown = [route, ...trail].find(
      (at) =>
        at.page !== "feature" ||
        at.params.has("story") ||
        findFeatureView(at.id)?.place !== "page",
    );
    if (shown === undefined) return null;
    if (shown.page === "studio") return lastStudioStory;
    return (storyOf(shown) || null) as StoryId | null;
  });
  let reportedStory: StoryId | null | undefined;

  // Lõi chỉ biết kho vừa đổi, không biết Truyện nào; màn đang mở nói hộ cho lượt tự sao lưu kế (phiếu P-C47).
  $effect(() => {
    if (phase !== "ready") {
      reportedStory = undefined;
      return;
    }
    const story = screenStory;
    // Đổi trang trong cùng Truyện cũng xét lại, để lượt báo lỗi có lần gửi sau.
    void route;
    if (story === undefined || story === reportedStory) return;
    reportedStory = story;
    commands
      .vaultBackupAuto({
        op_id: newOpId(),
        trigger: "screen_changed",
        ...(story === null ? {} : { scope: { story_id: story } }),
      })
      .catch(() => {
        // Lõi còn nhớ Truyện trước: lần đổi trang kế, kể cả trong cùng Truyện, phải báo lại.
        if (reportedStory === story) reportedStory = undefined;
      });
  });

  // Chốt từ đang ghép (Telex, VNI) và chờ editor báo nội dung, để cổng kết phiên lưu cả từ đó (MHT-12).
  async function commitWord() {
    const focused = globalThis.document.activeElement;
    if (focused instanceof HTMLElement) focused.blur();
    await new Promise((resolve) => globalThis.setTimeout(resolve, 0));
  }

  const startupScreens: StartupScreen[] = [];

  function observeStartupScreen(screen: StartupScreen) {
    if (!startupScreens.includes(screen)) startupScreens.push(screen);
  }

  $effect(() => {
    // Hộp chọn do lệnh mở kho giữ. Chờ lệnh và chờ tải Kệ không tính là một màn làm việc.
    if (route.page === "vault_status" || phase === "closed") {
      observeStartupScreen("other");
    } else if (
      phase === "failed" ||
      phase === "locked" ||
      phase === "missing" ||
      phase === "resume_failed"
    ) {
      observeStartupScreen("error");
    } else if (phase === "ready" && route.page !== "library") {
      observeStartupScreen("other");
    }
  });

  function libraryReady() {
    void tick().then(() => {
      if (phase !== "ready" || route.page !== "library") return;
      if (!startupScreens.includes("library")) {
        observeStartupScreen("library");
        if (isStartupLibrary(startupScreens))
          markReady(commands, "library_ready");
      }
      vaultUsable();
      void checkSameDrive();
    });
  }

  function isTimeline(place: Route | undefined): place is Route {
    return place?.page === "feature" && place.id === "timeline";
  }

  function samePlace(a: Route, b: Route): boolean {
    return a.page === "feature" && b.page === "feature"
      ? a.id === b.id
      : routeHref(a) === routeHref(b);
  }

  // Đường quay lại của `next`. Mục lịch sử cũ đã ghi sẵn thì dùng lại. Nơi đã có trên đường thì cắt về đó thay vì
  // nối thêm, nên đi vòng qua nhiều màn, Tìm kiếm hay Cài đặt vẫn ra được nơi mở đầu tiên.
  function trailTo(next: Route): readonly Route[] {
    if (next.page === "feature" || next.page === "studio") {
      const saved = savedTrail();
      if (saved !== null) return saved;
    }
    if (next.page === "studio") {
      // Sang Doc khác từ Studio giữ nơi đã mở Doc trước; quay về từ Tìm kiếm, Cài đặt lấy lại đường cũ.
      if (route.page === "studio") return trail;
      // Giữ cả nơi đã mở Timeline, để từ Chương về Timeline rồi vẫn ra được nơi đó. Xét trước lượt cắt: cảnh có thể
      // thuộc chính Chương vừa viết, đã nằm trên đường; chỉ bỏ mục cũ của Chương đó.
      if (isTimeline(route))
        return [route, ...trail.filter((place) => !samePlace(place, next))];
      const back = trail.findIndex((place) => samePlace(place, next));
      if (back >= 0) return trail.slice(back + 1);
      return inLibrary ? [route] : [];
    }
    if (
      next.page !== "feature" &&
      next.page !== "search" &&
      next.page !== "settings"
    )
      return [];
    const here = [route, ...trail];
    const visited = here.findIndex((place) => samePlace(place, next));
    return visited < 0 ? here : here.slice(visited + 1);
  }

  // Thay địa chỉ cũ, để Lùi không đưa lại về Truyện không còn.
  function leaveMissingStory() {
    const next: Route = { page: "library" };
    replaceRoute(next);
    show(next);
  }

  function setFeatureParams(id: string, params: URLSearchParams) {
    route = { page: "feature", id, params };
    replaceRoute(route, trail);
  }

  function show(received: Route) {
    const next = settle(received);
    settingsQuery = "";
    if (next.page === "settings" && next.group) group = next.group;
    draftMoves.dismiss();
    // Tìm kiếm, Cài đặt đã có trên đường đi thì đây là lượt quay về: nơi trở lại là nơi mở trang đó lúc đầu,
    // không phải màn vừa rời.
    const returning = trail.some(({ page }) => page === next.page);
    trail = trailTo(next).map(settle);
    const opener = trail[0] ?? { page: "library" };
    arrival = arrivalAt(next);
    if (next.page === "feature" || next.page === "studio")
      replaceRoute(next, trail);
    else if (arrival) {
      // Đổi địa chỉ cũ `#/p/<id>` thành địa chỉ hiện tại, và đánh dấu mục lịch sử này đã tới một lần. Lùi ngay sau khi
      // mở thì địa chỉ đã sang nơi khác trước khi sự kiện này tới: mục đó là của nơi khác, không ghi đè.
      const here = parseRoute(globalThis.location.hash);
      if (routeHref(here) === routeHref(next)) replaceRoute(next, []);
    } else if (next.page === "story") {
      // Địa chỉ cũ của một tab, hay tab vừa bị tắt, đổi thành địa chỉ hiện tại ngay trong mục lịch sử đó. Địa chỉ đã
      // sang nơi khác khi sự kiện này mới tới thì mục đó là của nơi khác, không ghi đè.
      const { hash } = globalThis.location;
      const here = parseRoute(hash);
      if (
        here.page === "story" &&
        here.storyId === next.storyId &&
        hash !== routeHref(next)
      )
        replaceRoute(next);
    }
    if (next.page === "settings" && route.page !== "settings") {
      settingsReturn = opener;
      settingsReturnLabel =
        opener.page === "studio"
          ? t("settings.page.return_writing")
          : opener.page === "story" ||
              opener.page === "volume" ||
              opener.page === "search" ||
              opener.page === "feature"
            ? t("settings.page.return_previous")
            : t("settings.page.return_library");
    }
    unreportedLeave = leaveTrigger(route) ?? unreportedLeave;
    if (unreportedLeave === leaveTrigger(next)) unreportedLeave = null;
    else if (
      unreportedLeave &&
      next.page !== "settings" &&
      next.page !== "search"
    ) {
      reportBackup(unreportedLeave);
      unreportedLeave = null;
    }
    // Dải 2d thuộc đích mở đầu. Chỉ kết thúc khi tuyến mới thật sự được nhận.
    if (
      phase === "ready" &&
      notice === "forced_close" &&
      (route.page !== next.page || routeHref(route) !== routeHref(next))
    ) {
      dismissNotice();
    }

    if (next.page === "search" && route.page !== "search") {
      // Quay về Tìm kiếm từ màn khác thì nơi trở lại vẫn là nơi cũ, nên giữ tên đã ghi.
      if (samePlace(opener, route))
        searchReturnName = placeName(route, pagePlace);
      else if (!samePlace(opener, searchReturn))
        searchReturnName = placeName(opener, null);
      searchReturn = opener;
    }
    if (
      next.page === "search" &&
      route.page !== "search" &&
      (!returning || wholeStory)
    ) {
      searchPreferences.preferCurrentDraft =
        route.page === "studio" && !wholeStory;
      if (route.page === "studio") searchHint = { target: route.target };
      else if (route.page === "volume")
        searchHint = { storyId: route.storyId, volumeId: route.volumeId };
      else if (route.page === "story") searchHint = { storyId: route.storyId };
      // Chưa mở Truyện nào thì không giữ gợi ý của lần trước, để «Truyện đang mở» luôn đúng.
      else searchHint = lastStudio ? { target: lastStudio.target } : {};
      const { kind, key, was } = searchPreferences.scope;
      searchPreferences.scope = wholeStory
        ? { kind: "story", key: null }
        : { kind, key: null, was: key ?? was };
    }
    wholeStory = false;
    if (next.page !== "search") searchFocusRow = true;
    if (next.page !== "studio") searchArrival = null;
    // Rời Soạn thảo thì chỉ khung để xem còn giữ kết quả; khung viết được mở lại ở con trỏ của nó.
    if (next.page !== "studio" && studioSpace)
      searchOpenings = keepOpenings(
        searchOpenings,
        studioSpace.tabs
          .flatMap(({ frames }) => frames)
          .filter(
            ({ openedBy, oldRevision }) =>
              openedBy === "search" || oldRevision !== undefined,
          ),
      );
    staying = false;
    if (
      next.page !== "studio" ||
      sceneOpening === null ||
      docHref(sceneOpening.target) !== routeHref(next)
    )
      sceneOpening = null;
    savedOpening = next.page === "studio" ? (next.saved ?? null) : null;
    if (
      next.page !== "studio" ||
      aidOpening === null ||
      docHref(aidOpening.target) !== routeHref(next)
    )
      aidOpening = null;
    if (next.page === "studio") visitStudio(next);
    else if (route.page === "studio") void layoutKeeper.flush();
    route = next;
    shownEntry = historyKey();
    routeVersion += 1;
    startupResume =
      cardResume &&
      samePlace(next, { page: "studio", target: cardResume.target })
        ? cardResume
        : null;
    if (startupResume) writingPlace.write(startupResume.target);
    restoredPlaces = null;
    cardResume = null;
    draftRequest = null;
    draftError = null;
  }

  let leaveQuestion = $state<{
    ask(reason: "screen" | "vault"): Promise<boolean>;
    askToClose(): void;
    finish(): void;
  }>();

  // Tên đang sửa tại chỗ tự lưu lúc rời đi, lưu lỗi mới hỏi. Chỉ đăng ký khi có ô tên đang mở, để không ô nào mở thì
  // đổi màn ngay (P-F25).
  onMount(() =>
    watchTitleEdits(() =>
      registerPendingSave(async () =>
        (await withDeadline(finishTitleEdits())) === true ? "done" : "ask",
      ),
    ),
  );

  // Vì sao chưa rời được: tác giả chọn ở lại (gồm cả lúc cửa sổ đang đóng), hay còn phần chưa lưu được.
  type Held = "stay" | "unsaved";

  // Chờ các màn đã đăng ký, hỏi nếu cần. Đi được thì nơi gọi chạy hàm trả về khi đã chắc chắn đi, rồi báo
  // `leaveQuestion.finish()` dù đi được hay không.
  async function settleScreens(
    reason: "screen" | "vault",
  ): Promise<(() => void) | Held> {
    const outcome = await sendPendingSaves(reason === "vault", reason);
    if (outcome === "done") return () => undefined;
    if (isWindowClosing()) return "stay";
    if (outcome === "blocked") return "unsaved";
    const discard = askedDiscards();
    return (await leaveQuestion?.ask(reason)) ? discard : "stay";
  }

  // Các màn đã đăng ký lưu trước, phiên viết khép sau cùng (P-E60, bất biến 4).
  async function leaveScreen(): Promise<"left" | Held> {
    const discard = hasPendingSaves()
      ? await settleScreens("screen")
      : () => undefined;
    if (typeof discard === "string") return discard;
    const ended = route.page !== "studio" || (await endActiveSession());
    // Cửa sổ bắt đầu đóng trong lúc chờ thì lượt này không đi nữa.
    if (isWindowClosing()) return "stay";
    if (!ended) return "unsaved";
    discard();
    return "left";
  }

  // Rời Studio đi qua cổng kết phiên, rời màn khác đi qua cổng lưu chung: lưu xong mới đổi tuyến; lưu lỗi thì ở lại và
  // trả địa chỉ cũ. Không màn nào đăng ký thì đổi ngay trong cùng lượt.
  // Cửa sổ đang đóng thì không nhận điều hướng nào (17 §5.2, bất biến 7).
  function followHash(event: HashChangeEvent) {
    const { hash } = new URL(event.newURL);
    if (awaitsSampleViews(hash)) {
      void loadSampleViews().then(() => {
        if (globalThis.location.hash === hash) followHash(event);
      });
      return;
    }
    const next = parseRoute(hash);
    // Vừa về lại mục của màn đang hiện: không rời đi đâu. `routeHref` gộp trang không có vào Thư viện và bỏ bản đã lưu,
    // nên xét riêng hai điều đó: đổi địa chỉ hai lần liền thì lượt sau cũng tới khi lịch sử đã đứng ở mục của nó.
    if (
      leavingTo === null &&
      historyKey() === shownEntry &&
      next.page === route.page &&
      !(next.page === "studio" && next.saved) &&
      routeHref(next) === routeHref(route)
    )
      return;
    if (isWindowClosing()) {
      void stayHere();
      return;
    }
    leaveFor(next);
  }

  // Ghi lại địa chỉ sau khi về, vì bản chính của Soạn thảo có thể đã đổi trong lúc chờ.
  async function stayHere() {
    await returnTo(shownEntry);
    if (leavingTo !== null) return;
    replaceRoute(route, trail);
    shownEntry = historyKey();
  }

  function leaveFor(next: Route) {
    if (route.page !== "studio" && !hasPendingSaves()) {
      show(next);
      return;
    }
    const waiting = leavingTo !== null;
    leavingTo = next;
    if (waiting) return;
    void leaveScreen().then((result) => {
      const target = leavingTo;
      leavingTo = null;
      if (result === "left" && target !== null && !isWindowClosing())
        show(target);
      else void stayHere();
      leaveQuestion?.finish();
    });
  }

  async function dropAndClose() {
    if (await discardScreensAndClose()) await destroyWindow();
  }

  // Điểm Viết tiếp cấp không gian: có điểm thì vào Studio, đọc được mà không có điểm thì ở Thư viện, đọc lỗi thì
  // hiện lỗi kèm nút đọc lại với mọi mã lỗi (17 §5.2, bất biến 5).
  async function resumeAtStartup(read = () => findStartupResume(commands)) {
    phase = "opening";
    startError = null;
    // Địa chỉ chỉ định một màn thì ở lại màn đó, kể cả Thư viện; chỉ Soạn thảo và địa chỉ trống đi theo điểm
    // Viết tiếp (P-F28).
    const staysPut = () =>
      (initialHash !== "" && route.page !== "studio") ||
      (route.page === "story" && route.tab !== undefined) ||
      route.page === "settings" ||
      route.page === "feature" ||
      route.page === "feature_list";
    if (staysPut()) {
      phase = "ready";
      return;
    }
    try {
      const resume = await read();
      // Không có điểm thì ở Thư viện như trước, bố cục chờ tới lúc vào Soạn thảo. Đích dự phòng không phải nơi tác giả
      // vừa viết, nên không mở thêm khung.
      const point = resume === null || resume.fallback ? null : resume.target;
      const reopened =
        resume === null || openedLayout === null || staysPut()
          ? null
          : reopenStudio(openedLayout, point, t("studio.page.title"));
      if (point !== null) pointDoc = point;
      if (resume !== null && openedLayout !== null && reopened !== null) {
        const { space, address, editing } = reopened;
        studioSpace = space;
        restoredPlaces = openedLayout.places;
        // Điểm Viết tiếp chỉ đặt con trỏ, và chỉ ở khung đang sửa.
        startupResume =
          editing !== null && sameDoc(editing, resume.target) ? resume : null;
        const place: StudioRoute = { page: "studio", target: address };
        route = place;
        visitStudio(place);
        writingPlace.write(editing ?? address);
        replaceRoute(route);
      } else if (resume !== null && !staysPut()) {
        startupResume = resume;
        const place: StudioRoute = { page: "studio", target: resume.target };
        route = place;
        visitStudio(place);
        writingPlace.write(place.target);
        replaceRoute(route);
      } else if (reopening && !staysPut()) {
        route = { page: "library" };
        replaceRoute(route);
      }
      phase = "ready";
    } catch (received) {
      startError = received;
      phase = "resume_failed";
    }
  }

  // Đọc điểm lỗi mãi thì tác giả vẫn vào được Thư viện như khi chưa có điểm. Điểm cũ giữ nguyên trong kho (P-G40).
  function openLibraryWithoutPoint() {
    route = { page: "library" };
    replaceRoute(route);
    void resumeAtStartup(() => Promise.resolve(null));
  }

  // Bấm thẻ ở Thư viện: đọc lại điểm lúc bấm, vì điểm có thể đã đổi từ lúc thẻ hiện.
  async function resumeFromCard(): Promise<boolean> {
    const resume = await findStartupResume(commands, "manual");
    if (resume === null) return false;
    if (route.page !== "library") return true;
    cardResume = resume;
    navigate({ page: "studio", target: resume.target });
    return true;
  }

  // «Hiện khi viết» ở thông báo đặt mục tiêu ghi đúng chỗ Cài đặt ghi (P-F51, ca 6).
  provideGoalOnStatusBar({
    shown: () => appearance.statusItems.today_goal,
    show: () =>
      preferences.change({
        ...appearance,
        statusItems: { ...appearance.statusItems, today_goal: true },
      }),
  });

  const studioStatus = $derived<StudioStatusOptions>({
    enabled: appearance.statusItems,
    chapterLength: appearance.chapterLength,
    ontoggle: (id: StatusItemId) =>
      preferences.change({
        ...appearance,
        statusItems: {
          ...appearance.statusItems,
          [id]: !appearance.statusItems[id],
        },
      }),
    readBackup: async (scope: BackupScope | null) =>
      settingsBackup ? readLastBackup(settingsBackup.commands, scope) : null,
    backupChanges,
    onreview: (story: StoryId) =>
      navigate({ page: "story", storyId: story, tab: "review-queue" }),
    onbackup: () => navigate({ page: "settings", group: "data" }),
    recovery: settingsBackup &&
      recoveryRun && { source: settingsBackup, run: recoveryRun },
    vaultFolder,
  });

  async function showVaultGate(
    screen: "closed" | "locked" | "missing" | "failed",
    action: symbol,
  ) {
    let targets: VaultLastGetRes | null = null;
    let lookupError: unknown = null;
    let rebuilt: VaultRegistryListRes | null = null;
    try {
      targets = await commands.vaultLastGet({});
      // Chỉ đọc số Chương của từng kho khi sổ vừa dựng lại, nên kho chưa từng mở thì mới phải hỏi.
      if (targets.last_opened === null) rebuilt = await readRebuiltVaults();
    } catch (received) {
      lookupError = received;
    }
    if (activeVaultAction !== action) return;
    rebuiltVaults = rebuilt;
    vaultTargets = targets;
    vaultLookupError = lookupError;
    // Nếu IPC trả sổ hợp lệ mà thiếu đích đang bị giữ, hiện lỗi mở kho chung như trước.
    const shown =
      screen === "locked" && targets !== null && targets.last_attempt === null
        ? "failed"
        : screen;
    // Lượt khởi động lỗi khi máy chưa mở được kho nào là lượt tự dựng kho đầu tiên (P-E78, ca 5).
    const firstVault =
      lastOpen?.request.vault_folder === null && targets?.last_opened === null;
    phase = shown === "failed" && firstVault ? "closed" : shown;
  }

  // Sổ kho bị mất và vừa dựng lại từ các bản làm việc còn đọc được (phiếu P-C47); rỗng khi sổ còn nguyên.
  let rebuiltVaults = $state.raw<VaultRegistryListRes | null>(null);

  async function readRebuiltVaults() {
    try {
      const listed = await commands.vaultRegistryList({});
      return listed.rebuilt ? listed : null;
    } catch {
      // Màn vẫn còn các lối mở kho khác.
      return null;
    }
  }

  async function continueStartup() {
    await incidentRead;
    if (initialHash === "" || reopening) {
      await resumeAtStartup();
    } else {
      phase = "ready";
    }
  }

  // Giữ cùng một lượt từ lúc mở hộp chọn tới khi cập nhật màn và điểm Viết tiếp.
  // Mọi ngả vào dùng cổng này, kể cả khi hộp chọn gốc vẫn để WebView nhận bàn phím.
  async function runVaultAction(run: (action: symbol) => Promise<void>) {
    if (activeVaultAction !== null) return;
    const action = Symbol();
    activeVaultAction = action;
    try {
      await run(action);
    } finally {
      if (activeVaultAction === action) activeVaultAction = null;
    }
  }

  async function openVault(
    req: VaultOpenReq,
    action: symbol,
    landing: VaultLanding,
    purpose: VaultPurpose,
  ) {
    const discard = await settleScreens("vault");
    if (typeof discard === "string") return;
    // Màn đang đứng: thư mục lạ chỉ hỏi, hủy thì về đúng màn này.
    const before = { phase, startError, lastOpen };
    let attempted = req;
    lastOpen = { request: req, landing, purpose };
    phase = "opening";
    startError = null;
    vaultPickError = null;
    damage.reset();
    leaveQuestion?.finish();
    try {
      await preferences.drain();
      await layoutKeeper.flush();
      let opened = await commands.vaultOpen(req);
      if (activeVaultAction !== action) return;
      if (
        opened.status === "unknown" &&
        purpose === "create" &&
        opened.backup.kind === "none"
      ) {
        // Tác giả đã chọn tạo và ở đó không có gì của Lilikan: dựng luôn, vẫn là lượt cũ (MHT-06).
        const request = {
          ...req,
          vault_folder: opened.vault_folder,
          create_new: true,
        };
        attempted = request;
        lastOpen = { request, landing, purpose };
        opened = await commands.vaultOpen(request);
        if (activeVaultAction !== action) return;
      }
      if (opened.status === "unknown") {
        vaultQuestion = {
          request: req,
          landing,
          purpose,
          folder: opened.vault_folder,
          backup: opened.backup,
        };
        lastOpen = before.lastOpen;
        if (before.phase === "opening") {
          await showVaultGate("closed", action);
        } else {
          startError = before.startError;
          phase = before.phase;
        }
        return;
      }
      if (opened.status !== "opened") {
        workspaceOpened = false;
        await showVaultGate("closed", action);
        return;
      }
      // Chỉ bỏ trạng thái của màn trước khi đã mở được kho (P-E71). Chữ bỏ thuộc kho cũ nên bỏ trước khi đổi tên kho.
      discard();
      vaultTargets = null;
      vaultLookupError = null;
      workspaceOpened = false;
      await preferences.load();
      workspaceOpened = true;
      studioSpace = null;
      searchOpenings = new Map();
      restoredPlaces = null;
      openedLayout = await openLayout(
        commands,
        layoutKeeper,
        {
          tab: (id) => realFeatureViews("tab").some((view) => view.id === id),
          frame: (id) => id === PROFILE_VIEW,
        },
        appearance.restoreTabs,
      );
      studioSpace = openedLayout.space;
      pointDoc = openedLayout.resume;
      readingPlaces = openedLayout.reading;
      if (openedLayout.dropped > 0) {
        showToast({
          message: t("studio.page.frames_dropped", {
            count: openedLayout.dropped,
          }),
        });
        // Ghi lại bố cục đã bớt khung, để lần mở sau không báo lại.
        if (studioSpace) rememberLayout(studioSpace);
      }
      lastStudio =
        landing === "startup" && route.page === "studio" ? route : null;
      writingPlace.reset(lastStudio?.target ?? null);
      vaultReadOnly = opened.vault_status.read_only;
      folderAvailable =
        opened.vault_status.folder_exists &&
        opened.vault_status.folder_state !== "missing";
      // Phiên kho mới: bỏ lượt báo, dòng nhắc và tính năng đã nhớ của kho trước (kể cả cùng đường dẫn).
      backupReport += 1;
      scopeFeatures.invalidate();
      if (vaultFolder !== opened.vault_status.vault_folder) {
        reviewFilters.clear();
        resetWrites();
        unreportedLeave = null;
        movedDocs.clear();
        shelfFilter = NO_SHELF_FILTER;
        shelfPage = 1;
      }
      vaultFolder = opened.vault_status.vault_folder;
      vaultKey = vaultFolder;
      vaultId = opened.vault_id;
      sameDrive = null;
      // Dấu bản sao của kho trước không được sáng ở kho mới.
      vaultItems = [];
      askedBackup = null;
      void readVaultItems();
      openingReported = false;
      noDestination = false;
      backupNoticeHidden = false;
      backupFailure = null;
      if (!folderAvailable) {
        gateBackupPaused =
          (await readActiveBackup())?.unavailable === "missing";
        if (activeVaultAction !== action) return;
        await showVaultGate("missing", action);
        return;
      }
    } catch (received) {
      if (activeVaultAction !== action) return;
      if (
        attempted.create_new &&
        attempted.vault_folder != null &&
        folderInUse(received as AppError)
      ) {
        // Kho đang mở không bị đụng tới: ở lại màn cũ và cho chọn thư mục khác.
        vaultQuestion = {
          request: req,
          landing,
          purpose,
          folder: attempted.vault_folder,
          backup: { kind: "none" },
          refused: received as AppError,
        };
        lastOpen = before.lastOpen;
        if (before.phase === "opening") {
          await showVaultGate("closed", action);
        } else {
          startError = before.startError;
          phase = before.phase;
        }
        return;
      }
      vaultTargets = null;
      vaultLookupError = null;
      workspaceOpened = false;
      startError = received;
      const { code } = received as AppError;
      if (code === "vault.locked" || code === "vault.not_found") {
        await showVaultGate(
          code === "vault.locked" ? "locked" : "missing",
          action,
        );
      } else {
        await showVaultGate("failed", action);
        if (activeVaultAction === action && mayBeDamaged(received))
          await damage.inspect(retryFolder);
      }
      return;
    }
    if (landing === "library") {
      await incidentRead;
      show({ page: "library" });
      replaceRoute(route);
      phase = "ready";
    } else {
      await continueStartup();
    }
  }

  function start(
    req: VaultOpenReq = { op_id: newOpId(), vault_folder: null },
    landing: VaultLanding = "startup",
    purpose: VaultPurpose = "open",
  ) {
    return runVaultAction((action) => openVault(req, action, landing, purpose));
  }

  async function readVaultItems() {
    const read = ++vaultItemsRead;
    try {
      const { vaults } = await commands.vaultRegistryList({});
      if (read !== vaultItemsRead) return;
      vaultItems = vaults;
      vaultItemsError = null;
    } catch (received) {
      // Giữ danh sách cũ: dải và danh sách không nhấp nháy theo một lần đọc hỏng.
      if (read === vaultItemsRead) vaultItemsError = received as AppError;
    }
  }

  function openFolder(folder: string) {
    void start({ op_id: newOpId(), vault_folder: folder }, "library");
  }

  // Hai bản làm việc cùng trỏ một thư mục thì phải nói rõ bản nào (phiếu P-C47).
  function openListed({ vault_folder, workspace }: VaultRegistryItem) {
    return start(
      {
        op_id: newOpId(),
        vault_folder,
        ...(workspace === null ? {} : { workspace }),
      },
      "library",
    );
  }

  // Mở kho vừa phục hồi, rồi ghi nơi sao lưu tác giả vừa chọn cho nó.
  async function openRestored(folder: string, destination: string | null) {
    await start({ op_id: newOpId(), vault_folder: folder }, "library");
    if (destination === null || vaultFolder !== folder || phase !== "ready")
      return;
    try {
      await settingsBackup?.commands.cfgLocalSet({
        key: "backup.destination",
        target: null,
        value: destination,
        op_id: newOpId(),
      });
    } catch (received) {
      vaultItemsError = received as AppError;
    }
  }

  // Kho hỏng có thể không bao giờ ghi được nữa: lưu không xong thì hỏi tác giả bỏ phần đó hay ở lại.
  // Hộp chỉ dựng từ lần hỏi đầu, như hộp hỏi chung khi đóng cửa sổ.
  let lossDialogNeeded = $state(false);
  let askingToLose = $state(false);
  let answerLoss: ((lose: boolean) => void) | null = null;

  function askToLose(): Promise<boolean> {
    lossDialogNeeded = askingToLose = true;
    return new Promise((resolve) => (answerLoss = resolve));
  }

  function loseUnsaved(lose: boolean) {
    askingToLose = false;
    answerLoss?.(lose);
    answerLoss = null;
  }

  // Thay kho đang mở mà đọc lỗi: qua cổng kết phiên như mọi lối rời màn, rồi về màn «Chưa mở được kho» để lõi
  // đóng phiên; phục hồi lỗi thì ở đó còn «Thử lại» với kho cũ (phiếu P-G11, ca 6c).
  async function leaveDamagedVault(folder: string): Promise<boolean> {
    if (phase !== "ready") return true;
    const result = await leaveScreen();
    if (result === "stay") {
      leaveQuestion?.finish();
      return false;
    }
    if (result === "unsaved") {
      // Đã bỏ phần của màn khác mà bản văn cũng không lưu được: đóng hộp trước rồi mới hỏi về bản văn.
      leaveQuestion?.finish();
      if (!(await askToLose())) return false;
      // Phần không lưu được có thể của màn khác: bản văn còn ghi được thì vẫn ghi.
      if (!(await endActiveSession())) dropActiveSession();
    }
    lastOpen = {
      request: { op_id: newOpId(), vault_folder: folder },
      landing: "library",
      purpose: "open",
    };
    startError = {
      code: ERROR_CODE["io.unreadable"],
      retry: false,
      detail: null,
      fields: null,
    } satisfies AppError;
    workspaceOpened = false;
    // Màn cũ đã gỡ thì mới đóng hộp hỏi, như lúc đổi kho.
    await runVaultAction((action) => showVaultGate("failed", action));
    leaveQuestion?.finish();
    return true;
  }

  // Nơi sao lưu riêng của kho cũ, khi lõi hỏi trước lúc đổi kho chính.
  let askedBackup = $state<string | null>(null);
  let keeping = $state(false);
  // Gửi lại cùng `op_id` khi lượt trước chưa có kết quả (MHT-06).
  let keepAttempt: VaultRegistrySetPrimaryReq | null = null;

  async function keepCopy(take?: boolean) {
    const folder = vaultFolder;
    if (folder === null || keeping) return;
    if (
      keepAttempt?.vault_folder !== folder ||
      keepAttempt.take_backup_destination !== take
    )
      keepAttempt = {
        op_id: newOpId(),
        vault_folder: folder,
        ...(take === undefined ? {} : { take_backup_destination: take }),
      };
    keeping = true;
    try {
      const result = await commands.vaultRegistrySetPrimary(keepAttempt);
      keepAttempt = null;
      if (vaultFolder !== folder) return;
      askedBackup = result.status === "ask_backup" ? result.destination : null;
      if (result.status === "done") {
        await readVaultItems();
        // Dải mang nút vừa bấm đã mất.
        void focusBehindVaultDialog();
      }
    } catch (received) {
      vaultItemsError = received as AppError;
    } finally {
      keeping = false;
    }
  }

  // «Chọn nơi khác…»: kho cũ giữ nơi lưu của nó, kho này nhận nơi vừa chọn. Hủy hộp chọn thì vẫn đang hỏi.
  async function chooseKeptBackup() {
    const backup = settingsBackup;
    if (!backup || keeping) return;
    keeping = true;
    try {
      const path = await backup.chooseFolder("backup");
      if (path === null) return;
      await backup.commands.cfgLocalSet({
        key: "backup.destination",
        target: null,
        value: path,
        op_id: newOpId(),
      });
    } catch (received) {
      vaultItemsError = received as AppError;
      return;
    } finally {
      keeping = false;
    }
    await keepCopy(false);
  }

  function chooseVaultFolder(
    purpose: VaultPurpose,
    // Chọn lại từ hộp hỏi thì giữ nơi đến của lượt trước.
    target?: VaultLanding,
  ) {
    return runVaultAction(async (action) => {
      // P-B36: chọn kho khác từ 4c vào Thư viện của kho được chọn.
      const landing = target ?? (phase === "missing" ? "library" : "startup");
      const folder = await (backupSample
        ? backupSample.chooseFolder("vault")
        : pickVaultFolder());
      if (activeVaultAction !== action || folder === null) return;
      await openVault(
        { op_id: newOpId(), vault_folder: folder },
        action,
        landing,
        purpose,
      );
    });
  }

  // Hộp vừa đóng: focus về nút đã mở nó ở màn phía sau.
  async function focusBehindVaultDialog() {
    await tick();
    if (vaultQuestion !== null || restoreOpen) return;
    if (gateView) gateView.focusBack();
    else if (pane) focusPane(pane);
  }

  function closeVaultQuestion() {
    vaultQuestion = null;
    restorePlace = null;
    void focusBehindVaultDialog();
  }

  function createAsked() {
    const asked = vaultQuestion;
    if (asked === null) return;
    vaultQuestion = null;
    void start(
      { ...asked.request, vault_folder: asked.folder, create_new: true },
      asked.landing,
      asked.purpose,
    );
  }

  async function pickAgain() {
    const asked = vaultQuestion;
    if (asked === null) return;
    vaultQuestion = null;
    await chooseOtherFolder(asked.purpose, asked.landing);
    void focusBehindVaultDialog();
  }

  function restoreAsked() {
    if (vaultQuestion?.backup.kind !== "library") return;
    restoreGenerations = vaultQuestion.backup.generations;
    vaultQuestion = null;
    restoreOpen = true;
  }

  // Hộp chọn của hệ điều hành không mở được thì nói ra, thay vì bấm mà không có gì.
  async function chooseOtherFolder(
    purpose: VaultPurpose,
    target?: VaultLanding,
  ) {
    vaultPickError = null;
    try {
      await chooseVaultFolder(purpose, target);
    } catch (received) {
      vaultPickError = received;
    }
  }

  function reopen(folder: string) {
    void start({ op_id: newOpId(), vault_folder: folder });
  }

  // Thư mục của lượt mở vừa rồi. Lõi chưa ghi vào sổ khi thư mục lỗi ngay lúc xem, nên lấy từ yêu cầu trước.
  const retryFolder = $derived(
    lastOpen?.request.vault_folder ??
      vaultTargets?.last_attempt?.vault_folder ??
      null,
  );

  function retryOpening() {
    // Màn lỗi mở kho gửi lại đúng yêu cầu cũ, kể cả khi không đọc được đường dẫn.
    if (phase === "failed") {
      void start(lastOpen?.request, lastOpen?.landing, lastOpen?.purpose);
    } else if (lastOpen && retryFolder !== null) {
      void start(
        { ...lastOpen.request, vault_folder: retryFolder },
        lastOpen.landing,
        lastOpen.purpose,
      );
    }
  }

  // Vùng cuộn dưới dải khung (phiếu P-E18).
  let pane = $state<HTMLElement>();
  let pageScroll = $state.raw<PageScroll>();

  $effect(() => {
    if (!pane || !inShell) return;
    const memory = rememberPageScroll(pane);
    pageScroll = memory;
    return () => {
      pageScroll = undefined;
      memory.dispose();
    };
  });

  $effect(() => {
    void route;
    pageScroll?.follow();
  });

  // Đổi tab trong Thư viện không phải là sang trang khác.
  const pageKey = $derived(
    route.page === "feature"
      ? route.id
      : route.page === "library"
        ? libraryHref
        : routeHref(route),
  );

  $effect(() => {
    void [pageKey, phase, vaultGate];
    const target = pane;
    if (!target) return;
    // Soạn thảo cuộn trong từng khung và tự đặt focus vào vùng viết.
    if (inStudio && inShell) {
      if (target.ownerDocument.activeElement === target) target.blur();
      return;
    }
    void tick().then(() => focusPane(target));
  });

  onMount(() => {
    shownEntry = historyKey();
    // Tải lại trang giữ đường quay lại đã ghi; mở thẳng bằng địa chỉ thì không có, quay lại về Thư viện.
    if (route.page === "feature" || route.page === "studio") {
      trail = savedTrail() ?? [];
      replaceRoute(route, trail);
    } else if (arrival) replaceRoute(route, []);
    markReady(commands, "first_window");
    incidentRead = commands.cfgIncidentGet({}).then(
      (incident) => {
        reopening = incident.reloaded > 0;
        notice = incidentNotice(incident);
      },
      () => undefined,
    );
    void start();
    const stopAsking = onScreensAsked(() => leaveQuestion?.askToClose());
    const stopWriting = onWindowClosing(() => layoutKeeper.flush());
    return () => {
      stopAsking();
      stopWriting();
    };
  });
</script>

<svelte:window
  onkeydowncapture={blockFullScreen}
  onhashchange={followHash}
  onfocus={() => {
    if (dataActive) void checkFolder();
  }}
  onkeydown={windowKeys}
  onmousedowncapture={rememberPress}
/>
<IconTipLayer />

{#if !inShell}
  <div class="window">
    <TitleBar {frame} {place} railOnLeft={false} />
    {#if vaultClosed}
      <div class="vault-gate-layout">
        <div class="rail-slot">
          <Navbar
            {inLibrary}
            {libraryHref}
            vaultClosed
            inHelp={helpOpen}
            onhelp={() => (helpOpen = !helpOpen)}
          />
        </div>
        <div
          class="scroll-pane"
          data-scroll-pane
          onblur={releasePane}
          bind:this={pane}
        >
          {#if helpOpen}
            <VaultHelp
              {readVersion}
              {readFailures}
              onback={() => (helpOpen = false)}
            />
          {:else if vaultGate !== null}
            <VaultGate
              bind:this={gateView}
              bind:pressed={gatePressed}
              screen={vaultGate}
              folder={vaultGate === "closed"
                ? vaultTargets?.last_opened?.folder_exists
                  ? vaultTargets.last_opened.vault_folder
                  : null
                : vaultGate === "failed"
                  ? retryFolder
                  : (vaultTargets?.last_attempt?.vault_folder ?? null)}
              {workspaceOpened}
              backupPaused={gateBackupPaused}
              recovery={settingsBackup}
              onconnected={folderConnected}
              openingVault={activeVaultAction !== null || restoring}
              vaultLookupError={vaultGate === "failed"
                ? null
                : vaultLookupError}
              pickError={vaultPickError}
              canRetry={vaultGate === "failed" || retryFolder !== null}
              failure={startError}
              {damage}
              firstVaultError={vaultGate === "closed" ? startError : null}
              unfinishedFolder={vaultTargets?.last_attempt?.vault_folder ??
                null}
              neverOpened={vaultTargets !== null &&
                vaultTargets.last_opened === null &&
                rebuiltVaults === null}
              rebuilt={rebuiltVaults?.vaults ?? null}
              unreadable={rebuiltVaults?.unreadable_count ?? 0}
              openListed={(item: VaultRegistryItem) => void openListed(item)}
              open={() => chooseVaultFolder("open")}
              create={() => chooseVaultFolder("create")}
              restore={settingsBackup && (() => chooseVaultFolder("restore"))}
              {reopen}
              retry={retryOpening}
              continueWriting={() => void runVaultAction(continueStartup)}
            />
          {/if}
        </div>
      </div>
    {:else}
      <div
        class="scroll-pane"
        data-scroll-pane
        onblur={releasePane}
        bind:this={pane}
      >
        {@render gate()}
      </div>
    {/if}
  </div>
{:else}
  <div class="shell" class:focusing>
    <TitleBar {frame} {place} railOnLeft={!focusing} tucked={focusing} />
    <div class="rail-slot" inert={focusing}>
      <Navbar
        inLibrary={libraryCurrent}
        {libraryHref}
        {searchHref}
        {inSearch}
        {inStudio}
        {writeHref}
        {writeName}
        onwrite={inStudio && (!writingAway || writingBack?.inPlace)
          ? () => studioPage?.focusWriting()
          : undefined}
        {settingsHref}
        inSettings={settingsCurrent}
      />
    </div>
    <div
      class="scroll-pane"
      class:noticed={pageNotice !== null}
      data-scroll-pane
      onblur={releasePane}
      bind:this={pane}
    >
      {#if pageNotice}
        <div
          class="page-notice"
          class:wide={inSettings || inSearch || inFeature}
        >
          <IncidentBanner
            kind={pageNotice}
            unsavedMayBeLost
            onacknowledge={() => void acknowledgeNotice()}
          />
        </div>
      {/if}
      <main
        class="content"
        class:search-content={inSearch}
        class:settings={inSettings}
        class:feature={inFeature}
        class:studio={inStudio}
        class:shelf={route.page === "library"}
      >
        {#if draftError !== null}
          <div class="draft-error" bind:this={draftErrorSlot}>
            <ErrorState
              error={draftError}
              onretry={() => void newDraft(draftRequest?.home ?? null)}
            />
          </div>
        {/if}
        {#if currentVault && currentVault.primary_folder !== null && (inLibrary || inStudio)}
          {@const primary = currentVault.primary_folder}
          <VaultCopyStrip
            item={currentVault}
            {primary}
            asking={askedBackup}
            busy={activeVaultAction !== null || restoring || keeping}
            onreturn={() => openFolder(primary)}
            onkeep={() => void keepCopy()}
            ontake={() => void keepCopy(true)}
            onchoose={() => void chooseKeptBackup()}
          />
          {#if vaultItemsError !== null}
            <ErrorState error={vaultItemsError} />
          {/if}
        {/if}
        {#if !inSettings}{@render page()}{/if}
        {#if inSettings}
          <SettingsGeneral
            visibleRows={[
              "theme",
              "scrollbar",
              "page_size",
              "status_items",
              "frame_gap",
              "restore_tabs",
            ]}
            statusItems={LIVE_STATUS_ITEMS}
            bind:group
            bind:query={settingsQuery}
            backLabel={settingsReturnLabel}
            state={vaultReadOnly ? "read_only" : "normal"}
            initialQuery=""
            {appearance}
            bindings={DEFAULT_BINDINGS}
            licenses={[]}
            onappearance={preferences.change}
            onbindings={() => undefined}
            onback={() => navigate(settingsReturn)}
            {readVersion}
            {readFailures}
            onopen={(page: "archive" | "features") =>
              navigate({
                page: "feature",
                id: page === "features" ? "feature-library" : page,
                params: new URLSearchParams(),
              })}
          >
            {#snippet write(disabled: boolean)}
              <LiveWritingSettings
                values={appearance}
                {disabled}
                onchange={preferences.change}
              />
            {/snippet}
          </SettingsGeneral>
        {/if}
        <SettingsPage
          grouped
          active={dataActive}
          sample={settingsBackup}
          {vaultFolder}
          {folderAvailable}
          readOnly={vaultReadOnly}
          onconnected={folderConnected}
          recovery={recoveryRun}
          {awayWork}
          onleave={() => {
            if (inStudio) studioPage?.focusWriting();
            else if (pane) focusPane(pane);
          }}
          returnLabel={settingsReturnLabel}
          onreturn={() => navigate(settingsReturn)}
          onopen={openFolder}
          onopenlisted={openListed}
          onrescan={(place: string | null) => {
            restorePlace = place;
            void chooseOtherFolder("restore", "library");
          }}
          vaults={{
            items: vaultItems,
            error: vaultItemsError,
            busy: activeVaultAction !== null || restoring,
            reload: () => void readVaultItems(),
            pickError: vaultPickError,
            onother: () => void chooseOtherFolder("open", "library"),
          }}
          onhelp={() => navigate({ page: "settings", group: "help" })}
          onimport={() =>
            navigate({
              page: "feature",
              id: "import-package",
              params: new URLSearchParams(),
            })}
          onexport={() =>
            navigate({
              page: "feature",
              id: "export-markdown",
              params: new URLSearchParams(),
            })}
          onexportpackage={() =>
            navigate({
              page: "feature",
              id: "export-markdown",
              params: new URLSearchParams({ focus: "package" }),
            })}
        />
      </main>
    </div>
  </div>
{/if}

{#if draftMoves.dialog?.kind === "move"}
  {@const request = draftMoves.dialog}
  <DraftMoveDialog
    {library}
    draft={request.draft}
    gate={request.gate}
    onwritten={request.onwritten}
    onclosed={(
      moved: DraftMoved | null,
      storyCreated: boolean,
      uncertain: boolean,
    ) => draftMoves.moveClosed(request, moved, storyCreated, uncertain)}
  />
{:else if draftMoves.dialog?.kind === "chapter"}
  {@const request = draftMoves.dialog}
  <DraftChapterDialog
    {library}
    draft={request.draft}
    gate={draftMoves.chapterGate}
    onclosed={(promoted: DraftPromoted | null, uncertain: boolean) =>
      draftMoves.chapterClosed(request, promoted, uncertain)}
  />
{:else if draftMoves.dialog?.kind === "ask"}
  {@const request = draftMoves.dialog}
  <Dialog
    bind:open={draftMoves.asking}
    title={t("library.move.ask_title")}
    oncancel={() => draftMoves.askAnswered(false)}
  >
    <p>
      {t("library.move.done", {
        draft: draftName(request.draft.title),
        where: request.where,
      })}
    </p>
    {#snippet footer()}
      <Button
        label={t("library.move.ask_later")}
        onclick={() => draftMoves.askAnswered(false)}
      />
      <Button
        variant="primary"
        label={t("library.move.ask_now")}
        onclick={() => draftMoves.askAnswered(true)}
      />
    {/snippet}
  </Dialog>
{/if}

{#if inShell}
  <CaptureDialog bind:this={captureDialog} />
{/if}

<LeaveQuestion
  bind:this={leaveQuestion}
  onstay={cancelWindowClose}
  onclose={() => void dropAndClose()}
/>

{#if lossDialogNeeded}
  <Dialog
    bind:open={askingToLose}
    title={t("studio.close.title_failed")}
    oncancel={() => loseUnsaved(false)}
  >
    <p>{t("shell.vault.damaged.unsaved")}</p>
    {#snippet footer()}
      <span class="danger">
        <Button
          label={t("shell.vault.damaged.discard")}
          onclick={() => loseUnsaved(true)}
        />
      </span>
      <Button
        variant="primary"
        label={t("studio.close.stay")}
        onclick={() => loseUnsaved(false)}
      />
    {/snippet}
  </Dialog>
{/if}

{#if toast}
  {#key toast}
    <Toast {...toast} ondismiss={() => dismissToast(toast)} />
  {/key}
{/if}

{#if vaultQuestion !== null}
  <VaultQuestion
    folder={vaultQuestion.folder}
    purpose={vaultQuestion.purpose}
    backup={vaultQuestion.backup}
    refused={vaultQuestion.refused}
    oncancel={closeVaultQuestion}
    oncreate={createAsked}
    onpick={() => void pickAgain()}
    onrestore={restoreAsked}
    onopen={(folder: string) => {
      vaultQuestion = null;
      void start({ op_id: newOpId(), vault_folder: folder }, "library");
    }}
    onimport={phase === "ready" && openImport
      ? () => {
          vaultQuestion = null;
          restorePlace = null;
          openImport();
        }
      : undefined}
  />
{/if}

{#if settingsBackup}
  <VaultRestore
    source={settingsBackup}
    generations={restoreGenerations}
    {damage}
    ready={phase === "ready"}
    onleave={leaveDamagedVault}
    onshowreplaced={() => commands.vaultReplacedFolderShow({})}
    bind:open={restoreOpen}
    bind:pending={restoring}
    noVault={!inShell}
    taken={vaultItems.map((item) => item.vault_folder)}
    bind:place={restorePlace}
    onrescan={() => void chooseOtherFolder("restore")}
    onopen={(folder: string, destination: string | null) =>
      void openRestored(folder, destination)}
    onclose={() => {
      restorePlace = null;
      void readVaultItems();
      void focusBehindVaultDialog();
    }}
  />
{/if}

{#snippet gate()}
  {#if route.page === "vault_status"}
    <VaultStatusPage />
  {:else if phase === "opening"}
    {#if reopening}
      <main class="recovery-gate"><IncidentOpening /></main>
    {:else}
      <main class="gate"><LoadingState /></main>
    {/if}
  {:else if phase === "resume_failed"}
    <!-- Đọc lại không phụ thuộc cờ `retry` (cờ đó dành cho gửi lại mutation): đọc điểm không phải mutation. -->
    <main class="gate">
      <ErrorState error={startError} />
      <div class="gate-actions">
        <Button
          label={t("shell.startup.open_library")}
          onclick={openLibraryWithoutPoint}
        />
        <Button
          variant="primary"
          label={t("shell.startup.read_again")}
          onclick={() => void resumeAtStartup()}
        />
      </div>
    </main>
  {/if}
{/snippet}

<!-- Trang Truyện và trang Quyển thuộc Thư viện, danh sách dời được thuộc cấu trúc: hai thư mục chỉ gặp nhau ở đây. -->
{#snippet chapterList(block: ChapterBlock)}
  <LiveChapters
    {library}
    features={scopeFeatures}
    onarchive={archiveItem}
    readpublished={(contextId: ContextId) => readPublished(commands, contextId)}
    {...block}
  />
{/snippet}

{#snippet page()}
  {#if route.page === "library"}
    <LibraryPage
      {library}
      bind:page={shelfPage}
      bind:filter={shelfFilter}
      pageSize={Number(appearance.pageSize)}
      onpagesize={(n) =>
        preferences.change({
          ...appearance,
          pageSize:
            PAGE_SIZES.find((v) => Number(v) === n) ?? appearance.pageSize,
        })}
      bind:returnTo={shelfReturn}
      {storyHref}
      {openStory}
      {docHref}
      newDraft={() => void newDraft(null)}
      moveDraft={(draft: DraftRef, onchanged: (moved: boolean) => void) =>
        draftMoves.askMove(draft, false, onchanged)}
      {creatingDraft}
      newStoryTools={() =>
        navigate({
          page: "feature",
          id: "toolset",
          params: new URLSearchParams({ scope: "new-story" }),
        })}
      readOnly={vaultReadOnly}
      groups={libraryGroups}
      onready={libraryReady}
      writes={viewWrites}
      {arrival}
      ontab={keepLibraryTab}
      importPackage={openImport}
      onreopen={() =>
        void start({ op_id: newOpId(), vault_folder: vaultFolder }, "library")}
      needsBackup={noDestination && !backupNoticeHidden}
      {vaultSynced}
      failedBackup={backupFailure && failedName(backupFailure)}
      onchoosebackup={() => navigate({ page: "settings", group: "data" })}
      onhidebackup={() => (backupNoticeHidden = true)}
      sameDrive={shownSameDrive}
      onhidesamedrive={hideSameDrive}
      vaultFolder={placeHidden || !folderAvailable ? null : vaultFolder}
      onhideplace={hidePlace}
      openVault={() => chooseVaultFolder("open", "library")}
      restoreVault={settingsBackup &&
        (() => chooseVaultFolder("restore", "library"))}
      writtenCopy={writtenCopy && {
        name: folderName(writtenCopy.vault_folder),
        writtenMs: writtenCopy.last_written_utc_ms,
      }}
      onopencopy={() => writtenCopy && openFolder(writtenCopy.vault_folder)}
      onhidecopy={hideCopyNotice}
    >
      {#snippet resume(head: Snippet<[ResumeHead]>)}
        <LiveResumeCard
          {commands}
          onresume={resumeFromCard}
          onarchive={(focus: string) =>
            navigate({
              page: "feature",
              id: "archive",
              params: new URLSearchParams({ focus }),
            })}
          children={head}
        />
      {/snippet}
    </LibraryPage>
  {:else if route.page === "story"}
    {@const storyId = route.storyId}
    <StoryPage
      links={storyLinks.map(({ id, titleKey }) => ({
        titleKey,
        href: routeHref({
          page: "feature",
          id,
          params: new URLSearchParams({ story: storyId }),
        }),
      }))}
      tabs={storyTabs}
      tab={route.tab}
      ontab={(tab: string | undefined) =>
        navigate({ page: "story", storyId, ...(tab ? { tab } : {}) })}
      onmissing={route.lenient ? leaveMissingStory : undefined}
      journeyHref={routeHref({
        page: "feature",
        id: "journey",
        params: new URLSearchParams({ story: storyId }),
      })}
      timelineHref={routeHref({
        page: "feature",
        id: "timeline",
        params: new URLSearchParams({ story: storyId }),
      })}
      timelineEnabled={(volumes: readonly VolumeId[]) =>
        timelineReachable(storyId, volumes)}
      termsHref={routeHref({
        page: "feature",
        id: "translation-terms",
        params: new URLSearchParams({ story: storyId }),
      })}
      termsEnabled={() =>
        scopeFeatures.isEnabled({ kind: "story", id: storyId }, "lang.term")}
      {library}
      {storyId}
      {libraryHref}
      volumeHref={volumeHrefIn(storyId)}
      {docHref}
      {openDoc}
      newDraft={(home: DraftHome) => void newDraft(home)}
      draftToChapter={(draft: DraftRef, oncreated: () => void) =>
        draftMoves.askChapter(draft, oncreated)}
      {creatingDraft}
      readOnly={vaultReadOnly}
      {chapterList}
      version={storyVersion}
      onchanged={() => (storyVersion += 1)}
      onplace={reportPlace}
      onarchive={archiveItem}
    />
    {#key storyId}
      <LiveArchive bind:this={archiver} />
    {/key}
  {:else if route.page === "volume"}
    <VolumePage
      {library}
      storyId={route.storyId}
      volumeId={route.volumeId}
      storyHref={storyHref(route.storyId)}
      {docHref}
      {openDoc}
      newDraft={(home: DraftHome) => void newDraft(home)}
      draftToChapter={(draft: DraftRef, oncreated: () => void) =>
        draftMoves.askChapter(draft, oncreated)}
      {creatingDraft}
      readOnly={vaultReadOnly}
      {chapterList}
      version={storyVersion}
      onchanged={() => (storyVersion += 1)}
      onplace={reportPlace}
      onarchive={archiveItem}
    />
    {#key route.volumeId}
      <LiveArchive bind:this={archiver} />
    {/key}
  {:else if route.page === "search"}
    <SearchPage
      bind:this={searchPage}
      commands={searchCommands}
      bind:preferences={searchPreferences}
      hint={searchHint}
      backLabel={searchBackLabel}
      vault={vaultKey}
      focusRow={searchFocusRow}
      onback={() => {
        const target = writingPlace.address;
        navigate(target ? { page: "studio", target } : searchReturn);
      }}
      onopen={openSearchResult}
    />
  {:else if route.page === "studio"}
    <StudioPage
      {focusing}
      onfocusing={(on: boolean) => (focusing = on)}
      bind:this={studioPage}
      version={routeVersion}
      space={studioSpace}
      onspace={keepSpace}
      onwrite={docWritten}
      restored={restoredPlaces}
      readingOf={(frameId: string) => readingPlaces.get(frameId) ?? null}
      onreading={keepReading}
      frameGap={appearance.frameGap}
      onframegap={(frameGap: FrameGap) =>
        preferences.change({ ...appearance, frameGap })}
      onmain={followMain}
      onplace={reportPlace}
      onstory={studioStoryKnown}
      onopenview={(id: string, params = new URLSearchParams()) =>
        navigate({ page: "feature", id, params })}
      {commands}
      pickExportFolder={pickExportFolder ?? pickVaultFolder}
      target={route.target}
      resume={startupResume}
      {searchArrival}
      {searchOpenings}
      onsearchplaced={searchPlaced}
      onsearchleft={searchLeft}
      {staying}
      {sceneOpening}
      {savedOpening}
      {aidOpening}
      status={studioStatus}
      features={scopeFeatures}
      oneditable={() => {
        // Mở lại bố cục mà khung đang sửa không phải Doc của điểm Viết tiếp: vẫn là lúc viết được.
        if (restoredPlaces !== null) markReady(commands, "resume_editable");
        vaultUsable();
      }}
      onopenmain={openMainFromSnapshot}
      onsearchstory={searchStory}
      readOnly={vaultReadOnly}
      {libraryHref}
      {docOpener}
      {storyHref}
      {writingBack}
      moveDraft={(draft: DraftRef) => draftMoves.askMove(draft)}
      draftToChapter={(draft: DraftRef, independent: boolean) =>
        independent
          ? draftMoves.askMove(draft, true)
          : draftMoves.askChapter(draft)}
      {notice}
      onacknowledge={dismissNotice}
    />
  {:else if route.page === "feature"}
    {@const { id, params } = route}
    {@const view = findFeatureView(id)}
    {#if view}
      {#key id}
        <FeatureFrame
          {view}
          {params}
          listHref={routeHref({ page: "feature_list" })}
          onback={() => navigate(trail[0] ?? { page: "library" })}
          onopendoc={(
            target: DocTarget,
            scene: OpenedScene | null,
            returnTo: URLSearchParams,
            aid?: WritingAid,
          ) => openFromFeature(id, target, scene, returnTo, aid)}
          onparams={(next: URLSearchParams) => setFeatureParams(id, next)}
        />
      {/key}
    {/if}
  {:else if import.meta.env.DEV && route.page === "feature_list"}
    <FeatureList
      viewHref={(id: string) =>
        routeHref({ page: "feature", id, params: new URLSearchParams() })}
    />
  {:else}
    <h1>{t("shell.not_found.title")}</h1>
    <p>{t("shell.not_found.description")}</p>
    <a href={libraryHref}>{t("shell.not_found.back")}</a>
  {/if}
{/snippet}

<style>
  /* Cửa sổ không khung: dải và thanh điều hướng chạm mép cửa sổ, nút Đóng chạm góc trên phải (A19 mục 1,
     Quy tắc · Mép màn hình). */
  :global(body) {
    margin: 0;
    /* Phông, màu chữ mặc định của cả app: màn nào không tự khai cũng theo chủ đề, không rơi về phông có chân và
       chữ đen, trắng tuyền của trình duyệt. */
    background: var(--color-bg);
    color: var(--color-text);
    font-family: var(--font-ui);
  }

  /* Dải khung 36 px (A19 mục 1) ở hàng trên, phần dưới đúng bằng chỗ còn lại: chỉ vùng trang cuộn nên thanh cuộn
     bắt đầu dưới dải và ba nút khung không xê dịch (phiếu P-E18). 36 = 32 + 4. */
  .window,
  .shell {
    --frame-height: calc(var(--space-6) + var(--space-1));

    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: auto minmax(0, 1fr);
    block-size: 100dvh;
  }

  .shell {
    grid-template-columns: auto minmax(0, 1fr);
    background: var(--color-bg);
  }

  /* Tập trung: bỏ hẳn cột của thanh điều hướng và hàng của dải khung. Thanh vẫn ở trong trang, chỉ ẩn. */
  .shell.focusing {
    position: relative;
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
  }

  .shell.focusing .rail-slot {
    position: absolute;
    inset-block: 0;
    visibility: hidden;
  }

  /* Rộng hết cột để thanh cuộn sát mép phải cửa sổ dù trang hẹp hơn. `relative`: phần tử `absolute` trong trang
     thuộc vùng cuộn, không kéo dài `body`. */
  .scroll-pane {
    position: relative;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    overflow: auto;
  }

  /* Focus ở đây chỉ để nhận phím cuộn, không phải một điều khiển. */
  .scroll-pane:focus {
    outline: none;
  }

  /* Thanh điều hướng đứng yên khi cuộn trang, Cài đặt luôn ở đáy cửa sổ (A1.1 §2); nằm ngay dưới dải khung. */
  .rail-slot {
    min-block-size: 0;
  }

  .recovery-gate {
    display: grid;
    background: var(--color-bg);
  }

  .vault-gate-layout {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    background: var(--color-bg);
  }

  .gate {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    box-sizing: border-box;
    padding: var(--space-6);
    font-family: var(--font-ui);
    color: var(--color-text);
    background: var(--color-bg);
  }

  .gate p {
    margin: 0;
  }

  .gate-actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .scroll-pane.noticed {
    grid-template-rows: auto 1fr;
  }

  /* Dải sự cố thẳng mép với chữ của trang. */
  .page-notice {
    box-sizing: border-box;
    min-inline-size: 0;
    max-inline-size: var(--content-max-width);
    padding: var(--space-4) var(--space-6) 0;
  }

  /* Trang rộng hết cửa sổ thì dải cũng vậy. */
  .page-notice.wide {
    max-inline-size: none;
  }

  .draft-error {
    margin-block-end: var(--space-4);
  }

  .content.settings {
    /* B4 đo cả cột nhóm dù cột này đã chuyển ra khung chung. */
    container-type: inline-size;
    display: flex;
    align-items: stretch;
    max-inline-size: none;
    padding: 0;
  }

  .content {
    /* Vùng trang mà thẻ việc nền neo vào (`--job-inset-end` ở tokens.css). */
    anchor-name: --page-area;
    box-sizing: border-box;
    inline-size: 100%;
    max-inline-size: var(--content-max-width);
    padding: var(--space-6);
  }

  @media (width < 840px) {
    .gate {
      display: flex;
      flex-direction: column;
      gap: var(--space-4);
      box-sizing: border-box;
      padding: var(--space-6);
      font-family: var(--font-ui);
      color: var(--color-text);
      background: var(--color-bg);
    }

    .gate p {
      margin: 0;
    }

    .content {
      padding: var(--space-4);
    }
  }

  /* Soạn thảo cao đúng cửa sổ: từng khung tự cuộn (P-B95). */
  .content.studio {
    display: flex;
    flex-direction: column;
    max-inline-size: none;
    block-size: calc(100dvh - var(--frame-height));
    padding: 0;
  }

  .content.studio > .draft-error {
    margin: var(--space-4);
  }

  .shell.focusing .content.studio {
    block-size: 100dvh;
    padding: 0;
  }

  /* Dải «Đây là bản sao» (phiếu P-G43) cất như mọi dải báo. */
  .shell.focusing .content > :global([data-vault-copy]) {
    display: none;
  }

  /* Kệ dùng hết bề ngang vùng giữa (phiếu P-E73). */
  .content.shelf {
    max-inline-size: none;
  }

  .content.feature,
  .content.search-content {
    max-inline-size: none;
    padding: 0;
  }
  @media (width < 840px) {
    .content.settings {
      flex-direction: column;
    }
  }
</style>
