<script lang="ts">
  import { onMount } from "svelte";
  import type { FeatureViewProps } from "../../shell/registry";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import { paintPart } from "../../shell/first-paint.svelte";
  import { remembered } from "../../shell/session-memory";
  import { showToast } from "../../shell/toast";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import type { TlTimelineAllListRes } from "../../types/gen/TlTimelineAllListRes";
  import type { OpId } from "../../types/gen/OpId";
  import { lastEvents, lastStoryScenes, type LastScene } from "./last-scenes";
  import type { TimelineItem } from "./scenes";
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
    return row.story_id === null
      ? lastEvents(
          await app.tlViewGet({ context_id: row.context_id, timeline_id }),
        )
      : lastStoryScenes(await app.tlNarrativeList({ story_id: row.story_id }));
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

  async function create(name: string, storyId: string | null, op_id: OpId) {
    const context_id =
      storyId === null
        ? data?.library_context_id
        : stories.find((s) => s.story_id === storyId)?.context_id;
    if (!context_id) throw new Error("Missing Timeline context");
    const { timeline } = await app.tlTimelineCreate({
      op_id,
      context_id,
      name,
    });
    showToast({
      message:
        timeline.timeline_id === op_id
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
  <ErrorState {error} onretry={load} />
{/if}
{#key params}
  <TimelineList
    view={`timelines:${app.vaultFolder() ?? ""}`}
    {stories}
    {timelines}
    situation={!data ? "loading" : app.readOnly() ? "read_only" : "normal"}
    error={data ? undefined : error}
    onretry={load}
    independentEnabled={!!data?.enabled && !!data.library_context_id}
    onopentimeline={openTimeline}
    oncreate={create}
    readscenes={readScenes}
  />
{/key}
