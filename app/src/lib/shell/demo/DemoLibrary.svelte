<!-- Màn mẫu `place: "library"`: dải nhóm của Thư viện với hai mục, đổi theo tình huống. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import LibraryGroups from "../LibraryGroups.svelte";
  import type { FeatureView, FeatureViewProps } from "../registry";
  import { viewState } from "../view-state";
  import ViewStateNotice from "../ViewStateNotice.svelte";
  import DemoFirstGroup from "./DemoFirstGroup.svelte";
  import DemoSecondGroup from "./DemoSecondGroup.svelte";

  let { params, onback }: FeatureViewProps = $props();

  const state = $derived(viewState(params));
  const GROUPS: readonly FeatureView[] = [
    {
      id: "demo-first",
      place: "library",
      titleKey: "demo.library.first_group",
      order: 1,
      component: DemoFirstGroup,
    },
    {
      id: "demo-second",
      place: "library",
      titleKey: "demo.library.second_group",
      order: 2,
      component: DemoSecondGroup,
    },
  ];
</script>

<div class="demo">
  <div><Button label={t("demo.back")} onclick={onback} /></div>
  <ViewStateNotice {state} onretry={() => {}} onreopen={() => {}} />
  {#if state === "loading"}
    <LoadingState />
  {:else}
    <LibraryGroups views={GROUPS} {onback} />
  {/if}
</div>

<style>
  .demo {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
</style>
