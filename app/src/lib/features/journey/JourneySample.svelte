<!-- Nối Hành trình viết với kho mẫu (phiếu P-B72). Nơi mở màn thay cho vùng viết. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import type { JourneyLink, MilestoneAction, OutputRequest } from "./journey";
  import JourneyPage from "./JourneyPage.svelte";
  import { sampleStore } from "./sample";

  let { params, onback }: FeatureViewProps = $props();

  const state = $derived(viewState(params));
  const store = $derived(sampleStore(state));

  function open(link: JourneyLink): void {
    store.opened.push(link);
    showToast({ message: t("journey.sample.opened") });
  }
</script>

{#key store}
  <JourneyPage
    data={store.data}
    situation={store.situation}
    filter={store.filter}
    readOutput={(request: OutputRequest) => store.output(request)}
    now={() => store.now()}
    onaction={(action: MilestoneAction) => store.apply(action)}
    onopen={open}
    onretry={() => store.retry()}
    {onback}
  />
{/key}
