<!-- Nối trang Quyển với kho mẫu (phiếu P-B79). `?id=` chọn Quyển, `?pub=off` là Đăng kỳ tắt. Mở Chương thuộc màn
     Soạn thảo nên chưa làm gì. -->
<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import type { ChapterId } from "../../types/gen/ChapterId";
  import { sampleStore, VOLUME_2 } from "./sample";
  import type { StageCommand } from "./stages";
  import type { MoveRequest } from "./structure";
  import VolumeStructure from "./VolumeStructure.svelte";

  let { params, onback }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const store = $derived(sampleStore(situation, params.get("case")));
  const structure = $derived(store.structure);
  const volume = $derived(
    structure.volumes.find((item) => item.volume_id === params.get("id")) ??
      structure.volumes.find((item) => item.volume_id === VOLUME_2) ??
      null,
  );
</script>

{#key params.toString()}
  <VolumeStructure
    {structure}
    {volume}
    {situation}
    pubEnabled={params.get("pub") !== "off"}
    {onback}
    onopen={() => {}}
    onpreview={() => store.previewOpened()}
    onmove={(request: MoveRequest) => store.move(request)}
    onstage={(id: ChapterId, commands: readonly StageCommand[]) =>
      store.stage(id, commands)}
  />
{/key}
