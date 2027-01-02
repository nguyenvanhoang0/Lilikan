<!-- Nối Hành trình viết với kho mẫu (phiếu P-B72). Nơi mở màn thay cho vùng viết. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import {
    DEFAULT_FILTER,
    type JourneyFilter,
    type JourneyLink,
    type MilestoneAction,
    type OutputRequest,
  } from "./journey";
  import JourneyPage from "./JourneyPage.svelte";
  import SampleSessionList from "./SampleSessionList.svelte";
  import { sampleStore } from "./sample";

  let { params, onback }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const store = $derived(sampleStore(situation));

  let page = $state<{ resetFilter: () => Promise<void> }>();
  let filter = $state.raw<JourneyFilter>(DEFAULT_FILTER);
  $effect.pre(() => {
    filter = store.filter;
  });

  function open(link: JourneyLink): void {
    store.opened.push(link);
    showToast({ message: t("journey.sample.opened") });
  }
</script>

{#key store}
  <JourneyPage
    bind:this={page}
    bind:filter
    data={store.data}
    situation={store.situation}
    readOutput={(request: OutputRequest) => store.output(request)}
    now={() => store.now()}
    onaction={(action: MilestoneAction) => store.apply(action)}
    onopen={open}
    onretry={() => store.retry()}
    {onback}
  >
    {#snippet sessions()}
      <!-- Đổi bộ lọc thì nạp lại từ 24 phiên đầu. -->
      {#key filter}
        <SampleSessionList
          data={store.data}
          {filter}
          first={store.situation === "first"}
          onopen={open}
          onreset={() => void page?.resetFilter()}
          {onback}
        />
      {/key}
    {/snippet}
  </JourneyPage>
{/key}
