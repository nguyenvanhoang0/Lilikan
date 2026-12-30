<script lang="ts">
  import { onMount } from "svelte";
  import type { FeatureViewProps } from "../../shell/registry";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { TlTimelineAllListRes } from "../../types/gen/TlTimelineAllListRes";
  import type { OpId } from "../../types/gen/OpId";
  import { lastScenes, type LastScene } from "./last-scenes";
  import type { TimelineItem } from "./scenes";
  import TimelineList from "./TimelineList.svelte";

  let { params }: FeatureViewProps = $props();
  const app = appCommands();
  let data = $state.raw<TlTimelineAllListRes>();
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
    if (!row || row.story_id === null) return [];
    const [view, narrative] = await Promise.all([
      app.tlViewGet({ context_id: row.context_id, timeline_id }),
      app.tlNarrativeList({ story_id: row.story_id }),
    ]);
    return lastScenes(view, narrative);
  }

  function load() {
    error = undefined;
    void app
      .tlTimelineAllList({})
      .then((value) => (data = value))
      .catch((e: unknown) => (error = e));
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
      data = await app.tlTimelineAllList({});
      return timeline.timeline_id;
    } catch (e) {
      error = e;
    }
  }
</script>

{#key params}
  <TimelineList
    view={`timelines:${app.vaultFolder() ?? ""}`}
    {stories}
    {timelines}
    situation={!data ? "loading" : app.readOnly() ? "read_only" : "normal"}
    {error}
    onretry={load}
    independentEnabled={!!data?.enabled && !!data.library_context_id}
    onopentimeline={openTimeline}
    oncreate={create}
    readscenes={readScenes}
  />
{/key}
