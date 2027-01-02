<!-- P01 · Thư viện, bố cục Kệ (phiếu P-B03, 16 §3): Truyện phân trang theo cỡ chọn. Đọc qua giao diện hẹp
     `LibraryAdapter` (P-B10, B05-Q6): chỉ trường lõi trả, nên chưa có bìa và số chữ trên Kệ. Bản thảo độc lập ở
     tab đầu của dải dưới Kệ (P-B59); chưa có Truyện lẫn bản thảo thì hiện màn kho trống.
     Nút «+ Tạo Truyện» tạo Truyện trống rồi mở trang Truyện; mở Truyện bằng liên kết tuyến. Đầu trang theo B1:
     «Viết tiếp», «Tạo nháp», ⋯; tìm và sắp xếp ở đầu khu Truyện (phiếu P-E73). -->
<script lang="ts">
  import { tick, untrack, type Snippet } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import type { Draft } from "../../types/gen/Draft";
  import type { LibDraftListRes } from "../../types/gen/LibDraftListRes";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import { t } from "../../i18n/translate";
  import { firstPaint } from "../../shell/first-paint.svelte";
  import { remembered } from "../../shell/session-memory";
  import type { LibraryAdapter, ShelfPage } from "./library-adapter";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import JourneyLines from "./JourneyLines.svelte";
  import LoadError from "./LoadError.svelte";
  import type { DraftRef } from "./draft-moves";
  import DraftList from "./DraftList.svelte";
  import NewDraftButton from "./NewDraftButton.svelte";
  import { serialReader } from "./serial-reader";
  import { coverMemory } from "./cover-memory";
  import StoredImage from "./StoredImage.svelte";
  import LibraryGroups from "../../shell/LibraryGroups.svelte";
  import type { LibraryArrival } from "../../shell/library-arrival";
  import type { FeatureView } from "../../shell/registry";
  import { pageScroller } from "../../shell/scroll-pane";
  import Button from "../../ui/basic/Button.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { ShelfSort } from "../../types/gen/ShelfSort";
  import type { ShelfStory } from "../../types/gen/ShelfStory";
  import { editedText, writtenText } from "./draft-text";
  import type { ResumeFailure, ResumeHead } from "./resume-head";
  import {
    PAGE_SIZE_CHOICES,
    type ShelfFilter,
    type ShelfReturn,
  } from "./page-size";

  interface Props {
    library: LibraryAdapter;
    // Trang và cỡ trang giữ ở vỏ, để quay lại từ Truyện khôi phục đúng chỗ (16 §2 Quay lại cấp trang).
    page: number;
    // Chữ tìm và cách sắp, giữ ở vỏ cùng trang (phiếu P-E73).
    filter: ShelfFilter;
    // `null` dùng cỡ mặc định của adapter (`lib.page_size`).
    onpagesize?: (size: number) => void;
    pageSize: number | null;
    // Giữ ở vỏ cùng trang và cỡ trang; Kệ khôi phục rồi xóa sau khi dựng xong.
    returnTo: ShelfReturn | null;
    storyHref: (storyId: StoryId) => string;
    openStory: (storyId: StoryId) => void;
    docHref: (target: DocTarget) => string;
    // Tạo bản thảo độc lập rồi mở Studio; lỗi do vỏ hiện (phiếu P-B59).
    newDraft: () => void;
    // Mở hộp «Đưa vào Truyện»; `onchanged` chạy sau khi hộp đóng mà có thay đổi (phiếu P-B60).
    moveDraft: (draft: DraftRef, onchanged: (moved: boolean) => void) => void;
    creatingDraft: boolean;
    // Mở «Mặc định cho Truyện mới» của Bộ công cụ (phiếu P-E04).
    newStoryTools: () => void;
    readOnly: boolean;
    // Màn nhập gói; vắng khi chưa có màn đó (phiếu P-E28).
    importPackage?: () => void;
    // Mở lại chính kho đang mở khi nó bị chương trình khác giữ.
    onreopen?: () => void;
    // Bọc đầu trang và đưa điểm Viết tiếp vào (phiếu P-E26).
    resume?: Snippet<[Snippet<[ResumeHead]>]>;
    // Số lượt ghi đã xong, để đếm lại số trên các tab.
    writes?: number;
    // Tab mà địa chỉ vừa mở, và lượt tác giả đổi tab (phiếu P-F97).
    arrival?: LibraryArrival | undefined;
    ontab?: (id: string | null) => void;
    // Các nhóm khác của Thư viện, hiện thành dải tab dưới Kệ (phiếu P-B62); rỗng thì không có dải.
    groups: readonly FeatureView[];
    // Kệ đã dựng xong lần đầu và thao tác được (mốc `library_ready` của HP-01).
    onready?: () => void;
    // Có nội dung mà chưa chọn nơi lưu: hiện dòng nhắc (phiếu P-B61).
    needsBackup?: boolean;
    // Chưa có nơi lưu vì thư mục kho ở nơi đồng bộ (phiếu P-E75).
    vaultSynced?: boolean;
    // Tên của phạm vi sao lưu lỗi. Câu này không ẩn được (phiếu P-E94).
    failedBackup?: string | null;
    onchoosebackup?: () => void;
    onhidebackup?: () => void;
    // Bản sao lưu cùng ổ với bản đang viết, đã tới ngày nhắc; `null` khi chưa đọc xong (phiếu P-E78).
    sameDrive?: boolean | null;
    onhidesamedrive?: () => void;
    // Chỗ đặt kho; rỗng khi tác giả đã ẩn dòng này hoặc thư mục đang vắng (phiếu P-E78).
    vaultFolder?: string | null;
    onhideplace?: () => void;
    // Hai lối vào cho người có truyện ở máy khác, hiện ở màn kho trống (phiếu P-E78, ca 8).
    openVault?: () => Promise<void>;
    restoreVault?: () => Promise<void>;
    // Kho bản sao có chữ mới mà lần mở app này không vào (phiếu P-F88, ca 24b).
    writtenCopy?: { name: string; writtenMs: number } | null;
    onopencopy?: () => void;
    onhidecopy?: () => void;
  }

  let {
    library,
    page = $bindable(),
    filter = $bindable(),
    onpagesize,
    pageSize = $bindable(),
    returnTo = $bindable(),
    storyHref,
    openStory,
    docHref,
    newDraft,
    moveDraft,
    creatingDraft,
    newStoryTools,
    readOnly,
    importPackage,
    onreopen,
    resume,
    writes = 0,
    arrival,
    ontab,
    groups,
    onready,
    needsBackup = false,
    vaultSynced = false,
    failedBackup = null,
    onchoosebackup,
    onhidebackup,
    sameDrive = false,
    onhidesamedrive,
    vaultFolder = null,
    onhideplace,
    openVault,
    restoreVault,
    writtenCopy = null,
    onopencopy,
    onhidecopy,
  }: Props = $props();

  const SORTS = {
    shelf: null,
    edited: "edited_utc_ms",
    title: "title_asc",
    created: "created_utc_ms",
  } as const satisfies Record<string, ShelfSort | null>;
  type SortId = keyof typeof SORTS;
  const sortOptions = (Object.keys(SORTS) as SortId[]).map((value) => ({
    value,
    label: t(`library.shelf.sort_${value}`),
  }));
  // Kệ vừa một trang nhỏ nhất thì nhìn là thấy, chưa cần ô tìm.
  const SEARCH_OVER = PAGE_SIZE_CHOICES[0];
  // Như ô tìm của Ý tưởng.
  const SEARCH_DELAY_MS = 200;
  const SKELETON_CARDS = [1, 2, 3, 4, 5];
  const NO_RESUME: ResumeHead = {
    state: { kind: "none" },
    busy: false,
    open: () => {},
  };
  const ARCHIVE = "archive";

  const app = appCommands();
  const covers = coverMemory(app);
  const uid = $props.id();
  const readOnlyId = `${uid}-read-only`;
  const readCover = serialReader((assetId) => library.readImage(assetId));

  let cards = $state<HTMLElement>();

  // Kệ, bản thảo, điểm Viết tiếp, số trên các tab và tab đang chọn hiện cùng một nhịp; đã xem trong phiên thì hiện
  // ngay bản lần trước rồi đọc lại ngầm (phiếu P-E79).
  type Counts = Readonly<Record<string, number | null>>;
  interface Seen {
    readonly shelf: ShelfPage;
    // Chữ tìm và cách sắp của lượt đọc ra `shelf`.
    readonly filter: ShelfFilter;
    readonly drafts: LibDraftListRes | null;
    readonly counts: Counts | null;
  }
  const memory = remembered<Seen>(app, "library.shelf");
  const showsQuery = (seen: ShelfPage | null, by: ShelfFilter): boolean =>
    seen !== null &&
    seen.page === page &&
    (pageSize === null || seen.page_size === pageSize) &&
    by.text === filter.text &&
    by.sort === filter.sort;
  const seen = untrack(() =>
    memory.data && showsQuery(memory.data.shelf, memory.data.filter)
      ? memory.data
      : null,
  );
  const paint = firstPaint();
  const settleShelf = paint.part(seen !== null);
  const settleDrafts = paint.part();
  const settleCounts = paint.part();

  let shelf = $state<ShelfPage | null>(seen?.shelf ?? null);
  let shownFilter = $state.raw(untrack(() => seen?.filter ?? filter));
  // Lượt đầu của danh sách bản thảo; mỗi lần vào trang đọc một lần, sang trang của Kệ không đọc lại. Lỗi đọc bản
  // thảo không che Kệ.
  let drafts = $state.raw<LibDraftListRes | null>(seen?.drafts ?? null);
  let draftsError = $state.raw<unknown>(null);
  let draftsCurrent = false;
  // Lần vào trang này đã đọc xong bản thảo và số trên các tab, dù lỗi.
  let restKnown = $state(false);
  // Bản thảo vừa dời đi: đọc lại từ lượt đầu, dựng lại danh sách để bỏ các dòng «Hiện thêm», rồi focus về chỗ đó.
  let draftsStale = false;
  let draftsRead = $state(0);
  let draftFocus: number | null = null;
  let draftList = $state<{ focusRow(index: number): boolean }>();
  // `op_id` của lượt tạo Truyện chưa có kết quả, gửi lại khi bấm lại (MHT-06); xong thì bỏ.
  let storyOp: OpId | null = null;
  let creating = $state(false);
  let createError = $state<unknown>(null);
  let error = $state<unknown>(null);
  // Đọc lại ngầm lỗi trong khi Kệ của lần trước vẫn đang hiện.
  let staleError = $state.raw<unknown>(null);
  let attempt = $state(0);
  let loading = $state(false);
  // Nút vừa bấm có thể bị khóa hay biến mất khi trang mới hiện; nhớ lại để đưa focus tới chỗ còn dùng được.
  let pressed: "previous" | "next" | "retry" | null = null;
  // Vừa bấm Trang trước, Trang sau: trang mới hiện thì đưa đầu khu Truyện lên đỉnh khung nhìn (phiếu P-F97).
  let turned = false;
  let shelfArea = $state<HTMLElement>();
  let pager = $state<HTMLElement>();
  let failure = $state<HTMLElement>();
  let searchBox = $state<HTMLElement>();
  let searchFocused = $state(false);
  let typed = $derived(filter.text);
  let composing = false;
  let searchTimer: ReturnType<typeof globalThis.setTimeout> | undefined;
  // Số hàng của từng tab theo `id` màn; số `null` là đọc lỗi, cả bảng `null` là chưa đếm xong lần nào.
  let counts = $state.raw<Counts | null>(seen?.counts ?? null);
  let lastCounted: Counts = {};
  // Lượt đếm đầu của lần vào trang này.
  let counted: Promise<void> | null = null;
  let counting: Promise<void> | null = null;
  let countAgain = false;
  let groupTabs = $state<{ open(id: string): Promise<void> }>();
  // Đích focus dự phòng khi đóng hộp thoại lỗi: Kệ không có liên kết quay lại.
  let title = $state<HTMLHeadingElement>();

  const pageCount = $derived(
    shelf ? Math.max(1, Math.ceil(shelf.total_stories / shelf.page_size)) : 1,
  );
  const draftLocked = $derived(readOnly || shelf?.library_context_id === null);
  const draftsPending = $derived(
    drafts === null &&
      draftsError === null &&
      shelf !== null &&
      shelf.library_context_id !== null,
  );
  const searching = $derived(filter.text.trim() !== "");
  const searchable = $derived(
    searching || searchFocused || (shelf?.total_stories ?? 0) > SEARCH_OVER,
  );
  // Theo lượt đọc ra các thẻ đang hiện, không theo chữ vừa gõ.
  const shownSearch = $derived(shownFilter.text.trim() !== "");
  const sortId = $derived(
    (Object.keys(SORTS) as SortId[]).find((id) => SORTS[id] === filter.sort) ??
      "shelf",
  );
  const countedViews = $derived(groups.filter(({ count }) => count));
  // Đọc bản thảo hay một tab lỗi thì chưa biết kho có trống không, nên không nói là trống.
  const nothingWritten = $derived(
    shelf?.total_stories === 0 &&
      !searching &&
      draftsError === null &&
      (drafts?.total ?? 0) === 0 &&
      countedViews.every(({ id }) => id === ARCHIVE || counts?.[id] === 0),
  );
  const archiveOnly = $derived(nothingWritten && (counts?.[ARCHIVE] ?? 0) > 0);
  const empty = $derived(
    nothingWritten &&
      countedViews.every(({ id }) => id !== ARCHIVE || counts?.[id] === 0),
  );
  const menuItems = $derived([
    { id: "backup", label: t("library.page.backup") },
    ...(importPackage
      ? [{ id: "import", label: t("library.page.import") }]
      : []),
    { id: "tools", label: t("library.shelf.new_story_tools") },
  ]);
  // Mỗi lúc một dòng: lỗi sao lưu, chưa có bản sao lưu, cùng ổ, rồi mới tới chỗ đặt kho (P-E78, ca 11).
  const showsPlace = $derived(
    vaultFolder !== null &&
      sameDrive === false &&
      failedBackup === null &&
      !needsBackup &&
      shelf !== null,
  );
  const elsewhere = $derived([
    ...(openVault ? [{ id: "open", label: t("shell.vault.open") }] : []),
    ...(restoreVault
      ? [{ id: "restore", label: t("shell.vault.restore") }]
      : []),
    ...(importPackage
      ? [{ id: "import", label: t("library.empty.import") }]
      : []),
  ]);
  let elsewhereError = $state<unknown>(null);

  // Hủy hộp chọn thì vẫn ở màn này; chỉ lỗi của hộp chọn mới cần báo.
  async function lookElsewhere(id: string) {
    elsewhereError = null;
    if (id === "import") {
      importPackage?.();
      return;
    }
    try {
      await (id === "restore" ? restoreVault : openVault)?.();
    } catch (received) {
      elsewhereError = received;
    }
  }

  function hide(remember: (() => void) | undefined) {
    remember?.();
    title?.focus();
  }

  const sizeOptions = PAGE_SIZE_CHOICES.map((size) => ({
    value: String(size),
    label: t("library.shelf.page_size_option", { count: size }),
  }));

  $effect(() => {
    const query = {
      page,
      page_size: pageSize,
      title_filter: filter.text,
      sort: filter.sort,
    };
    void attempt;
    let current = true;
    const isCurrent = () => current;
    error = null;
    staleError = null;
    loading = untrack(() => !showsQuery(shelf, shownFilter));
    library.listShelf(query).then(
      async (result) => {
        const rest = readRest(result, isCurrent);
        // Không có Truyện nào thì phải biết cả bản thảo lẫn số trên các tab mới nói được kho trống hay không.
        if (result.total_stories === 0 && query.title_filter.trim() === "")
          await rest;
        settleShelf(() => {
          if (!current) return;
          shelf = result;
          shownFilter = { text: query.title_filter, sort: query.sort };
          loading = false;
          void keepFocus();
        });
      },
      (received: unknown) => {
        settleShelf(() => {
          if (!current) return;
          loading = false;
          if (showsQuery(shelf, shownFilter)) staleError = received;
          else error = received;
          void keepFocus();
        });
        settleDrafts();
        settleCounts();
      },
    );
    return () => {
      current = false;
    };
  });

  // Lượt đếm đầu đã tính mọi lượt ghi xong trước khi vào trang.
  let countedWrites = untrack(() => writes);
  $effect(() => {
    if (writes === countedWrites) return;
    countedWrites = writes;
    untrack(() => {
      if (shelf !== null) void recount(shelf.library_id);
    });
  });

  $effect(() => () => globalThis.clearTimeout(searchTimer));

  // Mỗi lúc một lượt đếm; có lượt ghi xen vào thì đếm thêm một lượt cuối.
  function recount(libraryId: ShelfPage["library_id"]): Promise<void> {
    countAgain = true;
    counting ??= (async () => {
      while (countAgain) {
        countAgain = false;
        lastCounted = Object.fromEntries(
          await Promise.all(
            countedViews.map(async ({ id, count }) => {
              try {
                return [id, (await count?.(app, libraryId)) ?? null] as const;
              } catch {
                return [id, null] as const;
              }
            }),
          ),
        );
      }
      counting = null;
      settleCounts(() => (counts = lastCounted));
    })();
    return counting;
  }

  async function keepFocus() {
    const from = pressed;
    pressed = null;
    if (from === null) return;
    await tick();
    if (turned && error === null && staleError === null)
      shelfArea?.scrollIntoView({ block: "start" });
    const keepsPlace = turned;
    turned = false;
    const doc = title?.ownerDocument;
    const active = doc?.activeElement;
    // Tác giả đã sang chỗ khác trong lúc chờ thì không kéo về.
    if (
      active &&
      active !== doc.body &&
      active.isConnected &&
      !active.matches(":disabled")
    )
      return;
    // Hộp thoại lỗi đã đóng vẫn còn nút trong trang, nên chỉ lấy nút đang hiện.
    const target =
      [...(failure?.querySelectorAll<HTMLElement>("button") ?? [])].find(
        (button) => button.checkVisibility(),
      ) ??
      (from === "retry"
        ? null
        : pager?.querySelector<HTMLElement>(".pages button:enabled")) ??
      title;
    target?.focus({ preventScroll: keepsPlace && error === null });
  }

  function turn(step: -1 | 1) {
    const next = page + step;
    if (next < 1 || next > pageCount) return;
    pressed = step < 0 ? "previous" : "next";
    turned = true;
    createError = null;
    page = next;
  }

  function retry() {
    pressed = "retry";
    attempt += 1;
  }

  function applyFilter(next: Partial<ShelfFilter>) {
    globalThis.clearTimeout(searchTimer);
    page = 1;
    createError = null;
    filter = { ...filter, ...next };
  }

  // Chữ đang ghép (Telex, VNI) chưa phải chữ tác giả muốn tìm.
  function searchLater() {
    globalThis.clearTimeout(searchTimer);
    if (composing) return;
    searchTimer = globalThis.setTimeout(() => {
      if (typed !== filter.text) applyFilter({ text: typed });
    }, SEARCH_DELAY_MS);
  }

  function clearSearch() {
    applyFilter({ text: "" });
    searchBox?.querySelector("input")?.focus();
  }

  function edited({ last_edited: { utc_ms, chapter } }: ShelfStory): string {
    const text = editedText(utc_ms);
    const day = text.charAt(0).toLocaleLowerCase("vi") + text.slice(1);
    return chapter?.chapter_no == null
      ? t("library.shelf.card_edited", { day })
      : t("library.shelf.card_edited_chapter", { day, no: chapter.chapter_no });
  }

  function runMenu(id: string) {
    if (id === "backup") onchoosebackup?.();
    else if (id === "import") importPackage?.();
    else newStoryTools();
  }

  // Bản thảo và số trên các tab, đọc sau Kệ vì cần mã của Thư viện.
  async function readRest(
    { library_id, library_context_id: context_id }: ShelfPage,
    isCurrent: () => boolean,
  ): Promise<void> {
    counted ??= recount(library_id);
    const moved = draftsStale;
    if (context_id === null || (draftsCurrent && !moved)) {
      await counted;
      settleDrafts(() => (restKnown = true));
      return;
    }
    let next: LibDraftListRes | null = null;
    let failure: unknown = null;
    try {
      next = await library.listDrafts({ context_id, volume_id: null }, 0);
    } catch (received) {
      failure = received;
    }
    // Chưa có bản thảo thì số đếm quyết định tab mở sẵn.
    if ((next?.total ?? 0) === 0) await counted;
    settleDrafts(() => {
      if (!isCurrent()) return;
      restKnown = true;
      draftsError = failure;
      draftsCurrent = failure === null;
      if (next !== null) drafts = next;
      if (moved) {
        draftsStale = false;
        draftsRead += 1;
      }
      void returnToDraft();
    });
  }

  $effect(() => {
    if (shelf) memory.data = { shelf, filter: shownFilter, drafts, counts };
  });

  // Trả focus và chỗ cuộn khi trang đã hiện đủ, vì chỗ cuộn cần đủ chiều cao trang.
  $effect(() => {
    if (!paint.shown || shelf === null) return;
    untrack(() => {
      onready?.();
      void restore();
    });
  });

  // Có Truyện mới tạo trong hộp thì Kệ cũng phải đọc lại, kể cả khi đã Hủy lượt dời.
  function draftsChanged(moved: boolean, index: number) {
    if (moved) {
      draftsStale = true;
      draftFocus = index;
    }
    attempt += 1;
  }

  async function returnToDraft() {
    const index = draftFocus;
    if (index === null) return;
    draftFocus = null;
    await tick();
    if (!draftList?.focusRow(index)) title?.focus();
  }

  // Chạy sau khi danh sách đúng trang đã dựng: trả focus về thẻ vừa mở, đặt thẻ về đúng khoảng cách
  // với đỉnh khung nhìn như lúc rời. Bố cục đổi làm chỗ đó nằm ngoài khung thì cuộn vừa đủ để thẻ hiện.
  async function restore() {
    const target = returnTo;
    if (target === null) return;
    returnTo = null;
    await tick();
    const link = cards?.querySelector<HTMLElement>(
      `[data-story-id="${CSS.escape(target.storyId)}"]`,
    );
    if (!link) return;
    link.focus({ preventScroll: true });
    pageScroller(link).scrollBy({
      top: link.getBoundingClientRect().top - target.viewportTop,
    });
    link.scrollIntoView({ block: "nearest" });
  }

  async function createStory() {
    if (creating) return;
    creating = true;
    createError = null;
    storyOp ??= newOpId();
    try {
      const storyId = await library.createStory(storyOp);
      storyOp = null;
      openStory(storyId);
    } catch (received) {
      createError = received;
    } finally {
      creating = false;
    }
  }

  function changePageSize(value: string) {
    if (onpagesize) onpagesize(Number(value));
    else pageSize = Number(value);
    page = 1;
    createError = null;
  }
</script>

<section
  class="library"
  class:waiting={!paint.shown}
  aria-labelledby="library-title"
>
  {#if resume}{@render resume(head)}{:else}{@render head(NO_RESUME)}{/if}
  {#if readOnly}
    <div id={readOnlyId}><ViewStateNotice state="read_only" /></div>
  {/if}

  {#if writtenCopy !== null}
    <div class="backup-notice" data-written-copy>
      <p>
        {t("library.vault.written_copy", {
          when: writtenText(writtenCopy.writtenMs),
          name: writtenCopy.name,
        })}
      </p>
      <Button label={t("library.vault.open_copy")} onclick={onopencopy} />
      <Button
        label={t("library.backup.hide")}
        onclick={() => hide(onhidecopy)}
      />
    </div>
  {/if}

  {#if failedBackup !== null}
    <div class="backup-notice failed" data-backup-notice role="status">
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M12 4 2.8 19.5h18.4ZM12 10v4.5M12 17.2h.01" />
      </svg>
      <p>{t("library.backup.failed", { name: failedBackup })}</p>
      <Button label={t("library.backup.view")} onclick={onchoosebackup} />
    </div>
  {:else if needsBackup}
    <div class="backup-notice" data-backup-notice>
      <p>
        {t(vaultSynced ? "library.backup.synced" : "library.backup.none")}
      </p>
      <Button label={t("library.backup.choose")} onclick={onchoosebackup} />
      <Button
        label={t("library.backup.hide")}
        onclick={() => hide(onhidebackup)}
      />
    </div>
  {:else if sameDrive}
    <div class="backup-notice" data-backup-notice>
      <p>{t("library.backup.same_drive")}</p>
      <Button
        label={t("library.backup.choose_other")}
        onclick={onchoosebackup}
      />
      <Button
        label={t("library.backup.hide")}
        onclick={() => hide(onhidesamedrive)}
      />
    </div>
  {:else if showsPlace && !empty}
    {@render place()}
  {/if}

  {#if staleError !== null}
    {@render loadError(staleError)}
  {/if}
  {#if shelf === null && error !== null}
    {@render loadError(error)}
  {:else if empty && error === null}
    <div class="empty">
      <EmptyState
        title={t("library.empty.title")}
        description={t("library.empty.description")}
      >
        {#snippet actions()}
          <NewDraftButton
            label={t("library.draft.new_first")}
            variant="primary"
            busy={creatingDraft}
            locked={draftLocked}
            explainedBy={readOnly ? readOnlyId : undefined}
            onclick={newDraft}
          />
          {@render newStory()}
        {/snippet}
      </EmptyState>
    </div>
    {@render createFailed()}
    {#if showsPlace}{@render place()}{/if}
    {#if elsewhere.length > 0}
      <div class="elsewhere">
        <MenuButton
          items={elsewhere}
          label={t("library.empty.elsewhere")}
          variant="ghost"
          onselect={(id: string) => void lookElsewhere(id)}
        />
      </div>
      {#if elsewhereError !== null}<ErrorState error={elsewhereError} />{/if}
    {/if}
  {:else}
    <section
      class="shelf"
      aria-labelledby="library-stories"
      aria-busy={loading}
      bind:this={shelfArea}
    >
      <div class="shelf-head">
        <h2 id="library-stories">
          {shelf === null || shownSearch
            ? t("library.shelf.heading")
            : t("library.shelf.stories", { count: shelf.total_stories })}
        </h2>
        <!-- Luôn có sẵn, để trình đọc màn hình đọc lên khi chữ đổi. -->
        <span class="matches" role="status">
          {#if shelf !== null && shownSearch}
            {t("library.shelf.matches", { count: shelf.total_stories })}
          {/if}
        </span>
        {#if searchable}
          <div
            class="search"
            role="search"
            bind:this={searchBox}
            onfocusin={() => (searchFocused = true)}
            onfocusout={() => (searchFocused = false)}
            oncompositionstart={() => (composing = true)}
            oncompositionend={() => {
              composing = false;
              searchLater();
            }}
          >
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path
                d="M15.6 15.6 21 21M17.6 10.8a6.8 6.8 0 1 1-13.6 0 6.8 6.8 0 0 1 13.6 0Z"
              />
            </svg>
            <input
              type="text"
              aria-label={t("library.shelf.search")}
              placeholder={t("library.shelf.search")}
              bind:value={typed}
              oninput={searchLater}
            />
          </div>
        {/if}
        {#if shelf === null || shelf.total_stories > 0 || searching}
          <Dropdown
            label={t("library.shelf.sort")}
            options={sortOptions}
            value={sortId}
            onchange={(value) => applyFilter({ sort: SORTS[value as SortId] })}
          />
        {/if}
        <span class="ghost">{@render newStory()}</span>
      </div>
      {@render createFailed()}
      {#if error !== null}
        {@render loadError(error)}
      {:else if shelf === null}
        <span class="visually-hidden"><LoadingState /></span>
        <ul class="cards" aria-hidden="true">
          {#each SKELETON_CARDS as index (index)}
            <li>
              <span class="card">
                <span class="cover placeholder"></span>
                <span class="card-text">
                  <span class="bar"></span>
                  <span class="bar short"></span>
                </span>
              </span>
            </li>
          {/each}
        </ul>
      {:else if shelf.stories.length === 0}
        <div class="nothing" class:loading>
          <p class="muted">
            {#if searching && shelf.total_stories === 0}
              {t("library.shelf.no_match", { text: filter.text.trim() })}
            {:else if shelf.total_stories === 0}
              {t("library.shelf.no_stories")}
            {:else}
              {t("library.shelf.stories_empty")}
            {/if}
          </p>
          {#if searching}
            <Button
              label={t("library.shelf.clear_search")}
              onclick={clearSearch}
            />
          {:else if archiveOnly}
            <Button
              label={t("library.shelf.archive")}
              onclick={() => void groupTabs?.open(ARCHIVE)}
            />
          {/if}
        </div>
      {:else}
        <ul class="cards" class:loading bind:this={cards}>
          {#each shelf.stories as story (story.story_id)}
            {@const cardId = `${uid}-${story.story_id}`}
            {@const name = story.title || t("library.story.untitled")}
            <li>
              <a
                class="card"
                href={storyHref(story.story_id)}
                aria-labelledby={`${cardId}-title`}
                aria-describedby={`${cardId}-size ${cardId}-edited`}
                data-story-id={story.story_id}
                onclick={(event) =>
                  (returnTo = {
                    storyId: story.story_id,
                    viewportTop:
                      event.currentTarget.getBoundingClientRect().top,
                  })}
              >
                <span class="cover placeholder" aria-hidden="true">
                  <StoredImage
                    assetId={story.cover_asset_id}
                    read={readCover}
                    {covers}
                    lazy
                  />
                </span>
                <span class="card-text">
                  <span class="card-title" id={`${cardId}-title`} title={name}>
                    {name}
                  </span>
                  <small id={`${cardId}-size`}>
                    {story.volume_count === 0
                      ? t("library.shelf.card_no_volume", {
                          chapters: story.chapter_count,
                        })
                      : t("library.shelf.card_volumes", {
                          volumes: story.volume_count,
                          chapters: story.chapter_count,
                        })}
                  </small>
                  <small
                    id={`${cardId}-edited`}
                    title={story.last_edited.chapter?.title || undefined}
                  >
                    {edited(story)}
                  </small>
                </span>
              </a>
            </li>
          {/each}
        </ul>
      {/if}
    </section>

    {#if shelf !== null && error === null && shelf.total_stories > 0}
      <nav
        class="pager"
        aria-label={t("library.shelf.pagination")}
        bind:this={pager}
      >
        <Dropdown
          label={t("library.shelf.page_size")}
          options={sizeOptions}
          value={String(pageSize ?? shelf.page_size)}
          disabled={readOnly}
          onchange={changePageSize}
        />
        <span class="pages">
          <Button
            label={t("library.shelf.previous")}
            disabled={shelf.page <= 1}
            onclick={() => turn(-1)}
          />
          <span aria-live="polite">
            {t("library.shelf.page_of", { page: shelf.page, count: pageCount })}
          </span>
          <Button
            label={t("library.shelf.next")}
            disabled={shelf.page >= pageCount}
            onclick={() => turn(1)}
          />
        </span>
      </nav>
    {/if}
  {/if}
  {#if error === null && shelf !== null}
    {#if draftsError !== null}
      <ErrorState error={draftsError} onretry={() => (attempt += 1)} />
    {/if}
    <!-- Chưa có tab Bản thảo thì số đếm quyết định tab mở sẵn, nên đợi đếm xong. -->
    {#if drafts !== null || draftsPending || counts !== null}
      <LibraryGroups
        bind:this={groupTabs}
        views={groups}
        counts={counts ?? {}}
        settled={restKnown}
        {arrival}
        onchoose={ontab}
        {readOnly}
        drafts={(drafts !== null || draftsPending) && !empty
          ? {
              label: t("library.draft.heading"),
              count: drafts?.total ?? null,
              panel: draftPanel,
            }
          : undefined}
      />
    {/if}
  {/if}
</section>

{#snippet resumeFailed(failed: ResumeFailure | null)}
  {#if failed !== null}
    <div data-resume-failed>
      <ErrorState error={failed.error} onretry={failed.retry} />
    </div>
  {/if}
{/snippet}

{#snippet head({ state: point, journey, busy, open }: ResumeHead)}
  {@const ready = error === null && shelf !== null}
  <div class="page-head">
    <div class="heading">
      <h1 id="library-title" tabindex="-1" bind:this={title}>
        {t("library.page.title")}
      </h1>
      {#if ready && point.kind === "loading"}
        <div class="resume pending"><LoadingState /></div>
      {:else if ready && point.kind === "point"}
        <!-- Viết liền, vì dấu cách giữa các phần hiện đúng như trong câu dịch. -->
        <p class="resume" data-resume-line title={point.detail}>
          <span class="point">
            <span class="lead">{point.lead}</span><span class="name">
              {point.title}
            </span><span class="lead">{point.tail}</span>
          </span>{#if point.note !== null}<span class="note">
              {point.note}
            </span>{/if}
        </p>
        {@render resumeFailed(point.failed)}
      {:else if ready && point.kind === "archived"}
        <div class="archived" data-resume-line>
          <span>{point.line}</span>
          <Button
            label={t("resume.notice.view_archive")}
            onclick={point.view}
          />
        </div>
        {@render resumeFailed(point.failed)}
      {:else if ready && point.kind === "error"}
        <div data-resume-line>
          <ErrorState error={point.error} onretry={point.retry} />
        </div>
      {/if}
      {#if ready && journey}<JourneyLines {...journey} />{/if}
    </div>
    {#if ready}
      <div class="actions">
        {#if !empty}
          {#if point.kind === "point"}
            <span class="resume-action" data-resume-action>
              <Button
                variant="primary"
                label={t("resume.card.resume")}
                {busy}
                onclick={open}
              />
            </span>
          {/if}
          <NewDraftButton
            label={t("library.draft.new")}
            variant={point.kind === "none" || point.kind === "archived"
              ? "primary"
              : "secondary"}
            busy={creatingDraft}
            locked={draftLocked}
            shortcut
            explainedBy={readOnly ? readOnlyId : undefined}
            onclick={newDraft}
          />
        {/if}
        <MenuButton
          items={menuItems}
          label={t("library.page.actions")}
          variant="ghost"
          onselect={runMenu}
        >
          <span aria-hidden="true">⋯</span>
        </MenuButton>
      </div>
    {/if}
  </div>
{/snippet}

{#snippet loadError(shown: unknown)}
  <div class="failure" bind:this={failure}>
    <LoadError error={shown} onretry={retry} {onreopen} focusFallback={title} />
  </div>
{/snippet}

{#snippet createFailed()}
  {#if createError !== null && error === null}
    <div class="create-failed">
      <ErrorState error={createError} onretry={() => void createStory()} />
    </div>
  {/if}
{/snippet}

{#snippet newStory()}
  <Button
    label={t("library.shelf.new_story")}
    busy={creating}
    disabled={readOnly}
    onclick={() => void createStory()}
  />
{/snippet}

{#snippet place()}
  {@const [before, after] = t("library.vault.place", {
    path: "{path}",
  }).split("{path}")}
  <div class="place" data-vault-place>
    <p>{before}<b>{vaultFolder}</b>{after}</p>
    <Button
      label={t("library.backup.hide")}
      onclick={() => hide(onhideplace)}
    />
  </div>
{/snippet}

{#snippet draftPanel()}
  {@const context_id = shelf?.library_context_id}
  {#if drafts === null}
    <LoadingState />
  {:else if context_id}
    <p class="muted about">{t("library.draft.about")}</p>
    {#key draftsRead}
      <DraftList
        bind:this={draftList}
        {library}
        home={{ context_id, volume_id: null }}
        first={drafts}
        {docHref}
        note={t("library.draft.outside_story")}
        actions={[
          {
            label: t("library.move.open"),
            locked: readOnly,
            run: ({ doc_id, title }: Draft, index: number) =>
              moveDraft(
                { target: { context_id, doc_id }, title },
                (moved: boolean) => draftsChanged(moved, index),
              ),
          },
        ]}
      />
    {/key}
  {/if}
{/snippet}

<style>
  /* Trong suốt chứ không gỡ: chỗ, focus và cuộn chạy như thường trong lúc đợi (phiếu P-E79). Phần tử của thành phần
     con cũng phải theo, nên chọn mọi con trực tiếp trừ đầu trang; ở đầu trang chỉ tên trang hiện ngay. */
  .library.waiting > :global(:not(.page-head)),
  .library.waiting .actions,
  .library.waiting .heading > :global(:not(h1)) {
    opacity: 0;
  }

  .library {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
    color: var(--color-text);
  }

  .page-head {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-3) var(--space-5);
  }

  .heading {
    flex: 1;
    min-inline-size: calc(var(--space-8) * 4);
  }

  /* Câu ghi chú luôn đọc đủ: không vừa cùng dòng thì xuống dòng riêng. */
  .resume {
    display: flex;
    flex-wrap: wrap;
    column-gap: var(--space-1);
    margin: var(--space-1) 0 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    color: var(--color-text-muted);
  }

  .point {
    display: flex;
    min-inline-size: 0;
    max-inline-size: 100%;
    white-space: pre;
  }

  .point > span {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* Tên Chương co trước; chỉ khi nó hết chỗ thì tên Truyện mới bị cắt. */
  .point > .name {
    flex-shrink: 1000;
  }

  /* Giữ đúng một dòng như khi đã có điểm. */
  .pending {
    display: flex;
    align-items: center;
    block-size: var(--line-height-secondary);
  }

  .note::before {
    content: "· ";
  }

  .archived {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    margin-block-start: var(--space-1);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    color: var(--color-text-muted);
    overflow-wrap: anywhere;
  }

  /* Chỉ để tìm lại nút khi trả focus. */
  .resume-action {
    display: contents;
  }

  h1 {
    margin: 0;
    font-size: var(--font-size-page-title);
    line-height: var(--line-height-page-title);
  }

  h2 {
    margin: 0;
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  /* B1 `.sh-head`: cao 36 px (32 + 4), mọi phần canh giữa; khung chờ cũng cao như vậy. */
  .shelf-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    min-block-size: calc(var(--control-height) + var(--space-1));
    margin-block-end: var(--space-3);
  }

  .matches {
    flex: 1;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    font-variant-numeric: tabular-nums;
  }

  .create-failed {
    margin-block-end: var(--space-3);
  }

  /* A0 `.asb`: kính lúp nằm trong ô, cách mép 11 px. */
  .search {
    position: relative;
    inline-size: calc(var(--space-8) * 4);
  }

  .search svg {
    position: absolute;
    inset-block: 0;
    inset-inline-start: var(--space-3);
    inline-size: var(--space-4);
    block-size: 100%;
    fill: none;
    stroke: var(--color-text-muted);
    stroke-width: 1.7;
    stroke-linecap: round;
    pointer-events: none;
  }

  .search input {
    box-sizing: border-box;
    inline-size: 100%;
    block-size: var(--control-height);
    padding: 0 var(--space-3) 0 calc(var(--space-6) + var(--space-1));
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
  }

  .search input::placeholder {
    color: var(--color-text-muted);
    opacity: 1;
  }

  .search input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  /* B1: nút phụ ở đầu khu Truyện không viền, không nền. */
  .ghost :global(button:is(:enabled, :disabled)) {
    border-color: transparent;
    background: transparent;
  }

  .ghost :global(button:hover:enabled) {
    background: var(--color-selected);
  }

  .loading {
    opacity: 0.6;
  }

  .nothing {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .failure {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .bar {
    block-size: var(--space-3);
    border-radius: var(--radius-control);
    background: var(--color-selected);
  }

  .short {
    inline-size: 60%;
  }

  .visually-hidden {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  /* Màn kho trống theo Trang-thai §1: thẻ có viền, tiêu đề hai dòng chữ có chân 32 px. */
  .empty {
    display: grid;
    align-content: center;
    box-sizing: border-box;
    min-block-size: calc(var(--space-8) * 4 + var(--space-3));
    padding: 0 calc(var(--space-5) + var(--space-1));
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-bg);
  }

  .empty :global(h2) {
    font-family: var(--font-writing);
    font-size: var(--space-6);
    font-weight: var(--font-weight-medium);
    line-height: 1.2;
    white-space: pre-line;
  }

  .muted {
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    color: var(--color-text-muted);
  }

  /* Sau `.muted`, vì quy tắc đó xóa mọi lề. */
  .about {
    margin-block-end: var(--space-3);
  }

  .backup-notice {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  .backup-notice.failed {
    border-color: var(--color-error);
    background: var(--color-error-bg);
    color: var(--color-error-text);
  }

  .backup-notice svg {
    inline-size: var(--space-5);
    block-size: var(--space-5);
    fill: none;
    stroke: currentcolor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .backup-notice p {
    flex: 1;
    margin: 0;
  }

  /* Dòng chỗ đặt kho là thông tin, không phải việc cần làm, nên nhẹ hơn dòng nhắc sao lưu: không khung. */
  .place {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .place p {
    min-inline-size: 0;
    margin: 0;
    overflow-wrap: anywhere;
  }

  .place b {
    color: var(--color-text);
    font-weight: var(--font-weight-medium);
  }

  /* Lưới thẻ Kệ theo canvas A0 09/12 (`.sh-cards`): cột tối thiểu 156 px, khoảng cách 18 px; bộ token
     không có hai cỡ này nên dựng từ thang khoảng cách (phiếu P-B20). */
  .cards {
    display: grid;
    grid-template-columns: repeat(
      auto-fill,
      minmax(calc(var(--space-8) * 2 + var(--space-3)), 1fr)
    );
    gap: calc(var(--space-3) * 1.5);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* `border-box`: thẻ cao đúng bằng ô lưới kể cả đệm và viền, để hai hàng cách nhau đúng 18 px
     (C3 duyệt vòng 1 #116). */
  .card {
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    block-size: 100%;
    overflow: hidden;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
    color: inherit;
    text-decoration: none;
  }

  .card:hover {
    border-color: var(--color-control-line);
    box-shadow: var(--shadow-card-hover);
  }

  .card:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .cover {
    position: relative;
    inline-size: 100%;
    aspect-ratio: 2 / 3;
  }

  .placeholder {
    background: var(--color-selected);
  }

  /* Tương phản cao bỏ nền, nên bìa chưa có ảnh cần một đường phân cách với phần chữ. */
  @media (forced-colors: active) {
    .cover {
      box-sizing: border-box;
      border-block-end: var(--border-width) solid CanvasText;
    }
  }

  /* B1 `.sh-cb`: chỉ phần chữ có đệm, bìa chạm mép thẻ. */
  .card-text {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3);
  }

  .card small {
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    color: var(--color-text-muted);
  }

  /* Tên dài dừng ở hai dòng để không kéo cao cả hàng; đủ tên ở `title`. */
  .card-title {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    font-weight: var(--font-weight-medium);
    overflow-wrap: anywhere;
  }

  .pager {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }

  .pages {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
