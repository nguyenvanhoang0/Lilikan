<!-- Nối trang Truyện với kho mẫu (phiếu P-B79). -->
<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import { sampleStore, volumeHref } from "./sample";
  import type { MoveRequest } from "./structure";
  import StoryStructure from "./StoryStructure.svelte";

  let { params }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const store = $derived(sampleStore(situation, params.get("case")));
</script>

{#key params.toString()}
  <StoryStructure
    structure={store.structure}
    {situation}
    volumeHref={(id: VolumeId) => volumeHref(params, id)}
    onpreview={() => store.previewOpened()}
    onmove={(request: MoveRequest) => store.move(request)}
  />
{/key}
