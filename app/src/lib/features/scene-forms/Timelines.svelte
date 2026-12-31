<script lang="ts">
  import { onMount } from "svelte";
  import type { FeatureViewProps } from "../../shell/registry";
  import Button from "../../ui/basic/Button.svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import { remembered } from "../../shell/session-memory";
  import { showToast } from "../../shell/toast";
  import type { TlTimelineAllListRes } from "../../types/gen/TlTimelineAllListRes";
  import type { OpId } from "../../types/gen/OpId";
  import TimelineList from "./TimelineList.svelte";

  let { params }: FeatureViewProps = $props();
  const app = appCommands();
  // Đã xem trong phiên thì hiện ngay bản lần trước rồi đọc lại ngầm (phiếu P-E79).
  const memory = remembered<TlTimelineAllListRes>(app, "scene-forms.timelines");
  let data = $state.raw(memory.data);
  let reading = 0;
  let error = $state("");
  const stories = $derived(
    data?.stories.map((s) => ({
      ...s,
      title: s.title || t("library.story.untitled"),
    })) ?? [],
  );
  const timelines = $derived(
    data?.timelines.map((r) => ({ ...r, count: r.scene_count })) ?? [],
  );
  const errorText = (e: unknown) =>
    t(isAppError(e) ? "loi." + e.code : "loi.internal.bug");
  function openTimeline(timeline: string): boolean {
    const query = new URLSearchParams({ timeline });
    globalThis.location.hash = `#/p/timeline?${query.toString()}`;
    return true;
  }
  // Lượt đọc sau thắng: kết quả về muộn của lượt cũ không đè danh sách vừa có thêm Timeline.
  async function read(): Promise<void> {
    const turn = ++reading;
    const value = await app.tlTimelineAllList({});
    if (turn === reading) data = memory.data = value;
  }
  function load() {
    error = "";
    read().catch((e: unknown) => (error = errorText(e)));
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
      error = errorText(e);
    }
  }
</script>

{#if error}
  <p role="alert">{error}</p>
  <Button label={t("ui.basic.error_state.retry")} onclick={load} />
{/if}
{#if data || !error}
  {#key params}
    <TimelineList
      {stories}
      {timelines}
      situation={!data ? "loading" : app.readOnly() ? "read_only" : "normal"}
      independentEnabled={!!data?.enabled && !!data.library_context_id}
      onopentimeline={openTimeline}
      oncreate={create}
    />
  {/key}
{/if}
