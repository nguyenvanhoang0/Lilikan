<!-- Nối cột Timeline với kho mẫu (phiếu P-B71), xem ở `#/p/scene-panel` và ở ray công cụ của `#/p/tool-rail`. Ở đây
     không có bản văn đi kèm nên bấm cảnh chỉ đổi trạng thái của cột; xem tô đoạn ở `#/p/scene-from-text`. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import { toastUndo } from "./labels";
  import {
    OPEN_CHAPTER,
    SAMPLE_CHAPTERS,
    samplePlace,
    sampleStore,
  } from "./sample";
  import ScenePanel from "./ScenePanel.svelte";
  import { neighbourChapter, type SceneItem } from "./scenes";

  let { params }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const store = $derived(sampleStore(situation));
  let chapter = $state.raw(OPEN_CHAPTER);
  let picked = $state<string | null>(null);

  const place = $derived(samplePlace(params, situation, chapter));
  const neighbour = (step: -1 | 1) =>
    neighbourChapter(SAMPLE_CHAPTERS, chapter.chapter_id, step);

  function addPlan(name: string): void {
    const target = store;
    const scene = target.addScene(
      name,
      place.kind === "chapter" ? place.chapter.chapter_id : null,
      null,
    );
    toastUndo(
      t("scene_forms.toast.planned"),
      "scene_forms.toast.planned_undone",
      () => target.removeScene(scene.scene_id),
    );
  }
</script>

<ScenePanel
  {place}
  scenes={store.scenes}
  {situation}
  {picked}
  hasPrevious={neighbour(-1) !== undefined}
  hasNext={neighbour(1) !== undefined}
  onstep={(step: -1 | 1) => {
    chapter = neighbour(step) ?? chapter;
    picked = null;
  }}
  onpick={(scene: SceneItem | null) => (picked = scene?.scene_id ?? null)}
  onaddplan={addPlan}
/>
