<script lang="ts">
  import { appCommands } from "../../bridge/app-commands";
  import type { FeatureViewProps } from "../../shell/registry";
  import type { StoryId } from "../../types/gen/StoryId";
  import LiveQueue from "./LiveQueue.svelte";
  const { navigate } = appCommands();
  let { params }: FeatureViewProps = $props();
  const story = $derived(params.get("story") as StoryId | null);
  $effect(() => {
    if (!story) navigate({ page: "library" });
  });
</script>

{#if story}{#key story}<LiveQueue storyId={story} />{/key}{/if}
