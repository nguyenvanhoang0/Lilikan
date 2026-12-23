<!-- Hộp xem trước Lưu trữ của hồ sơ còn đang dùng (phiếu P-B67; A20 mục 2). -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { usagePlaceGroups } from "./place-groups";
  import PlaceGroups from "./PlaceGroups.svelte";
  import {
    countPlaces,
    type ArchiveRequest,
    type CommandOutcome,
    type DoneOutcome,
    type UsagePreview,
    type UsageProfile,
  } from "./usage";
  import UsageDialog from "./UsageDialog.svelte";

  interface Props {
    profile: UsageProfile;
    preview: UsagePreview;
    onarchive: (request: ArchiveRequest) => Promise<CommandOutcome>;
    onretry: () => void;
    onclosed: () => void;
    ondone: (outcome: DoneOutcome) => void;
  }

  let { profile, preview, onarchive, onretry, onclosed, ondone }: Props =
    $props();

  let seen = $state.raw(untrack(() => preview));
</script>

<UsageDialog
  bind:seen
  {preview}
  title={t("wiki_usage.archive.title", { name: profile.title })}
  crumb={t("wiki_usage.crumb.story", { story: profile.story_title })}
  primary={t("wiki_usage.archive.submit")}
  staleMessage={t("wiki_usage.archive.stale")}
  disabled={seen.usage === null}
  onsubmit={() => onarchive({ expected_rev: seen.rev })}
  {onretry}
  {onclosed}
  {ondone}
>
  <p class="lead">{t("wiki_usage.archive.lead")}</p>
  {#if seen.usage}
    <PlaceGroups groups={usagePlaceGroups(seen.usage)} />
    <p class="foot">
      {t("wiki_usage.archive.foot", { count: countPlaces(seen.usage) })}
    </p>
  {:else}
    <p class="note" role="status">{t("wiki_usage.checking")}</p>
  {/if}
</UsageDialog>

<style>
  .foot {
    margin: 0;
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
  }
</style>
