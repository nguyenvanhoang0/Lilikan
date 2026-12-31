<!-- Nối tab Timeline với sổ mẫu (phiếu P-B70), xem ở `#/p/timeline-sample`. Tham số: `?timeline=<id>` mở một Timeline khác,
     `?state=` chọn tình huống, `?case=interleaved` xem hai Quyển xen kẽ. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import { OPEN_CHAPTER, STORY_TIMELINE, sampleStore } from "./sample";
  import type { ArcChange, SceneFields } from "./timeline";
  import TimelineTab from "./TimelineTab.svelte";

  let { params }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const store = $derived(sampleStore(params, situation));
  const timelineId = $derived(params.get("timeline") ?? STORY_TIMELINE);
  const board = $derived(store.board(timelineId));

  function undoable(message: string, undo: () => void): void {
    showToast({
      message,
      onundo: () => {
        undo();
        showToast({ message: t("timeline.toast.undone") });
      },
    });
  }

  function addScene(fields: SceneFields): string {
    const { id, undo } = store.addScene(timelineId, fields);
    undoable(
      t("timeline.toast.scene_added", {
        name: fields.title,
        place: t("timeline.unallocated"),
      }),
      undo,
    );
    return id;
  }

  function saveArc(contextId: string, change: ArcChange): string {
    const { id, undo } = store.saveArc(contextId, change);
    const key =
      change.arc_id === null
        ? "timeline.toast.arc_created"
        : "timeline.toast.arc_saved";
    undoable(t(key, { name: change.title }), undo);
    return id;
  }
</script>

{#key timelineId}
  <TimelineTab
    {board}
    {situation}
    currentChapterId={OPEN_CHAPTER}
    onaddscene={addScene}
    onsavescene={(id: string, fields: SceneFields) =>
      undoable(
        t("timeline.toast.scene_saved", { name: fields.title }),
        store.updateScene(id, fields),
      )}
    onarchivescene={(id: string, name: string) =>
      undoable(
        t("timeline.toast.scene_archived", { name }),
        store.archiveScene(id),
      )}
    onsavearc={(change: ArcChange) =>
      saveArc(board?.timeline.context_id ?? "", change)}
    onarchivearc={(id: string, name: string) =>
      undoable(
        t("timeline.toast.arc_archived", { name }),
        store.archiveArc(id),
      )}
  />
{/key}
