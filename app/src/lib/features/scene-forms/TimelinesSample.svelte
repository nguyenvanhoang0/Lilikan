<!-- Nối danh sách Timeline với kho mẫu (phiếu P-B71), xem ở `#/p/timelines-sample`. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import { toastUndo } from "./labels";
  import type { LastScene } from "./last-scenes";
  import { SAMPLE_CHAPTERS, SAMPLE_STORIES, sampleStore } from "./sample";
  import type { TimelineItem } from "./scenes";
  import TimelineList from "./TimelineList.svelte";

  let { params }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const store = $derived(sampleStore(situation));

  function openTimeline(timelineId: string): void {
    const query = new URLSearchParams({ timeline: timelineId });
    globalThis.location.hash = `#/p/timeline?${query.toString()}`;
  }

  // Cảnh mẫu chỉ có ở Truyện đầu tiên có Timeline.
  function readScenes({ timeline_id }: TimelineItem): readonly LastScene[] {
    if (timeline_id !== store.timelines[0]?.timeline_id) return [];
    return SAMPLE_CHAPTERS.flatMap(({ chapter_id, chapter_no }) =>
      store.scenes
        .filter((scene) => scene.chapter_id === chapter_id)
        .map(({ scene_id, title }) => ({
          scene_id,
          title,
          number: String(chapter_no),
        })),
    ).slice(-3);
  }

  function create(name: string, storyId: string | null): void {
    const target = store;
    const timeline = target.addTimeline(name, storyId);
    toastUndo(
      t("scene_forms.toast.timeline", { name }),
      "scene_forms.toast.timeline_undone",
      () => target.removeTimeline(timeline.timeline_id),
    );
  }
</script>

<TimelineList
  view={`timelines-sample:${situation}`}
  timelines={store.timelines}
  stories={SAMPLE_STORIES}
  {situation}
  onopentimeline={openTimeline}
  oncreate={create}
  readscenes={readScenes}
/>
