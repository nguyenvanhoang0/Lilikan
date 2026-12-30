<!-- Tab Timeline (phiếu P-B70; A25 mục 1): danh sách theo thứ tự kể, Bản đồ Chương thu sẵn và cột Arc. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { pageScroller } from "../../shell/scroll-pane";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { TlArc } from "../../types/gen/TlArc";
  import type { TlNarrativeScene } from "../../types/gen/TlNarrativeScene";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import ArcColumn from "./ArcColumn.svelte";
  import ArcDialog from "./ArcDialog.svelte";
  import ArchiveDialog from "./ArchiveDialog.svelte";
  import ChapterMap from "./ChapterMap.svelte";
  import { chapterLabel, errorText, matchesQuery, shownName } from "./labels";
  import { writtenSceneLabel } from "../../text/scene-label";
  import MoreButton from "./MoreButton.svelte";
  import SceneDialog from "./SceneDialog.svelte";
  import SceneRow from "./SceneRow.svelte";
  import {
    arcMembers,
    arcsInScope,
    boardGroups,
    canWrite,
    hasScenes,
    isWritten,
    type ArcChange,
    type Board,
    type BoardChapter,
    type BoardGroup,
    type BoardScene,
    type SceneFields,
    type TabPlace,
  } from "./timeline";

  interface Props {
    // null khi không có Timeline mang ID đang mở.
    board: Board | null;
    situation: ViewState;
    // Chương đang viết, để Bản đồ Chương chỉ chỗ.
    currentChapterId?: string;
    // Các hàm ghi có thể chờ lõi: hộp ở lại tới khi xong, ném lỗi thì hộp hiện câu của lỗi đó. Hàm chỉ xong khi
    // `board` đã đọc lại, để focus đưa được tới dòng mới.
    // Trả về ID của cảnh vừa thêm.
    onaddscene: (fields: SceneFields) => string | Promise<string>;
    // `before` là ba trường trước khi sửa.
    onsavescene: (
      sceneId: string,
      fields: SceneFields,
      before: SceneFields,
    ) => void | Promise<void>;
    onarchivescene: (sceneId: string, name: string) => void | Promise<void>;
    // Trả về ID của Arc vừa lưu.
    onsavearc: (change: ArcChange) => string | Promise<string>;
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
    // Có thì hiện nút «Công cụ và kiểm tra» khi Timeline tắt.
    onopentools?: () => void;
  }

  let {
    board,
    situation,
    currentChapterId,
    onaddscene,
    onsavescene,
    onarchivescene,
    onsavearc,
    onarchivearc,
    onopen,
    place = null,
    onabandon,
    readableWhenOff = false,
    onopentools,
  }: Props = $props();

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
  let archiving = $state<Archiving | null>(null);

  let busy = $state(false);
  let failure = $state("");

  const covered = $derived(situation === "off" && !readableWhenOff);
  const writable = $derived(canWrite(situation));
  const loading = $derived(situation === "loading");
  const inStory = $derived(board?.timeline.kind === "story");
  const groups = $derived(board ? boardGroups(board) : []);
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

  // Đóng hộp mà câu lỗi còn đó là tác giả bỏ lượt ghi ấy.
  $effect(() => {
    if (sceneOpen || arcDialogOpen || archiveOpen || !failure) return;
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

  function closeArcs(): void {
    arcOpen = false;
    root?.querySelector<HTMLElement>("[data-timeline-menu] button")?.focus();
  }

  // Chương vừa tới từ Bản đồ Chương được tô nền tới lần bấm hay cuộn kế (HD-173).
  let arrived = $state<string | null>(null);
  let arrivedTop = 0;

  function goToChapter(chapterId: string): void {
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

  // Tên cảnh cũng là nút, nên nút ⋯ phải tìm theo loại.
  const sceneMenu = (row: Element | null | undefined) =>
    row?.querySelector<HTMLElement>('button[aria-haspopup="menu"]');

  function openScene(scene: BoardScene | null): void {
    editedScene = scene;
    dialogKey += 1;
    sceneOpen = true;
  }

  async function saveScene(fields: SceneFields): Promise<void> {
    const scene = editedScene;
    if (!scene) {
      const added = await attempt(() => onaddscene(fields));
      if (!added) return;
      sceneOpen = false;
      void focusAfterClose(() => sceneMenu(find("data-scene", added.value)));
      return;
    }
    const same =
      fields.title === scene.title &&
      fields.summary === scene.summary &&
      fields.type_code === scene.type_code;
    if (
      same ||
      (await attempt(() => onsavescene(scene.scene_id, fields, scene)))
    )
      sceneOpen = false;
  }

  function openArc(arc: TlArc | null): void {
    editedArc = arc;
    dialogKey += 1;
    arcDialogOpen = true;
  }

  async function saveArc(change: ArcChange): Promise<void> {
    const same =
      editedArc?.title === change.title &&
      change.add.length + change.remove.length === 0;
    const saved = same ? null : await attempt(() => onsavearc(change));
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
          ? sceneMenu(next)
          : next.querySelector("button")
        : root?.querySelector<HTMLElement>(
            target.kind === "scene"
              ? "[data-add-scene] button"
              : "[data-add-arc] button",
          ),
    );
  }

  function askArchive(target: Archiving): void {
    archiving = target;
    archiveOpen = true;
  }
</script>

<div class="page" bind:this={root}>
  <div class="main" data-timeline-main>
    {#if !board && loading}
      <LoadingState />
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
      <header>
        <div class="heading">
          <p class="crumb" data-timeline-place>
            {inStory
              ? t("timeline.crumb", { story: board.timeline.name })
              : t("timeline.standalone")}
          </p>
          <h1>{inStory ? t("timeline.title") : board.timeline.name}</h1>
        </div>
        <span data-add-scene>{@render addScene("secondary")}</span>
        <span data-timeline-menu>
          <MoreButton
            label={t("timeline.menu.label")}
            items={menuItems}
            onselect={selectMenu}
          />
        </span>
      </header>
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
          onpick={goToChapter}
        />
      {/if}
      {#if loading}
        <div class="skeletons" aria-busy="true">
          <LoadingState />
          <div></div>
          <div></div>
          <div></div>
        </div>
      {:else}
        {#if !hasScenes(board)}
          <EmptyState
            title={t("timeline.empty.title")}
            description={t("timeline.empty.hint")}
          >
            {#snippet actions()}{@render addScene("primary")}{/snippet}
          </EmptyState>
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
      {writable}
      onscope={(id: string | null) => (volumeId = id)}
      onselect={(id: string) =>
        (selectedArc = currentArc?.arc_id === id ? null : id)}
      oncreate={() => openArc(null)}
      onedit={openArc}
      onarchive={(arc: TlArc) => askArchive({ kind: "arc", arc })}
      onclose={closeArcs}
    />
  {/if}
</div>

{#snippet plus()}
  <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg>
{/snippet}

{#snippet addScene(variant: "primary" | "secondary")}
  <Button
    label={t("timeline.scene.add")}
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
    {writable}
    mark={marked.has(scene.scene_id) ? arcMark : ""}
    onopen={chapter && isWritten(scene)
      ? onopen && (() => openRow(chapter, scene))
      : writable
        ? () => openScene(scene)
        : undefined}
    onedit={() => openScene(scene)}
    onarchive={() => askArchive({ kind: "scene", scene })}
  />
{/snippet}

{#snippet section(group: BoardGroup)}
  <section data-group={group.kind}>
    {#if group.kind !== "outside"}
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
          {#if marked.has(chapter.chapter_id)}
            <span class="mark" data-arc-mark>{arcMark}</span>
          {/if}
        </li>
        {#each chapter.scenes as scene (scene.scene_id)}
          {@render sceneRow(scene, chapter)}
        {/each}
      {/each}
      {#each group.scenes as scene (scene.scene_id)}
        {@render sceneRow(scene, null)}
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
      onsave={(fields: SceneFields) => void saveScene(fields)}
    />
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
      archiving.kind === "scene"
        ? "timeline.archive.scene_lead"
        : "timeline.archive.arc_lead",
    )}
    chapterCount={archiving.kind === "arc" && inStory
      ? arcMembers(board, archiving.arc.arc_id).chapters.length
      : null}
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
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-1) var(--space-3);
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

  .mark {
    margin-inline-start: auto;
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

  /* `.skel`: ba hàng chờ 44 px. */
  .skeletons {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .skeletons > div:empty {
    block-size: calc(var(--space-6) + var(--space-3));
    border-radius: var(--radius-control);
    background: var(--color-chrome);
  }
</style>
