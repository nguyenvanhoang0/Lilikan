<!-- Nối danh sách Timeline với kho mẫu (phiếu P-B71), xem ở `#/p/timelines-sample`. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import { findFeatureView, type FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import { toastUndo } from "./labels";
  import { SAMPLE_STORIES, sampleStore } from "./sample";
  import TimelineList from "./TimelineList.svelte";

  let { params }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const store = $derived(sampleStore(situation));

  // Tab Timeline thuộc P-B70; chưa có thì danh sách tự tô dòng.
  function openTimeline(timelineId: string): boolean {
    if (!findFeatureView("timeline")) return false;
    const query = new URLSearchParams({ timeline: timelineId });
    globalThis.location.hash = `#/p/timeline?${query.toString()}`;
    return true;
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
  timelines={store.timelines}
  stories={SAMPLE_STORIES}
  {situation}
  onopentimeline={openTimeline}
  oncreate={create}
/>
