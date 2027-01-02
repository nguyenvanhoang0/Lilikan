<!-- Tab Timeline (phiếu P-B70; A25 mục 1): danh sách theo thứ tự kể, Bản đồ Chương thu sẵn và cột Arc. -->
<script lang="ts">
  import { tick, untrack, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import { pageScroller } from "../../shell/scroll-pane";
  import type { ViewState } from "../../shell/view-state";
  import type { ToolOff } from "../../shell/tool-off";
  import ToolOffNotice from "../../shell/ToolOffNotice.svelte";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { TlArc } from "../../types/gen/TlArc";
  import type { TlArcTarget } from "../../types/gen/TlArcTarget";
  import type { TlNarrativeScene } from "../../types/gen/TlNarrativeScene";
  import type { TlScenePosition } from "../../types/gen/TlScenePosition";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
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
  import ScenePlaceDialog from "./ScenePlaceDialog.svelte";
  import SceneRow from "./SceneRow.svelte";
  import {
    arcMembers,
    arcsInScope,
    boardGroups,
    canWrite,
    edgeOf,
    groupsOf,
    hasScenes,
    isWritten,
    placeOfScene,
    scenesOfType,
    stepPosition,
    type ArcChange,
    type Board,
    type BoardChapter,
    type BoardGroup,
    type BoardScene,
    type MemberArcs,
    type SceneFields,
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
    // Dời cảnh dự kiến (phiếu P-F27): `board` đổi ngay, nơi dùng tự gửi lõi và báo kết quả. Thiếu thì không có mục dời.
    onmovescene?: (sceneId: string, name: string, to: TlScenePosition) => void;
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
    // Tác giả bỏ hộp sau một lượt ghi lỗi.
    onabandon?: () => void;
    // Timeline tắt vẫn xem được, chỉ mờ lệnh ghi (phiếu P-E19); thiếu thì che cả bảng.
    readableWhenOff?: boolean;
    // Timeline tắt ở đâu, khi `situation` là "off".
    off?: ToolOff;
    // Chỉ bật ở vài Quyển: Arc thuộc cả Truyện nên còn mờ (phiếu P-F62).
    arcsOff?: boolean;
    // Quyển đang tắt Timeline thì chỉ xem; `null` là nơi không thuộc Quyển nào.
    lockedPlaces?: ReadonlySet<string | null>;
    // Mở Bộ công cụ của Truyện.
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
    onmovescene,
    onmemberarcs,
    onsavearc,
    onarchivearc,
    onopen,
    place = null,
    onabandon,
    readableWhenOff = false,
    off = { module: "m04_tl", story: null },
    arcsOff = false,
    lockedPlaces = new Set(),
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
  // Cảnh của hộp «Chuyển tới…».
  let chosen = $state<BoardScene | null>(null);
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
  const canWriteIn = (volume: string | null): boolean =>
    writable && !lockedPlaces.has(volume);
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
  // Chỉ lọc khi cột Arc đang mở, như tô theo Arc: ô lọc nằm ở đó.
  const typed = $derived(
    board && arcOpen && sceneType !== ""
      ? scenesOfType(board, sceneType)
      : null,
  );
  // Các dòng còn hiện khi đang lọc; null là hiện hết.
  const kept = $derived(
    typed && filtering
      ? typed.intersection(marked)
      : filtering
        ? marked
        : typed,
  );
  const groups = $derived.by(() => {
    const all = board ? boardGroups(board) : [];
    return kept ? groupsOf(all, kept) : all;
  });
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
  // Nơi nhận được cảnh: bỏ Quyển đang tắt Timeline.
  const openPlaces = $derived(
    places.filter(
      ({ value }) => !lockedPlaces.has(value === UNALLOCATED ? null : value),
    ),
  );
  const addable = $derived(
    writable &&
      (places.length > 0 ? openPlaces.length > 0 : !lockedPlaces.has(null)),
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
    ...(onopentools
      ? [
          {
            id: "tools",
            label: t("timeline.menu.tools"),
            separatorBefore: true,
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

  // Đóng hộp mà câu lỗi còn đó là tác giả bỏ lượt ghi ấy.
  $effect(() => {
    if (sceneOpen || arcDialogOpen || archiveOpen || memberArcsOpen || !failure)
      return;
    failure = "";
    onabandon?.();
  });

  function find(name: string, id: string): HTMLElement | null {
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
      const element = target();
      element?.scrollIntoView({ block: "nearest" });
      element?.focus({ preventScroll: true });
    });
  }

  function selectMenu(id: string): void {
    if (id === "map") mapOpen = !mapOpen;
    else if (id === "tools") onopentools?.();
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

  // Chương vừa tới từ Bản đồ Chương được tô nền tới lần bấm hay cuộn kế (HD-173).
  let arrived = $state<string | null>(null);
  let arrivedTop = 0;

  async function goToChapter(chapterId: string): Promise<void> {
    // Chương đang bị lọc mất: bỏ lọc để tới được.
    if (kept && !find("data-chapter", chapterId)) {
      showAll();
      await tick();
    }
    const row = find("data-chapter", chapterId);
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
    find("data-scene", id) ?? find("data-chapter", id);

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
  async function move(scene: BoardScene, to: TlScenePosition): Promise<void> {
    onmovescene?.(scene.scene_id, scene.title, to);
    await tick();
    const row = find("data-scene", scene.scene_id);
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
    return to && canWriteIn(to.volume_id)
      ? () => void move(scene, to)
      : undefined;
  };

  function orderOf(scene: BoardScene) {
    if (!onmovescene || isWritten(scene)) return undefined;
    return {
      up: stepOf(scene, -1),
      down: stepOf(scene, 1),
      move: !inStory
        ? null
        : places.length > 0
          ? () => {
              choose(scene);
              placeOpen = true;
            }
          : undefined,
    };
  }

  function choose(scene: BoardScene): void {
    chosen = scene;
    dialogKey += 1;
  }

  // Các nơi khác nơi cảnh đang đứng.
  const otherPlaces = $derived.by(() => {
    const here = board && chosen && placeOfScene(board, chosen.scene_id);
    return openPlaces.filter(
      ({ value }) => !here || value !== (here.volume_id ?? UNALLOCATED),
    );
  });

  function moveTo(place: string, edge: "start" | "end"): void {
    const scene = chosen;
    if (!scene || !board) return;
    lastPlace = place;
    onmovescene?.(
      scene.scene_id,
      scene.title,
      edgeOf(board, volumeOf(place), edge),
    );
    void focusAfterClose(() => rowMenu(find("data-scene", scene.scene_id)));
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
        (kind === "title" ? null : rowMenu(find(`data-${kind}`, id))) ??
        (kind === "scene" || kind === "arc"
          ? root.querySelector<HTMLElement>(`[data-add-${kind}] button`)
          : null) ??
        root.querySelector<HTMLElement>("[data-timeline-title]")
      );
    });
  }

  async function saveScene(fields: SceneFields, place: string): Promise<void> {
    const scene = editedScene;
    if (!scene) {
      const added = await attempt(() => onaddscene(fields, volumeOf(place)));
      if (!added) return;
      lastPlace = place;
      // Cảnh mới chưa thuộc Arc nào nên đang bị lọc mất.
      onlyArc = false;
      if (fields.type_code !== sceneType) sceneType = "";
      sceneOpen = false;
      void focusAfterClose(() => rowMenu(find("data-scene", added.value)));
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
    selectedArc = id;
    // Arc vừa lưu luôn còn trong cột: bỏ phạm vi Quyển hay chữ đang tìm nếu chúng làm nó khuất.
    if (!scopedArcs.some(({ arc_id }) => arc_id === id)) volumeId = null;
    if (!matchesQuery(change.title, arcQuery)) arcQuery = "";
    // Tên mới có thể làm dòng cũ mất trước khi hộp đóng, cùng nút đã mở hộp: tìm lại nút ở dòng mới.
    const opener = editedArc ? 'button[aria-haspopup="menu"]' : "button";
    void focusAfterClose(() =>
      find("data-arc", id)?.querySelector<HTMLElement>(opener),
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
      <ToolOffNotice {off} note={t("shell.tool_off.data_kept")} />
    {:else}
      {@render toolbar(board)}
      <ViewStateNotice state={situation} />
      {#if situation === "off"}
        <ToolOffNotice {off} note={t("shell.tool_off.data_kept")} />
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
        {#if !hasScenes(board) && situation !== "off"}
          <EmptyState
            title={t("timeline.empty.title")}
            description={t(
              inStory ? "timeline.empty.hint" : "timeline.empty.hint_here",
            )}
          >
            {#snippet actions()}{@render addScene("primary")}{/snippet}
          </EmptyState>
        {/if}
        {#if typed && groups.length === 0 && hasScenes(board)}
          <p class="empty" role="status">
            {t("timeline.scene.type_no_match")}
          </p>
        {/if}
        {#each groups as group (group.key)}
          {@render section(group)}
        {/each}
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
      writable={writable && !arcsOff}
      off={arcsOff && situation !== "off"}
      only={onlyArc}
      ononly={(on: boolean) => (onlyArc = on)}
      type={sceneType}
      ontype={(code: string) => (sceneType = code)}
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
    {#if situation !== "off"}
      <span data-add-scene>{@render addScene("secondary")}</span>
    {/if}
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
    disabled={!addable}
    onclick={() => openScene(null)}
  />
{/snippet}

{#snippet sceneRow(
  scene: BoardScene,
  chapter: BoardChapter | null,
  writable: boolean,
)}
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
    {arcsOff}
  />
{/snippet}

{#snippet section(group: BoardGroup)}
  <section data-group={group.kind}>
    {#if group.kind !== "outside" && (inStory || group.kind === "volume")}
      <h2>
        {group.kind === "volume" ? group.title : t("timeline.unallocated")}
      </h2>
      {#if situation !== "off" && lockedPlaces.has(group.volume_id)}
        <p class="locked" data-group-off>
          {t(
            group.volume_id === null
              ? "timeline.off.outside"
              : "timeline.off.volume",
          )}
        </p>
      {/if}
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
                disabled={!writable || arcsOff}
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
          {@render sceneRow(scene, chapter, canWriteIn(group.volume_id))}
        {/each}
      {/each}
      {#each group.scenes as scene (scene.scene_id)}
        {@render sceneRow(scene, null, canWriteIn(group.volume_id))}
      {/each}
    </ul>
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
      places={editedScene ? [] : openPlaces}
      place={(
        openPlaces.find(({ value }) => value === lastPlace) ?? openPlaces[0]
      )?.value ?? UNALLOCATED}
      onsave={(fields: SceneFields, place: string) =>
        void saveScene(fields, place)}
    />
    {#if chosen && board}
      <ScenePlaceDialog
        bind:open={placeOpen}
        name={shownName(chosen.title)}
        places={otherPlaces}
        onmove={moveTo}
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

  .locked {
    margin: 0;
    color: var(--color-text-muted);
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
</style>
