<script lang="ts">
  import { onMount, tick } from "svelte";
  import type { FeatureViewProps } from "../../shell/registry";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import { paintPart } from "../../shell/first-paint.svelte";
  import { remembered } from "../../shell/session-memory";
  import { showToast } from "../../shell/toast";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import type { TlTimelineAllListRes } from "../../types/gen/TlTimelineAllListRes";
  import { LAST_SCENES, lastEvents, type LastScene } from "./last-scenes";
  import type { TimelineItem, TimelineWrite } from "./scenes";
  import TimelineList from "./TimelineList.svelte";

  let { params }: FeatureViewProps = $props();
  const app = appCommands();
  // Đã xem trong phiên thì hiện ngay bản lần trước rồi đọc lại ngầm (phiếu P-E79).
  const memory = remembered<TlTimelineAllListRes>(app, "scene-forms.timelines");
  let data = $state.raw(memory.data);
  const settle = paintPart(memory.data !== null);
  let reading = 0;
  let error = $state.raw<unknown>();
  const stories = $derived(
    data?.stories.map((s) => ({
      ...s,
      title: s.title || t("library.story.untitled"),
    })) ?? [],
  );
  const timelines = $derived(
    data?.timelines.map((r) => ({ ...r, count: r.scene_count })) ?? [],
  );
  function openTimeline(timeline: string): void {
    const query = new URLSearchParams({ timeline });
    globalThis.location.hash = `#/p/timeline?${query.toString()}`;
  }

  async function readScenes({
    timeline_id,
  }: TimelineItem): Promise<readonly LastScene[]> {
    const row = data?.timelines.find((r) => r.timeline_id === timeline_id);
    if (!row) return [];
    const { context_id, story_id } = row;
    if (story_id === null)
      return lastEvents(await app.tlViewGet({ context_id, timeline_id }));
    const { scenes } = await app.tlLastScenes({
      context_id,
      story_id,
      limit: LAST_SCENES,
    });
    return scenes;
  }

  // Lượt đọc sau thắng: kết quả về muộn của lượt cũ không đè danh sách vừa có thêm Timeline.
  async function read(): Promise<void> {
    const turn = ++reading;
    const value = await app.tlTimelineAllList({});
    settle(() => {
      if (turn === reading) data = memory.data = value;
    });
  }
  function load() {
    error = undefined;
    read().catch((e: unknown) => settle(() => (error = e)));
  }
  onMount(load);

  // «Thử lại» mất cùng câu báo khi đọc lại: đưa focus về tiêu đề (phiếu P-F27, HD-174).
  let list = $state<{ focusTitle: () => void }>();
  let retried = false;
  function retry() {
    retried = true;
    load();
  }
  $effect(() => {
    if (!data || error || !retried) return;
    retried = false;
    void tick().then(() => list?.focusTitle());
  });

  async function create(
    name: string,
    storyId: string | null,
    pending: TimelineWrite,
  ) {
    const context_id =
      storyId === null
        ? data?.library_context_id
        : stories.find((s) => s.story_id === storyId)?.context_id;
    if (!context_id) throw new Error("Missing Timeline context");
    const { timeline, own } = await pending.save(name, {
      first: async (op_id, name) => {
        const { timeline } = await app.tlTimelineCreate({
          op_id,
          context_id,
          name,
        });
        return { timeline, own: timeline.timeline_id === op_id };
      },
      amend: async (op_id, name, { result }) => {
        const { timeline, own } = result;
        // Timeline của Truyện đã có từ trước thì giữ tên của nó.
        if (!own) return result;
        const { timeline_id } = timeline;
        await app.tlTimelineRename({ op_id, context_id, timeline_id, name });
        return { timeline: { ...timeline, name }, own };
      },
    });
    showToast({
      message: own
        ? t("scene_forms.toast.timeline", { name: timeline.name })
        : t("scene_forms.timelines.new.has_timeline"),
    });
    // Timeline đã tạo xong: lượt đọc lại lỗi thì danh sách báo lỗi kèm Thử lại, không mời Tạo lần nữa.
    try {
      await read();
      return timeline.timeline_id;
    } catch (e) {
      data = memory.data = null;
      error = e;
    }
  }
</script>

<!-- Đọc lại ngầm mà lỗi thì danh sách đang hiện ở lại, lỗi đứng trên nó. -->
{#if data && error !== undefined}
  <ErrorState {error} onretry={retry} />
{/if}
{#key params}
  <TimelineList
    bind:this={list}
    view={`timelines:${app.vaultFolder() ?? ""}`}
    {stories}
    {timelines}
    situation={!data ? "loading" : app.readOnly() ? "read_only" : "normal"}
    error={data ? undefined : error}
    onretry={retry}
    independentEnabled={!!data?.enabled && !!data.library_context_id}
    onopentimeline={openTimeline}
    oncreate={create}
    readscenes={readScenes}
  />
{/key}
