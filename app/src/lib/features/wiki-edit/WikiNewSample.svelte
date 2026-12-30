<!-- Màn `wiki-new-sample`: mỗi lần mở là một trang trống mới. -->
<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import {
    createProfile,
    findProfile,
    listedProfiles,
    startDraft,
  } from "./sample-store";
  import SampleEditor from "./SampleEditor.svelte";

  let { params }: FeatureViewProps = $props();

  const id = startDraft();
  const profile = $derived(findProfile(id));
  const situation = $derived(viewState(params));
  const listed = $derived(listedProfiles().some((entry) => entry.id === id));
</script>

{#if profile}
  {#key situation}
    <SampleEditor
      {profile}
      {situation}
      naming={{ listed, oncreate: (title: string) => createProfile(id, title) }}
    />
  {/key}
{/if}
