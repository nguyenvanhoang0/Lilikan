<script lang="ts">
  import { untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { isAppError } from "../../bridge/gen/commands";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { FeatureViewProps } from "../../shell/registry";
  import WikiProfile from "./WikiProfile.svelte";
  import { pageOf, profileHref, session } from "./live";
  let { params, onback }: FeatureViewProps = $props();
  const commands = appCommands();
  const id = $derived(params.get("id"));
  let page = $state.raw<ReturnType<typeof pageOf>>();
  let loading = $state(true);
  let error = $state.raw<unknown>();
  let attempt = $state(0);
  const retry = () => attempt++;
  const request = $derived({ id, attempt });
  $effect(() => {
    const current = session(commands);
    const requested = request.id;
    let active = true;
    const valid = () => active && current.folder === commands.vaultFolder();
    page = undefined;
    error = undefined;
    loading = true;
    async function load() {
      try {
        if (
          !requested ||
          !/^[a-f\d]{8}-(?:[a-f\d]{4}-){3}[a-f\d]{12}$/i.test(requested)
        )
          return;
        const p = await commands.wikiProfileGet({ profile_id: requested });
        if (!valid()) return;
        const source = current.data?.rows.find((r) => r.id === p.id)?.source;
        let title = source?.kind === "story" ? source.title : null;
        if (!p.shared && !p.redirected_from && title === null) {
          const story = await commands.libStoryGet({
            story_id: p.scope_id as StoryId,
          });
          title = story.story.title;
        }
        if (valid()) page = pageOf(p, title);
      } catch (reason) {
        if (
          valid() &&
          !(isAppError(reason) && reason.code === "notfound.object")
        )
          error = reason;
      } finally {
        if (valid()) loading = false;
      }
    }
    untrack(() => void load());
    return () => {
      active = false;
    };
  });
</script>

{#key id}
  <WikiProfile
    result={page?.result ?? { kind: "not_found" }}
    types={page?.types ?? []}
    sections={page?.sections ?? []}
    situation={loading
      ? "loading"
      : commands.readOnly()
        ? "read_only"
        : "normal"}
    {profileHref}
    {onback}
    onretry={retry}
    {error}
  />
{/key}
