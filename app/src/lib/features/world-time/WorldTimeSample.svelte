<!-- Nối tab với sổ mẫu (phiếu P-E23), xem ở `#/p/world-time`. Tham số: `?scene=<id>` mở thẳng hộp của một cảnh, `?state=`
     chọn tình huống, `?case=world_only` tắt lịch, `?case=no_timeline` tắt Timeline. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import { sampleStore } from "./sample";
  import type { TimeChange, WorldScene } from "./world-time";
  import WorldTimeTab from "./WorldTimeTab.svelte";

  let { params }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const store = $derived(sampleStore(params, situation));

  function save(scene: WorldScene, change: TimeChange | null): void {
    const undo = store.save(scene.scene_id, change);
    if (!undo) return;
    showToast({
      message: t(
        change ? "world_time.toast.saved" : "world_time.toast.cleared",
        { title: scene.title },
      ),
      onundo: () => {
        undo();
        showToast({ message: t("world_time.toast.undone") });
      },
    });
  }
</script>

{#key store}
  <WorldTimeTab
    scenes={store.scenes()}
    calendars={store.calendars}
    {situation}
    lock={store.lock}
    initialSceneId={params.get("scene")}
    preview={(sceneId: string, start: number) => store.preview(sceneId, start)}
    onsave={save}
  />
{/key}
