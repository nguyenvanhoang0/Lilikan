<script lang="ts">
  import { onMount, tick } from "svelte";
  import type { DocId } from "../../types/gen/DocId";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import type { ContextId } from "../../types/gen/ContextId";
  import type { LibChapterListRes } from "../../types/gen/LibChapterListRes";
  import { SvelteSet, SvelteMap } from "svelte/reactivity";
  import { errorMessage, observers, pending, resolveItem } from "./resolve";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { LibStoryGetRes } from "../../types/gen/LibStoryGetRes";
  import type { LibReviewItem } from "../../types/gen/LibReviewItem";
  import { toAppError } from "../../workspace/autosave";
  import { REVIEW_STATES, type ReviewFilter, type ReviewState } from "./queue";
  import { readList, type Selection } from "./live-list";
  import { present, shiftedPropositions, sourceLabel } from "./live-row";
  import QueuePanel from "./QueuePanel.svelte";
  import ReviewRow from "./ReviewRow.svelte";
  import { remembered } from "./queue-state";

  let { storyId }: { storyId: StoryId } = $props();
  const app = appCommands();
  let root = $state<HTMLDivElement>()!;
  let heading = $state<HTMLHeadingElement>()!;
  let story = $state.raw<LibStoryGetRes>();
  let view = $state<Selection>({ state: "open", source: "", page: 1 });
  let list = $state.raw<Awaited<ReturnType<typeof readList>>>();
  let rows = $state.raw<LibReviewItem[]>([]);
  let failed = $state(false);
  let archived = $state(false);
  let problem = $state("");
  let loading = $state(true);
  // Đã ghi mà chưa đọc lại xong: đọc lỗi bao nhiêu lần cũng không được nói «chưa có gì bị đổi».
  let wrote = $state(false);
  let filtering = $state(false);
  let requestedPage: number | undefined;
  let reading = $state(false);
  let generation = 0;
  let active = true;
  const visible = $derived(
    rows.filter(
      (row) =>
        !pending.has(row.item_id) || pending.get(row.item_id) === view.state,
    ),
  );
  const unreachable = new SvelteSet<string>();
  const chapters = new SvelteMap<ContextId, Promise<LibChapterListRes>>();
  let opening = $state<string>();
  const stateChoices = REVIEW_STATES.map((value) => ({
    value,
    label: t(`review_queue.state.${value}`),
  }));
  const sourceChoices = $derived([
    { value: "", label: t("review_queue.source.all") },
    ...(list?.sources ?? []).map((value) => ({
      value,
      label: sourceLabel(value),
    })),
  ]);
  const library = () => app.navigate({ page: "library" });

  onMount(() => {
    view = remembered.get(storyId) ?? view;
    const id = storyId;
    observers.set(id, refresh);
    void load();
    return () => {
      active = false;
      generation++;
      observers.delete(id);
    };
  });
  async function load(
    restart = true,
    page = requestedPage ?? view.page,
    afterWrite = false,
  ) {
    const ticket = ++generation;
    if (afterWrite) wrote = true;
    reading = true;
    failed = false;
    try {
      if (!story) story = await app.libStoryGet({ story_id: storyId });
      if (ticket !== generation) return;
      const next = restart || !list ? await readList(app, storyId, view) : list;
      if (ticket !== generation) return;
      const result = await next.page(page);
      if (ticket !== generation) return;
      list = next;
      rows = result.rows;
      view.page = result.page;
      wrote = false;
      remembered.set(storyId, $state.snapshot(view));
    } catch (error) {
      if (ticket !== generation) return;
      const { code } = toAppError(error);
      if (!story && (code === "notfound.object" || code === "input.invalid"))
        return library();
      archived = code === "notfound.archived";
      problem = t(
        archived
          ? "review_queue.error.archived"
          : code === "db.busy"
            ? "loi.db.busy"
            : "review_queue.error.read",
      );
      failed = true;
    } finally {
      if (ticket === generation) {
        loading = false;
        reading = false;
        filtering = false;
        requestedPage = undefined;
      }
    }
  }
  function filterBy(change: Partial<ReviewFilter>) {
    view = { ...view, ...change, state: change.state || view.state };
    problem = "";
    requestedPage = undefined;
    filtering = true;
    void load();
  }
  async function clearFilter() {
    filterBy({ source: "", state: "open" });
    await tick();
    heading.focus();
  }
  async function focusRow(index: number) {
    await tick();
    if (!active) return;
    const targets = root.querySelectorAll<HTMLElement>("[data-item-id]");
    const target = targets[Math.min(index, targets.length - 1)];
    (
      target?.querySelector<HTMLButtonElement>("button:not(:disabled)") ??
      heading
    ).focus();
  }

  function change(row: LibReviewItem, state: ReviewState) {
    if (pending.has(row.item_id) || app.readOnly()) return;
    const index = visible.indexOf(row);
    problem = "";
    void resolveItem(app, storyId, row.item_id, view.state, state);
    void focusRow(index);
  }

  async function refresh(id: string, state: ReviewState, error?: string) {
    problem =
      error && error !== "notfound.object" ? t(errorMessage(error)) : "";
    if (error === "notfound.archived") {
      archived = true;
      generation++;
      loading = false;
      return;
    }
    if (error && error !== "conflict.stale" && error !== "notfound.object")
      return;
    const index = rows.findIndex((row) => row.item_id === id);
    // Không để hàng vừa ghi ló lại khi lượt đọc có con trỏ còn chờ.
    if (error === "notfound.object" || (!error && state !== view.state))
      rows = rows.filter((row) => row.item_id !== id);
    // Khi đóng thông báo Hoàn tác, Toast trả tiêu điểm về hàng kế bên.
    // Nếu người dùng chuyển đi trong lúc đọc, giữ nguyên lựa chọn mới.
    const before = root.ownerDocument.activeElement;
    await load(true, undefined, !error);
    if (!active) return;
    const focused = root.ownerDocument.activeElement;
    const restored = visible.findIndex((row) => row.item_id === id);
    if (
      focused === root.ownerDocument.body ||
      focused === heading ||
      (restored >= 0 &&
        focused === before &&
        root.contains(focused) &&
        focused?.closest("[data-item-id]"))
    ) {
      await focusRow(restored >= 0 ? restored : Math.max(index, 0));
    }
  }

  async function follow(row: LibReviewItem) {
    if (!story || !row.target_id || opening) return;
    const context_id = row.context_id ?? story.context_id;
    if (row.target_kind === "volume") {
      app.navigate({
        page: "volume",
        storyId,
        volumeId: row.target_id as VolumeId,
      });
      return;
    }
    if (row.target_kind === "prop_proposition") {
      const turn = shiftedPropositions(row).at(0)?.turn_id;
      app.navigate({
        page: "feature",
        id: "propositions",
        params: new URLSearchParams({
          story: storyId,
          proposition: row.target_id,
          ...(turn ? { turn } : {}),
        }),
      });
      return;
    }
    problem = "";
    opening = row.item_id;
    try {
      let doc_id = row.target_id as DocId;
      if (row.target_kind === "chapter") {
        let read = chapters.get(context_id);
        if (!read) {
          read = app.libChapterList({
            story_id: storyId,
            scope: "story",
            context_id,
            volume_id: null,
          });
          chapters.set(context_id, read);
        }
        const result = await read;
        if (!active) return;
        const doc = result.chapters.find(
          (c) => c.chapter_id === row.target_id,
        )?.doc_id;
        if (!doc) {
          unreachable.add(row.item_id);
          problem = t("review_queue.error.chapter");
          await focusRow(visible.indexOf(row));
          return;
        }
        doc_id = doc;
      }
      app.navigate({ page: "studio", target: { context_id, doc_id } });
    } catch {
      chapters.delete(context_id);
      problem = t("review_queue.error.open");
    } finally {
      opening = undefined;
    }
  }
</script>

<QueuePanel
  story={story?.story.title || t("library.story.untitled")}
  bind:root
  bind:heading
  situation={loading ? "loading" : app.readOnly() ? "read_only" : "normal"}
  showHidden={!!list?.hiddenCount}
  hiddenCount={list?.hiddenCount ?? 0}
  {view}
  {sourceChoices}
  {stateChoices}
  {filterBy}
  {clearFilter}
  openPage={(n: number) => {
    if (!reading) {
      requestedPage = n;
      void load(false, n);
    }
  }}
  onlibrary={library}
  retry={() => {
    heading.focus();
    problem = "";
    requestedPage = undefined;
    filtering = true;
    void load();
  }}
  page={view.page}
  pages={list?.pages ?? 1}
  total={list?.total ?? 0}
  refreshing={filtering ||
    (!visible.length &&
      !!list?.total &&
      (reading || rows.some((row) => pending.has(row.item_id))))}
  hasRows={visible.length > 0}
  {problem}
  {failed}
  unchanged={!wrote}
  {archived}
>
  {#each visible as row (row.item_id)}
    <ReviewRow
      live
      pending={pending.has(row.item_id) || opening === row.item_id}
      item={present(row, view.state, unreachable.has(row.item_id))}
      current={false}
      readOnly={app.readOnly()}
      onfollow={() => void follow(row)}
      oncommand={(command) =>
        void change(
          row,
          command === "dismiss"
            ? "dismissed"
            : command === "close"
              ? "done"
              : "open",
        )}
    />
  {/each}
</QueuePanel>
