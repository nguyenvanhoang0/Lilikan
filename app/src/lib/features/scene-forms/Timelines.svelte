<script lang="ts">
  import { onMount, tick } from "svelte";
  import type { FeatureViewProps } from "../../shell/registry";
  import Button from "../../ui/basic/Button.svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { TlTimelineAllListRes } from "../../types/gen/TlTimelineAllListRes";
  import type { TimelineWrite } from "./scenes";
  import TimelineList from "./TimelineList.svelte";

  let { params }: FeatureViewProps = $props();
  const app = appCommands();
  let data = $state.raw<TlTimelineAllListRes>();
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
  function load() {
    error = "";
    void app
      .tlTimelineAllList({})
      .then((value) => (data = value))
      .catch((e: unknown) => (error = errorText(e)));
  }
  onMount(load);

  // «Thử lại» mất cùng câu báo khi đọc xong: đưa focus về tiêu đề (phiếu P-F27, HD-174).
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
      data = await app.tlTimelineAllList({});
      return timeline.timeline_id;
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

{#if error}
  <p role="alert">{error}</p>
  <Button label={t("ui.basic.error_state.retry")} onclick={retry} />
{:else}
  {#key params}
    <TimelineList
      bind:this={list}
      {stories}
      {timelines}
      situation={!data ? "loading" : app.readOnly() ? "read_only" : "normal"}
      independentEnabled={!!data?.enabled && !!data.library_context_id}
      onopentimeline={openTimeline}
      oncreate={create}
    />
  {/key}
{/if}
