<!-- Tab Timeline (phiếu P-B70; A25 mục 1): danh sách theo thứ tự kể, Bản đồ Chương thu sẵn và cột Arc. -->
<script lang="ts">
  import { tick, untrack, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import { pageScroller } from "../../shell/scroll-pane";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { TlArc } from "../../types/gen/TlArc";
  import type { TlArcTarget } from "../../types/gen/TlArcTarget";
  import type { TlNarrativeScene } from "../../types/gen/TlNarrativeScene";
  import type { TlSceneMoveStep } from "../../types/gen/TlSceneMoveStep";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { RowSelection } from "../../ui/list-reader/selection.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import ArcColumn from "./ArcColumn.svelte";
  import ArcDialog from "./ArcDialog.svelte";
  import ArchiveDialog from "./ArchiveDialog.svelte";
  import ChapterMap from "./ChapterMap.svelte";
  import {
    arcCount,
    chapterLabel,
    errorText,
    matchesQuery,
    sceneTypeName,
    shownName,
  } from "./labels";
  import { writtenSceneLabel } from "../../text/scene-label";
  import MemberArcsDialog from "./MemberArcsDialog.svelte";
  import MoreButton from "./MoreButton.svelte";
  import SceneDialog from "./SceneDialog.svelte";
  import { SceneFind } from "./scene-find.svelte";
  import SceneFindBar from "./SceneFindBar.svelte";
  import ScenePlaceDialog from "./ScenePlaceDialog.svelte";
  import SceneRow from "./SceneRow.svelte";
  import ScenesArcDialog from "./ScenesArcDialog.svelte";
  import SelectionBar from "./SelectionBar.svelte";
  import {
    arcMembers,
    arcsInScope,
    boardGroups,
    canWrite,
    groupsOf,
    hasScenes,
    isWritten,
    othersAt,
    placeOfScene,
    scenesIn,
    scenesOf,
    scenesOfType,
    sortedArcs,
    stepPosition,
    stepsTo,
    type ArcChange,
    type Board,
    type BoardChapter,
    type BoardGroup,
    type BoardScene,
    type MemberArcs,
    type SceneFields,
    type SceneSpot,
    type TabPlace,
  } from "./timeline";

  type RevealKind = "scene" | "chapter" | "arc" | "title";

  interface Props {
    // null khi không có Timeline mang ID đang mở.
    board: Board | null;
    situation: ViewState;
    // Chương đang viết, để Bản đồ Chương chỉ chỗ.
    currentChapterId?: string;
    // Các hàm ghi có thể chờ lõi: hộp ở lại tới khi xong, ném lỗi thì hộp hiện câu của lỗi đó. Hàm chỉ xong khi
    // `board` đã đọc lại, để focus đưa được tới dòng mới.
    // Trả về ID của cảnh vừa thêm.
    onaddscene: (
      fields: SceneFields,
      volumeId: VolumeId | null,
    ) => string | Promise<string>;
    // `before` là ba trường trước khi sửa.
    onsavescene: (
      sceneId: string,
      fields: SceneFields,
      before: SceneFields,
    ) => void | Promise<void>;
    onarchivescene: (sceneId: string, name: string) => void | Promise<void>;
    // Dời cảnh dự kiến (phiếu P-F27, P-F82): `board` đổi ngay, nơi dùng tự gửi lõi và báo kết quả. Thiếu thì không có
    // mục dời.
    onmovescenes?: (steps: readonly TlSceneMoveStep[]) => void;
    // Lưu các Arc của một cảnh hay một Chương; thiếu thì không có «Thuộc Arc…».
    onmemberarcs?: (
      target: TlArcTarget,
      name: string,
      change: MemberArcs,
    ) => void | Promise<void>;
    // Trả về ID của Arc vừa lưu. `before` là Arc lúc mở hộp, null khi tạo mới.
    onsavearc: (
      change: ArcChange,
      before: TlArc | null,
    ) => string | Promise<string>;
    onarchivearc: (arcId: string, name: string) => void | Promise<void>;
    // Mở Chương, hoặc Chương tại một cảnh đã có bản văn (phiếu P-F26); thiếu thì tên Chương chỉ để đọc.
    onopen?: (
      chapter: BoardChapter,
      scene: TlNarrativeScene | null,
      here: TabPlace,
    ) => void;
    // Chỗ đang xem lúc rời màn; chỉ đọc khi màn vừa mở.
    place?: TabPlace | null;
    // Chữ tìm sẵn khi vừa mở màn (phiếu P-F82).
    find?: string;
    // Tác giả bỏ hộp sau một lượt ghi lỗi.
    onabandon?: () => void;
    // Timeline tắt vẫn xem được, chỉ mờ lệnh ghi (phiếu P-E19); thiếu thì che cả bảng.
    readableWhenOff?: boolean;
    // Có thì hiện nút «Công cụ và kiểm tra» khi Timeline tắt.
    onopentools?: () => void;
    // Lần đọc đầu lỗi: câu lỗi và «Thử lại» đứng ở chỗ danh sách (phiếu P-F78).
    readError?: Snippet;
  }

  let {
    board,
    situation,
    currentChapterId,
    onaddscene,
    onsavescene,
    onarchivescene,
    onmovescenes,
    onmemberarcs,
    onsavearc,
    onarchivearc,
    onopen,
    place = null,
    find: startFind = "",
    onabandon,
    readableWhenOff = false,
    onopentools,
    readError,
  }: Props = $props();

  // Giá trị của «Chưa phân bổ» trong ô chọn nơi.
  const UNALLOCATED = "";

  type Archiving =
    | { readonly kind: "scene"; readonly scene: BoardScene }
    | { readonly kind: "arc"; readonly arc: TlArc };

  let root = $state<HTMLElement>();
  const left = untrack(() => place);
  let mapOpen = $state(left?.mapOpen ?? false);
  let arcOpen = $state(left?.arcOpen ?? false);
  let volumeId = $state(left?.volume ?? null);
  let selectedArc = $state(left?.arc ?? null);
  let arcQuery = $state("");
  // Mỗi lần mở là một hộp mới với chữ đọc lại từ đầu. Hộp vẫn nằm lại sau khi đóng, vì nó trả focus ở sự kiện `close`.
  let dialogKey = $state(0);
  // Hộp cảnh, hộp Arc: null là tạo mới.
  let sceneOpen = $state(false);
  let editedScene = $state<BoardScene | null>(null);
  let arcDialogOpen = $state(false);
  let editedArc = $state<TlArc | null>(null);
  let archiveOpen = $state(false);
  let placeOpen = $state(false);
  let memberArcsOpen = $state(false);
  // Các cảnh của hộp «Chuyển tới…» và hộp «Thuộc Arc…» của nhiều cảnh.
  let chosen = $state.raw<readonly BoardScene[]>([]);
  let scenesArcOpen = $state(false);
  // Cảnh hay Chương của hộp «Thuộc Arc…», kèm tên đang hiện.
  let member = $state.raw<{
    readonly target: TlArcTarget;
    readonly name: string;
  } | null>(null);
  // Nơi vừa đặt hoặc chuyển cảnh, để hộp thêm cảnh mở sẵn ở đó; trống là Chưa phân bổ.
  let lastPlace = $state(UNALLOCATED);
  let onlyArc = $state(false);
  // Loại cảnh đang lọc; trống là mọi loại.
  let sceneType = $state("");
  let archiving = $state<Archiving | null>(null);

  let busy = $state(false);
  let failure = $state("");

  const covered = $derived(situation === "off" && !readableWhenOff);
  const writable = $derived(canWrite(situation));
  const loading = $derived(situation === "loading");
  // Chưa đọc xong thì lấy câu chữ của Timeline của Truyện, là chỗ mở thường gặp.
  const inStory = $derived(!board || board.timeline.kind === "story");
  const hasChapters = $derived((board?.chapters.length ?? 0) > 0);
  // Quyển đang lọc có thể biến mất khi đổi tình huống.
  const scope = $derived(
    board?.volumes.some(({ volume_id }) => volume_id === volumeId)
      ? volumeId
      : null,
  );
  const scopedArcs = $derived(board ? arcsInScope(board, scope) : []);
  const currentArc = $derived(
    scopedArcs.find(({ arc_id }) => arc_id === selectedArc),
  );
  // Chỉ tô khi cột Arc đang mở, vì chỉ ở đó mới bỏ tô được.
  const marked = $derived.by(() => {
    if (!board || !arcOpen || !currentArc) return new Set<string>();
    const { chapters, scenes } = arcMembers(board, currentArc.arc_id, scope);
    return new Set<string>([
      ...chapters.map(({ chapter_id }) => chapter_id),
      ...scenes.map(({ scene_id }) => scene_id),
    ]);
  });
  const filtering = $derived(onlyArc && arcOpen && currentArc !== undefined);
  // «Loại cảnh» đứng cạnh ô tìm nên lọc được cả khi cột Arc đóng (phiếu P-F82).
  const typed = $derived(
    board && sceneType !== "" ? scenesOfType(board, sceneType) : null,
  );
  // Các dòng còn hiện khi đang lọc; null là hiện hết.
  const kept = $derived(
    typed && filtering
      ? typed.intersection(marked)
      : filtering
        ? marked
        : typed,
  );
  const allGroups = $derived(board ? boardGroups(board) : []);
  const groups = $derived(kept ? groupsOf(allGroups, kept) : allGroups);
  // Bộ lọc đang bật không để lại dòng nào.
  const emptied = $derived(
    kept !== null && groups.length === 0 && allGroups.length > 0,
  );
  const searchable = $derived(
    board !== null && !loading && !covered && hasScenes(board),
  );
  const shownScenes = $derived(scenesIn(groups));
  const places = $derived(
    board && board.volumes.length > 0
      ? [
          ...board.volumes.map(({ volume_id, title }) => ({
            value: volume_id,
            label: title,
          })),
          { value: UNALLOCATED, label: t("timeline.unallocated") },
        ]
      : [],
  );
  const arcMark = $derived(
    currentArc
      ? t("timeline.arc.mark", { name: shownName(currentArc.title) })
      : "",
  );
  const menuItems = $derived([
    { id: "arc", label: t("timeline.menu.arc") },
    ...(hasChapters
      ? [
          {
            id: "map",
            label: t(mapOpen ? "timeline.map.hide" : "timeline.map.show"),
          },
        ]
      : []),
  ]);

  // Chạy một lượt ghi của hộp đang mở. Trả null khi lỗi hoặc đang có lượt khác.
  async function attempt<T>(
    run: () => T | Promise<T>,
  ): Promise<{ readonly value: T } | null> {
    if (busy) return null;
    busy = true;
    failure = "";
    try {
      return { value: await run() };
    } catch (error) {
      failure = errorText(error);
      return null;
    } finally {
      busy = false;
    }
  }

  const dialogOpen = $derived(
    sceneOpen ||
      arcDialogOpen ||
      archiveOpen ||
      memberArcsOpen ||
      scenesArcOpen ||
      placeOpen,
  );

  // Đóng hộp mà câu lỗi còn đó là tác giả bỏ lượt ghi ấy.
  $effect(() => {
    if (dialogOpen || !failure) return;
    failure = "";
    onabandon?.();
  });

  function rowBy(name: string, id: string): HTMLElement | null {
    return (
      root?.querySelector<HTMLElement>(`[${name}="${CSS.escape(id)}"]`) ?? null
    );
  }

  // Hộp vừa đóng còn trả focus về nút mở nó ở sự kiện `close`; chờ xong rồi mới đưa tới đích.
  async function focusAfterClose(
    target: () => HTMLElement | null | undefined,
  ): Promise<void> {
    await tick();
    root?.ownerDocument.defaultView?.requestAnimationFrame(() => {
      // Dòng định tới có thể vừa bị bộ lọc giấu cùng mọi dòng khác.
      const element = emptied ? unfilterButton() : target();
      element?.scrollIntoView({ block: "nearest" });
      element?.focus({ preventScroll: true });
    });
  }

  function selectMenu(id: string): void {
    if (id === "map") mapOpen = !mapOpen;
    else void openArcs();
  }

  async function openArcs(): Promise<void> {
    arcQuery = "";
    arcOpen = true;
    await tick();
    root
      ?.querySelector<HTMLElement>("[data-arc-column] [data-arc-close] button")
      ?.focus();
  }

  // Chọn Arc thì tới thành viên đầu tiên theo thứ tự kể; focus ở lại cột Arc để xem Arc kế.
  async function selectArc(id: string): Promise<void> {
    selectedArc = currentArc?.arc_id === id ? null : id;
    if (selectedArc === null) return;
    await tick();
    root
      ?.querySelector("[data-arc-mark]")
      ?.closest("li")
      ?.scrollIntoView({ block: "center" });
  }

  function closeArcs(): void {
    arcOpen = false;
    root?.querySelector<HTMLElement>("[data-timeline-menu] button")?.focus();
  }

  function showAll(): void {
    onlyArc = false;
    sceneType = "";
  }

  // ---------- bộ lọc không còn dòng nào (phiếu P-F82) ----------

  const unfilterButton = () =>
    root?.querySelector<HTMLElement>("[data-filter-empty] button");

  let noticed = false;
  $effect(() => {
    if (!emptied) noticed = false;
    if (!emptied || noticed || dialogOpen) return;
    noticed = true;
    void focusAfterClose(unfilterButton);
  });

  async function leaveFilter(): Promise<void> {
    showAll();
    await tick();
    root?.querySelector<HTMLElement>("[data-timeline-title]")?.focus();
  }

  // ---------- tìm cảnh (phiếu P-F82) ----------

  const find = new SceneFind({
    shown: () => shownScenes,
    all: () => (board ? scenesOf(board) : []),
    row: (id) => rowBy("data-scene", id),
    pane: () => (root ? pageScroller(root) : null),
  });
  const findInput = () =>
    root?.querySelector<HTMLInputElement>("[data-scene-find] input");

  async function unfilterFound(): Promise<void> {
    showAll();
    await find.show(find.standing);
    findInput()?.focus({ preventScroll: true });
  }

  // Mở từ trang Tìm kiếm kèm câu đang gõ: tìm ngay khi bảng vừa đọc xong.
  let started = untrack(() => startFind === "" || place !== null);
  $effect(() => {
    if (started || !searchable) return;
    started = true;
    untrack(() => {
      find.query = startFind;
      void find.typed();
    });
    void tick().then(() => findInput()?.focus({ preventScroll: true }));
  });

  // ---------- chọn nhiều cảnh (phiếu P-F82, Phần 2) ----------

  const selection = new RowSelection(() =>
    shownScenes.map(({ scene_id }) => scene_id),
  );
  const selectedScenes = $derived.by(() => {
    if (selection.ids.length === 0) return [];
    const ids = new Set(selection.ids);
    return shownScenes.filter(({ scene_id }) => ids.has(scene_id));
  });

  // Ctrl+F vào ô tìm; Esc bỏ chọn trước, lần nữa mới đóng tìm. Nghe cả cửa sổ vì focus có thể đang ở `body`.
  function onkeydown(event: KeyboardEvent): void {
    if (!root?.checkVisibility() || isComposing(event)) return;
    const page = root.ownerDocument;
    const plain = !event.shiftKey && !event.altKey && !event.metaKey;
    if (event.ctrlKey && plain && event.key.toLowerCase() === "f") {
      const input = findInput();
      if (!input) return;
      event.preventDefault();
      if (page.querySelector("dialog[open]") !== null) return;
      input.focus({ preventScroll: true });
      input.select();
      return;
    }
    if (event.key !== "Escape" || event.ctrlKey || !plain) return;
    const { target } = event;
    const elsewhere =
      !(target instanceof Element) ||
      (target !== page.body &&
        !target.contains(root) &&
        !root.contains(target)) ||
      // Ô «Tìm Arc» tự xóa chữ của nó.
      (target.matches("input") && target !== findInput());
    if (
      event.defaultPrevented ||
      elsewhere ||
      page.querySelector("dialog[open], :popover-open") !== null
    )
      return;
    if (selection.ids.length > 0) selection.clear();
    else if (find.query !== "") void find.close();
    else return;
    event.preventDefault();
  }

  // Chương vừa tới từ Bản đồ Chương được tô nền tới lần bấm hay cuộn kế (HD-173).
  let arrived = $state<string | null>(null);
  let arrivedTop = 0;

  async function goToChapter(chapterId: string): Promise<void> {
    // Chương đang bị lọc mất: bỏ lọc để tới được.
    if (kept && !rowBy("data-chapter", chapterId)) {
      showAll();
      await tick();
    }
    const row = rowBy("data-chapter", chapterId);
    if (!row) return;
    row.scrollIntoView({ block: "center" });
    (row.querySelector<HTMLElement>("[data-open]") ?? row).focus({
      preventScroll: true,
    });
    arrived = chapterId;
    arrivedTop = pageScroller(row).scrollTop;
  }

  $effect(() => {
    if (arrived === null || !root) return;
    const page = root.ownerDocument;
    const pane = pageScroller(root);
    const leave = () => (arrived = null);
    // Lượt cuộn tới Chương cũng phát sự kiện này, khi vị trí còn đúng như lúc tới.
    const scrolled = () => {
      if (Math.abs(pane.scrollTop - arrivedTop) >= 1) leave();
    };
    page.addEventListener("pointerdown", leave, true);
    page.addEventListener("scroll", scrolled, true);
    return () => {
      page.removeEventListener("pointerdown", leave, true);
      page.removeEventListener("scroll", scrolled, true);
    };
  });

  const rowOf = (id: string) =>
    rowBy("data-scene", id) ?? rowBy("data-chapter", id);

  function openRow(
    chapter: BoardChapter,
    scene: TlNarrativeScene | null = null,
  ): void {
    const row = scene?.scene_id ?? chapter.chapter_id;
    onopen?.(chapter, scene, {
      arcOpen,
      arc: selectedArc,
      volume: volumeId,
      mapOpen,
      mapHeight:
        root?.querySelector<HTMLElement>("[data-chapter-map]")?.offsetHeight,
      row,
      top: rowOf(row)?.getBoundingClientRect().top ?? 0,
    });
  }

  // Quay lại từ Soạn thảo: dòng đã bấm về đúng chỗ cũ trên màn và giữ focus.
  let settled = left === null;
  $effect(() => {
    if (settled || !board || loading || !left || !root) return;
    settled = true;
    const row = rowOf(left.row);
    if (!row) return;
    pageScroller(root).scrollTop += row.getBoundingClientRect().top - left.top;
    row
      .querySelector<HTMLElement>("[data-open]")
      ?.focus({ preventScroll: true });
  });

  // Tên cảnh, tên Chương cũng là nút, nên nút ⋯ phải tìm theo loại.
  const rowMenu = (row: Element | null | undefined) =>
    row?.querySelector<HTMLElement>('button[aria-haspopup="menu"]');

  // Nút «Thêm cảnh» ở cuối mỗi nhóm đặt sẵn nhóm đó (phiếu P-F82).
  function addTo({ volume_id }: BoardGroup): void {
    lastPlace = volume_id ?? UNALLOCATED;
    openScene(null);
  }

  // Cảnh dự kiến của một Quyển đi với nhóm cuối của Quyển đó; Chương ngoài Quyển không có chỗ cho cảnh dự kiến.
  const takesScenes = (group: BoardGroup): boolean =>
    group.kind === "unallocated" ||
    (group.kind === "volume" &&
      allGroups.findLast(({ volume_id }) => volume_id === group.volume_id)
        ?.key === group.key);

  function openScene(scene: BoardScene | null): void {
    editedScene = scene;
    dialogKey += 1;
    sceneOpen = true;
  }

  // ---------- xếp lại cảnh dự kiến và Arc của cảnh (phiếu P-F27) ----------

  const volumeOf = (place: string): VolumeId | null =>
    board?.volumes.find(({ volume_id }) => volume_id === place)?.volume_id ??
    null;

  // Bảng đổi ngay trong lượt này, nên dòng ở chỗ mới có trước khi tác giả bấm tiếp.
  async function move(
    scene: BoardScene,
    position: TlSceneMoveStep["position"],
  ): Promise<void> {
    onmovescenes?.([{ scene_id: scene.scene_id, position }]);
    await tick();
    const row = rowBy("data-scene", scene.scene_id);
    row?.scrollIntoView({ block: "nearest" });
    rowMenu(row)?.focus({ preventScroll: true });
  }

  const stepOf = (
    scene: BoardScene,
    step: -1 | 1,
  ): (() => void) | undefined => {
    const to =
      board &&
      stepPosition(
        board,
        scene.scene_id,
        step,
        ({ scene_id }) => !kept || kept.has(scene_id),
      );
    return to ? () => void move(scene, to) : undefined;
  };

  function orderOf(scene: BoardScene) {
    if (!onmovescenes || isWritten(scene)) return undefined;
    return {
      up: stepOf(scene, -1),
      down: stepOf(scene, 1),
      move: inStory ? () => openPlaces([scene]) : null,
    };
  }

  function openPlaces(scenes: readonly BoardScene[]): void {
    chosen = scenes;
    dialogKey += 1;
    placeOpen = true;
  }

  function openScenesArc(): void {
    chosen = selectedScenes;
    dialogKey += 1;
    scenesArcOpen = true;
  }

  const chosenIds = $derived(chosen.map(({ scene_id }) => scene_id));
  // Chọn sẵn một nơi khác nơi đang đứng, vì «Lên», «Xuống» đã lo việc gần; chỉ có một nơi thì là nơi đó.
  const firstPlace = $derived.by(() => {
    const id = chosenIds.at(0);
    const here = board && id !== undefined && placeOfScene(board, id);
    const other = places.find(
      ({ value }) => !here || value !== (here.volume_id ?? UNALLOCATED),
    );
    return (other ?? places.at(0))?.value ?? UNALLOCATED;
  });
  const othersOf = (place: string) =>
    board
      ? othersAt(board, volumeOf(place), chosenIds).map(
          ({ scene_id, title }) => ({
            value: scene_id,
            label: shownName(title),
          }),
        )
      : [];

  function moveTo(place: string, spot: SceneSpot): void {
    const first = chosenIds.at(0);
    if (!board || first === undefined) return;
    lastPlace = place;
    onmovescenes?.(stepsTo(board, chosenIds, volumeOf(place), spot));
    if (chosenIds.length === 1)
      void focusAfterClose(() => rowMenu(rowBy("data-scene", first)));
    else void find.show(first);
  }

  // Chỉ thêm: Arc khác của từng cảnh giữ nguyên, cảnh đã ở trong Arc thì lõi bỏ qua.
  async function saveScenesArc(
    arc: TlArc | null,
    title: string,
  ): Promise<void> {
    const saved = await attempt(() =>
      onsavearc(
        {
          arc_id: arc?.arc_id ?? null,
          title,
          color: arc?.color ?? null,
          add: chosenIds.map((scene) => ({ scene })),
          remove: [],
        },
        arc,
      ),
    );
    if (saved) scenesArcOpen = false;
  }

  function openMemberArcs(target: TlArcTarget, name: string): void {
    member = { target, name };
    dialogKey += 1;
    memberArcsOpen = true;
  }

  async function saveMemberArcs(change: MemberArcs): Promise<void> {
    const opened = member;
    if (!opened || !onmemberarcs) return;
    const same =
      change.title === null &&
      !failure &&
      change.wanted.length === change.before.length &&
      change.wanted.every((id) => change.before.includes(id));
    if (
      same ||
      (await attempt(() => onmemberarcs(opened.target, opened.name, change)))
    )
      memberArcsOpen = false;
  }

  // Nút vừa bấm mất cùng thông báo: đưa focus về mục, mục không còn thì về nút tạo loại đó, trừ khi tác giả đã sang chỗ
  // khác. «title» là đầu trang.
  export function reveal(kind: RevealKind, id = ""): void {
    void focusAfterClose(() => {
      const page = root?.ownerDocument;
      if (!root || !page || page.activeElement !== page.body) return null;
      return (
        (kind === "title" ? null : rowMenu(rowBy(`data-${kind}`, id))) ??
        (kind === "scene" || kind === "arc"
          ? root.querySelector<HTMLElement>(`[data-add-${kind}] button`)
          : null) ??
        root.querySelector<HTMLElement>("[data-timeline-title]")
      );
    });
  }

  // Trả ID cảnh vừa thêm; null khi lỗi.
  async function addNew(
    fields: SceneFields,
    place: string,
  ): Promise<string | null> {
    const added = await attempt(() => onaddscene(fields, volumeOf(place)));
    if (!added) return null;
    lastPlace = place;
    // Cảnh mới chưa thuộc Arc nào nên đang bị lọc mất.
    onlyArc = false;
    if (fields.type_code !== sceneType) sceneType = "";
    return added.value;
  }

  async function saveScene(fields: SceneFields, place: string): Promise<void> {
    const scene = editedScene;
    if (!scene) {
      const added = await addNew(fields, place);
      if (added === null) return;
      sceneOpen = false;
      void focusAfterClose(() => rowMenu(rowBy("data-scene", added)));
      return;
    }
    // Lượt trước lỗi thì lõi có thể đã ghi tên khác: vẫn gửi.
    const same =
      !failure &&
      fields.title === scene.title &&
      fields.summary === scene.summary &&
      fields.type_code === scene.type_code;
    if (
      same ||
      (await attempt(() => onsavescene(scene.scene_id, fields, scene)))
    ) {
      sceneOpen = false;
      if (!typed || fields.type_code === sceneType) return;
      // Cảnh vừa đổi loại nên dòng của nó bị lọc mất cùng nút đang giữ focus.
      sceneType = "";
      void focusAfterClose(() => rowMenu(rowOf(scene.scene_id)));
    }
  }

  function openArc(arc: TlArc | null): void {
    editedArc = arc;
    dialogKey += 1;
    arcDialogOpen = true;
  }

  async function saveArc(change: ArcChange): Promise<void> {
    const before = editedArc;
    const same =
      !failure &&
      before?.title === change.title &&
      change.add.length + change.remove.length === 0;
    const saved = same ? null : await attempt(() => onsavearc(change, before));
    if (same || saved) arcDialogOpen = false;
    if (!saved) return;
    const id = saved.value;
    // Arc mới chưa có cảnh nào khác: còn lọc theo Arc thì cả danh sách trống (HD-396).
    if (!before) onlyArc = false;
    selectedArc = id;
    // Arc vừa lưu luôn còn trong cột: bỏ phạm vi Quyển hay chữ đang tìm nếu chúng làm nó khuất.
    if (!scopedArcs.some(({ arc_id }) => arc_id === id)) volumeId = null;
    if (!matchesQuery(change.title, arcQuery)) arcQuery = "";
    // Tên mới có thể làm dòng cũ mất trước khi hộp đóng, cùng nút đã mở hộp: tìm lại nút ở dòng mới.
    const opener = editedArc ? 'button[aria-haspopup="menu"]' : "button";
    void focusAfterClose(() =>
      rowBy("data-arc", id)?.querySelector<HTMLElement>(opener),
    );
  }

  async function confirmArchive(): Promise<void> {
    const target = archiving;
    if (!target || !root) return;
    const [name, id] =
      target.kind === "scene"
        ? ["data-scene", target.scene.scene_id]
        : ["data-arc", target.arc.arc_id];
    // Dòng sắp mất cùng nút đang giữ focus: sang dòng kế, hết thì dòng trước, không còn dòng nào thì nút tạo mới.
    const rows = [...root.querySelectorAll<HTMLElement>(`[${name}]`)];
    const index = rows.findIndex((row) => row.getAttribute(name) === id);
    const next = rows[index + 1] ?? rows[index - 1];
    const done = await attempt(() =>
      target.kind === "scene"
        ? onarchivescene(id, shownName(target.scene.title))
        : onarchivearc(id, shownName(target.arc.title)),
    );
    if (!done) return;
    archiveOpen = false;
    void focusAfterClose(() =>
      next?.isConnected
        ? target.kind === "scene"
          ? rowMenu(next)
          : next.querySelector("button")
        : root?.querySelector<HTMLElement>(
            target.kind === "scene"
              ? "[data-add-scene] button"
              : "[data-add-arc] button",
          ),
    );
  }

  // Arc của Timeline độc lập còn dùng ở Timeline khác mà màn này không thấy, nên không đếm.
  const archivingMembers = $derived(
    board && inStory && archiving?.kind === "arc"
      ? arcCount(board, archiving.arc.arc_id)
      : "",
  );

  function askArchive(target: Archiving): void {
    archiving = target;
    archiveOpen = true;
  }
</script>

<svelte:window {onkeydown} />

<div class="page" bind:this={root}>
  <div class="main" data-timeline-main>
    {#if !board && loading}
      {@render toolbar(null)}
      {#if left?.mapOpen && left.mapHeight && !readError}
        <div
          class="map-place"
          style:--map-height={`${left.mapHeight}px`}
          data-map-place
        ></div>
      {/if}
      {#if readError}{@render readError()}{:else}{@render skeletons()}{/if}
    {:else if !board}
      <EmptyState title={t("timeline.missing")} />
    {:else if covered}
      <EmptyState
        title={t("timeline.off.title")}
        description={t("timeline.off.hint")}
      >
        {#snippet actions()}
          {#if onopentools}
            <Button label={t("timeline.off.open")} onclick={onopentools} />
          {/if}
        {/snippet}
      </EmptyState>
    {:else}
      {@render toolbar(board)}
      <ViewStateNotice state={situation} />
      {#if situation === "off"}
        <p class="notice" role="status">{t("loi.module.off")}</p>
      {/if}
      {#if hasChapters}
        <ChapterMap
          chapters={board.chapters}
          {currentChapterId}
          bind:open={mapOpen}
          disabled={loading}
          onpick={(id: string) => void goToChapter(id)}
        />
      {/if}
      {#if loading}
        {@render skeletons()}
      {:else}
        {#if searchable}
          <SceneFindBar
            bind:query={find.query}
            active={find.active}
            found={find.hits.size}
            hidden={find.hidden}
            types={board.scene_types}
            type={sceneType}
            ontype={(code: string) => (sceneType = code)}
            oninput={() => void find.typed()}
            onnext={() => void find.next()}
            onunfilter={() => void unfilterFound()}
          />
        {/if}
        {#if !hasScenes(board)}
          <EmptyState
            title={t("timeline.empty.title")}
            description={t(
              inStory ? "timeline.empty.hint" : "timeline.empty.hint_here",
            )}
          >
            {#snippet actions()}{@render addScene("primary")}{/snippet}
          </EmptyState>
        {/if}
        {#if emptied}
          <div class="empty" role="status" data-filter-empty>
            <span>
              {t(
                typed
                  ? "timeline.scene.type_no_match"
                  : "timeline.arc.only_empty",
              )}
            </span>
            <Button
              label={t("timeline.filter.clear")}
              onclick={() => void leaveFilter()}
            />
          </div>
        {/if}
        {#each groups as group (group.key)}
          {@render section(group)}
        {/each}
        {#if selectedScenes.length > 0}
          <SelectionBar
            count={selectedScenes.length}
            written={selectedScenes.filter(isWritten).length}
            onmove={onmovescenes && inStory
              ? () => openPlaces(selectedScenes)
              : undefined}
            onarcs={openScenesArc}
            onclear={() => selection.clear()}
          />
        {/if}
      {/if}
    {/if}
  </div>

  {#if board && arcOpen && !covered}
    <ArcColumn
      {board}
      arcs={scopedArcs}
      {scope}
      selected={currentArc?.arc_id ?? null}
      bind:query={arcQuery}
      {writable}
      only={onlyArc}
      ononly={(on: boolean) => (onlyArc = on)}
      onscope={(id: string | null) => (volumeId = id)}
      onselect={(id: string) => void selectArc(id)}
      oncreate={() => openArc(null)}
      onedit={openArc}
      onarchive={(arc: TlArc) => askArchive({ kind: "arc", arc })}
      onclose={closeArcs}
    />
  {/if}
</div>

{#snippet toolbar(shown: Board | null)}
  <header>
    <div class="heading">
      <p class="crumb" data-timeline-place>
        {#if !shown}
          &nbsp;
        {:else if inStory}
          {t("timeline.crumb", { story: shown.timeline.name })}
        {:else}
          {t("timeline.standalone")}
        {/if}
      </p>
      <h1 tabindex="-1" data-timeline-title>
        {!shown || inStory ? t("timeline.title") : shown.timeline.name}
      </h1>
    </div>
    <span data-add-scene>{@render addScene("secondary")}</span>
    <span data-timeline-menu>
      <MoreButton
        label={t("timeline.menu.label")}
        items={menuItems}
        disabled={!shown}
        onselect={selectMenu}
      />
    </span>
  </header>
{/snippet}

{#snippet skeletons()}
  <div class="skeletons" aria-busy="true">
    <LoadingState />
    <div></div>
    <div></div>
    <div></div>
  </div>
{/snippet}

{#snippet plus()}
  <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg>
{/snippet}

{#snippet addScene(variant: "primary" | "secondary")}
  <Button
    label={t(inStory ? "timeline.scene.add" : "timeline.scene.add_here")}
    icon={plus}
    {variant}
    disabled={!writable}
    onclick={() => openScene(null)}
  />
{/snippet}

{#snippet sceneRow(scene: BoardScene, chapter: BoardChapter | null)}
  <SceneRow
    {scene}
    name={chapter && isWritten(scene)
      ? writtenSceneLabel({ ...chapter, number: chapter.chapter_no }, scene)
      : shownName(scene.title)}
    type={board ? sceneTypeName(board, scene.type_code) : ""}
    {writable}
    standalone={!inStory}
    mark={marked.has(scene.scene_id) ? arcMark : ""}
    onopen={chapter && isWritten(scene)
      ? onopen && (() => openRow(chapter, scene))
      : writable
        ? () => openScene(scene)
        : undefined}
    onedit={() => openScene(scene)}
    onarchive={() => askArchive({ kind: "scene", scene })}
    order={orderOf(scene)}
    onarcs={onmemberarcs &&
      (() => openMemberArcs({ scene: scene.scene_id }, shownName(scene.title)))}
    hit={find.hits.get(scene.scene_id)}
    current={find.current === scene.scene_id}
    selected={selection.has(scene.scene_id)}
    onpick={writable
      ? (event: MouseEvent | KeyboardEvent) =>
          selection.take(event, scene.scene_id)
      : undefined}
  />
{/snippet}

{#snippet section(group: BoardGroup)}
  <section data-group={group.kind}>
    {#if group.kind !== "outside" && (inStory || group.kind === "volume")}
      <h2>
        {group.kind === "volume" ? group.title : t("timeline.unallocated")}
      </h2>
    {/if}
    <ul>
      {#each group.chapters as chapter (chapter.chapter_id)}
        <li
          class="chapter"
          class:marked={marked.has(chapter.chapter_id)}
          class:arrived={arrived === chapter.chapter_id}
          data-chapter={chapter.chapter_id}
          tabindex="-1"
        >
          {#if onopen && chapter.doc_id !== null}
            <button
              type="button"
              class="open"
              data-open
              onclick={() => openRow(chapter)}
            >
              <b>{chapterLabel(chapter)}</b>
            </button>
          {:else}
            <b>{chapterLabel(chapter)}</b>
          {/if}
          {#if group.kind === "outside"}
            <small>{t("timeline.outside")}</small>
          {/if}
          {#if chapter.chapter_id === currentChapterId}
            <small>{t("timeline.writing")}</small>
          {/if}
          <span class="end">
            {#if marked.has(chapter.chapter_id)}
              <span class="mark" title={arcMark} data-arc-mark>{arcMark}</span>
            {/if}
            {#if onmemberarcs}
              <MoreButton
                label={t("timeline.chapter.menu", {
                  name: chapterLabel(chapter),
                })}
                items={[{ id: "arcs", label: t("timeline.scene.arcs") }]}
                disabled={!writable}
                onselect={() =>
                  openMemberArcs(
                    { chapter: chapter.chapter_id },
                    chapterLabel(chapter),
                  )}
              />
            {/if}
          </span>
        </li>
        {#each chapter.scenes as scene (scene.scene_id)}
          {@render sceneRow(scene, chapter)}
        {/each}
      {/each}
      {#each group.scenes as scene (scene.scene_id)}
        {@render sceneRow(scene, null)}
      {/each}
    </ul>
    {#if takesScenes(group)}
      <div class="add" data-add-here>
        <Button
          label={t("timeline.scene.create")}
          icon={plus}
          disabled={!writable}
          onclick={() => addTo(group)}
        />
      </div>
    {/if}
  </section>
{/snippet}

{#if dialogKey > 0}
  {#key dialogKey}
    <SceneDialog
      bind:open={sceneOpen}
      scene={editedScene}
      types={board?.scene_types ?? []}
      {busy}
      error={failure}
      newTitle={inStory ? undefined : t("timeline.scene.new_title_here")}
      places={editedScene ? [] : places}
      place={volumeOf(lastPlace) ?? UNALLOCATED}
      onsave={(fields: SceneFields, place: string) =>
        void saveScene(fields, place)}
      onmore={async (fields: SceneFields, place: string) =>
        (await addNew(fields, place)) !== null}
    />
    {#if chosen.length > 0 && board}
      <ScenePlaceDialog
        bind:open={placeOpen}
        title={chosen.length === 1
          ? t("timeline.scene.move_title", { name: shownName(chosen[0].title) })
          : t("timeline.select.move_title", { count: chosen.length })}
        {places}
        place={firstPlace}
        othersAt={othersOf}
        onmove={moveTo}
      />
      <ScenesArcDialog
        bind:open={scenesArcOpen}
        count={chosen.length}
        arcs={sortedArcs(board)}
        {busy}
        error={failure}
        onsave={(arc: TlArc | null, title: string) =>
          void saveScenesArc(arc, title)}
      />
    {/if}
    {#if member && board}
      <MemberArcsDialog
        bind:open={memberArcsOpen}
        {board}
        target={member.target}
        title={t(
          "scene" in member.target
            ? "timeline.arc.members_of_scene"
            : "timeline.arc.members_of",
          { name: member.name },
        )}
        {busy}
        error={failure}
        onsave={(change: MemberArcs) => void saveMemberArcs(change)}
      />
    {/if}
    {#if board}
      <ArcDialog
        bind:open={arcDialogOpen}
        {board}
        arc={editedArc}
        {busy}
        error={failure}
        onsave={(change: ArcChange) => void saveArc(change)}
      />
    {/if}
  {/key}
{/if}
{#if archiving && board}
  <ArchiveDialog
    bind:open={archiveOpen}
    title={archiving.kind === "scene"
      ? t("timeline.archive.scene_title", {
          name: shownName(archiving.scene.title),
        })
      : t("timeline.archive.arc_title", {
          name: shownName(archiving.arc.title),
        })}
    lead={t(
      archiving.kind === "arc"
        ? "timeline.archive.arc_lead"
        : isWritten(archiving.scene)
          ? "timeline.archive.scene_lead_written"
          : "timeline.archive.scene_lead",
    )}
    note={archivingMembers &&
      t("timeline.archive.members", { members: archivingMembers })}
    confirm={t(
      archiving.kind === "scene"
        ? "timeline.archive.scene_confirm"
        : "timeline.archive.arc_confirm",
    )}
    {busy}
    error={failure}
    onconfirm={() => void confirmArchive()}
  />
{/if}

<style>
  .page {
    display: flex;
    align-items: flex-start;
    min-inline-size: 0;
  }

  /* `.tlm`: lề 20 × 28 px, theo thang khoảng cách. */
  .main {
    box-sizing: border-box;
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-3);
    min-inline-size: 0;
    padding: var(--space-5);
  }

  /* Cùng khung với `ViewStateNotice`, vốn chưa có câu cho tính năng tắt. */
  .notice {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid
      color-mix(in srgb, var(--color-warm) 28%, transparent);
    border-radius: var(--radius-control);
    background: color-mix(in srgb, var(--color-warm) 10%, var(--color-paper));
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  header {
    display: flex;
    align-items: flex-end;
    gap: var(--space-3);
  }

  .heading {
    flex: 1;
    min-inline-size: 0;
  }

  .crumb,
  h1,
  h2 {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .empty {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .crumb,
  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  /* `.tlh .h1`: 28 px, gấp đôi cỡ chữ thường. */
  h1 {
    font-family: var(--font-writing);
    font-size: calc(var(--font-size-body) * 2);
    font-weight: var(--font-weight-medium);
    line-height: 1.2;
  }

  h2 {
    margin-block-end: var(--space-2);
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-1) + var(--space-1) / 2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .chapter {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-1) var(--space-3);
    border-inline-start: var(--focus-ring-width) solid transparent;
    border-radius: var(--radius-control);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  /* Dòng tới bằng bàn phím không nằm dưới ô tìm dính ở đầu hay thanh chọn dính ở chân. */
  .main :global(li) {
    scroll-margin-block: calc(var(--control-height) * 2);
  }

  .add {
    margin-block-start: var(--space-2);
  }

  .chapter b {
    font-weight: var(--font-weight-medium);
  }

  /* Chữ vẫn trông như tên Chương; gạch chân cho biết bấm được. */
  .open {
    min-inline-size: 0;
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    overflow-wrap: anywhere;
    text-align: start;
    cursor: pointer;
  }

  .open:hover {
    text-decoration: underline;
  }

  .open:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .chapter.arrived {
    background: var(--color-selected);
  }

  .chapter:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .chapter.marked {
    border-inline-start-color: var(--color-accent);
    background: var(--color-selected);
  }

  .chapter small {
    flex: none;
  }

  .end {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    max-inline-size: 50%;
    min-inline-size: 0;
    margin-inline-start: auto;
  }

  /* Tên Arc dài không làm dòng Chương cao thêm: cắt một dòng, tên đủ ở chú giải và ở cột Arc (HD-178). */
  .mark {
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--color-accent);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
  }

  /* Nút và bản đồ của `ChapterMap`, cách nhau như các khối khác của cột. */
  .map-place {
    block-size: calc(
      var(--control-height) + var(--space-1) + var(--space-3) +
        var(--map-height)
    );
  }

  /* `.skel`: ba hàng chờ 44 px. */
  .skeletons {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .skeletons > div:empty {
    block-size: calc(var(--space-6) + var(--space-3));
    border-radius: var(--radius-control);
    background: var(--color-selected);
  }

  /* Chế độ tương phản của Windows bỏ màu tự đặt: viền trong suốt thành vạch đen, nền thành trống (HD-522). */
  @media (forced-colors: active) {
    .chapter {
      border-inline-start-color: Canvas;
    }

    .chapter.marked,
    .chapter.arrived {
      border-inline-start-color: Highlight;
    }

    .skeletons > div:empty {
      border: var(--border-width) solid CanvasText;
    }
  }
</style>
