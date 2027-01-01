<!-- Mỗi Truyện là một màn riêng: đổi tham số (Truyện, mục cần chọn) thì bỏ bảng, hộp và Hoàn tác của Truyện cũ (phiếu P-E12). -->
<script lang="ts">
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { inStudioTab } from "../../shell/tab-host";
  import type { StoryId } from "../../types/gen/StoryId";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import TermsPage from "./TermsPage.svelte";
  import { targetOf, type TermCommands } from "./terms";

  let { params, onback }: FeatureViewProps = $props();

  const app = appCommands();
  const embedded = inStudioTab();
  const commands: TermCommands = {
    ...app,
    storyTitle: async (story_id) =>
      (await app.libStoryGet({ story_id })).story.title,
  };
  const story = $derived(params.get("story") as StoryId | null);
</script>

{#key params.toString()}
  {#if story}
    <TermsPage
      {commands}
      {story}
      {onback}
      {embedded}
      target={targetOf(params)}
      ontoolset={() =>
        app.navigate({
          page: "feature",
          id: "toolset",
          params: new URLSearchParams({ story }),
        })}
      readOnly={app.readOnly()}
      onopenprofile={(id: string) =>
        app.navigate({
          page: "feature",
          id: "wiki-profile",
          params: new URLSearchParams({ id }),
        })}
      onoff={() => app.features.invalidate({ kind: "story", id: story })}
    />
  {:else}
    <EmptyState title={t("loi.notfound.object")} />
  {/if}
{/key}
