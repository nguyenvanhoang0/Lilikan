<script lang="ts">
  import { onMount } from "svelte";
  import type { FeatureViewProps } from "../../shell/registry";
  import Button from "../../ui/basic/Button.svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { TlTimelineAllListRes } from "../../types/gen/TlTimelineAllListRes";
  import type { OpId } from "../../types/gen/OpId";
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
  function load() {
    error = "";
    void app
      .tlTimelineAllList({})
      .then((value) => (data = value))
      .catch((e: unknown) => {
        error = t(isAppError(e) ? "loi." + e.code : "loi.internal.bug");
      });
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
    data = await app.tlTimelineAllList({});
    showToast({
      message:
        timeline.timeline_id === op_id
          ? t("scene_forms.toast.timeline", { name: timeline.name })
          : t("scene_forms.timelines.new.has_timeline"),
    });
    return timeline.timeline_id;
  }
</script>

{#if error}
  <p role="alert">{error}</p>
  <Button label={t("ui.basic.error_state.retry")} onclick={load} />
{:else}
  {#key params}
    <TimelineList
      {stories}
      {timelines}
      situation={!data ? "loading" : app.readOnly() ? "read_only" : "normal"}
      independentEnabled={!!data?.enabled && !!data.library_context_id}
      onopentimeline={() => false}
      oncreate={create}
    />
  {/key}
{/if}
