<!-- Hộp «Gộp với hồ sơ khác» (phiếu P-B67; A20 mục 2). Hồ sơ đang mở luôn là bên giữ lại. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import Band from "./Band.svelte";
  import { mergeMoves, profileCrumb } from "./labels";
  import type {
    CommandOutcome,
    DoneOutcome,
    MergeCandidate,
    MergeRequest,
    UsageDialogHandle,
    UsagePreview,
    UsageProfile,
  } from "./usage";
  import UsageDialog from "./UsageDialog.svelte";

  interface Props {
    profile: UsageProfile;
    preview: UsagePreview;
    onmerge: (request: MergeRequest) => Promise<CommandOutcome>;
    onretry: () => void;
    onclosed: () => void;
    ondone: (outcome: DoneOutcome, merged: string) => void;
  }

  let { profile, preview, onmerge, onretry, onclosed, ondone }: Props =
    $props();

  let seen = $state.raw(untrack(() => preview));
  let box: UsageDialogHandle;
  let asked = $state(false);
  let chosen = $state(
    untrack(
      () =>
        (
          seen.candidates.find(({ block }) => block === null) ??
          seen.candidates[0]
        )?.profile_id ?? "",
    ),
  );

  const candidate = $derived(
    seen.candidates.find(({ profile_id }) => profile_id === chosen),
  );
  const options = $derived(
    seen.candidates.map((item) => ({
      value: item.profile_id,
      label: item.title,
      description: describe(item),
    })),
  );

  function describe(item: MergeCandidate): string {
    if (item.block === "other_story")
      return t("wiki_usage.merge.option_other_story", {
        type: item.type_name,
        story: item.story_title,
      });
    if (item.likely)
      return t("wiki_usage.merge.option_likely", { type: item.type_name });
    return item.type_name;
  }

  function note(item: MergeCandidate): string {
    if (item.block === "other_story") return t("wiki_usage.merge.other_story");
    if (item.block === "other_type")
      return t("wiki_usage.merge.other_type", {
        other: item.type_name,
        type: profile.type_name,
      });
    return item.reason;
  }

  function submit(): Promise<CommandOutcome> | null {
    if (!candidate) return null;
    if (candidate.confirm_twice && !asked) {
      asked = true;
      box.focusCancel();
      return null;
    }
    return onmerge({
      expected_rev: seen.rev,
      merged_profile_id: candidate.profile_id,
    });
  }
</script>

<UsageDialog
  bind:this={box}
  bind:seen
  {preview}
  title={t("wiki_usage.merge.title")}
  crumb={profileCrumb(profile)}
  primary={t("wiki_usage.merge.submit")}
  staleMessage={t("wiki_usage.merge.stale")}
  disabled={!candidate || candidate.block !== null || seen.usage === null}
  onsubmit={submit}
  onrefresh={() => (asked = false)}
  {onretry}
  {onclosed}
  ondone={(outcome: DoneOutcome) => ondone(outcome, candidate?.title ?? "")}
>
  <p class="lead">{t("wiki_usage.merge.lead")}</p>
  <Dropdown
    label={t("wiki_usage.merge.pick")}
    {options}
    bind:value={chosen}
    onchange={() => (asked = false)}
  />
  {#if seen.usage === null}
    <p role="status">{t("wiki_usage.checking")}</p>
  {:else if candidate}
    <div class="moves">
      {#if candidate.block === null}
        <p><b>{t("wiki_usage.merge.moves")}</b> {mergeMoves(candidate)}</p>
      {/if}
      <p class="note">{note(candidate)}</p>
    </div>
    {#if asked}
      <Band
        tone="error"
        message={t("wiki_usage.merge.ask_again", {
          name: candidate.title,
          kept: profile.title,
        })}
      />
    {/if}
  {/if}
</UsageDialog>

<style>
  .moves {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3);
    border-radius: var(--radius-control);
    background: var(--color-bg);
  }

  p {
    margin: 0;
  }

  b {
    margin-inline-end: var(--space-1);
    font-weight: var(--font-weight-strong);
  }
</style>
