<!-- Nối trang Tiến độ với kho mẫu (phiếu P-B73). Trang Truyện mở từ màn mẫu là nơi đã mở màn này. -->
<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import type { ProgressAction } from "./progress";
  import ProgressPage from "./ProgressPage.svelte";
  import { sampleStore } from "./sample";

  let { params, onback }: FeatureViewProps = $props();

  const state = $derived(viewState(params));
  const store = $derived(sampleStore(state));
</script>

{#key state}
  <ProgressPage
    data={store.data}
    situation={store.situation}
    initialFilter={store.filter}
    onsend={(action: ProgressAction) => store.send(action)}
    onretry={() => store.retry()}
    onstory={onback}
  />
{/key}
