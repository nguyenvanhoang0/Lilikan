<!-- Hộp «Đổi tên» hồ sơ (phiếu P-B67; A20 mục 2). Chỉ có cách «Sửa tên»; đổi tên từ mốc cần Dữ kiện theo mốc. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { retyped } from "../../workspace/pending-form.svelte";
  import { profileCrumb } from "./labels";
  import PlaceGroups from "./PlaceGroups.svelte";
  import {
    linkVolumes,
    placesOf,
    sameTitle,
    type CommandOutcome,
    type DoneOutcome,
    type RenameRequest,
    type UsageDialogHandle,
    type UsagePreview,
    type UsageProfile,
  } from "./usage";
  import UsageDialog from "./UsageDialog.svelte";

  interface Props {
    profile: UsageProfile;
    preview: UsagePreview;
    onrename: (request: RenameRequest) => Promise<CommandOutcome>;
    onretry: () => void;
    onclosed: () => void;
    // `old`: tên lúc mở hộp, vì khi báo xong `profile` đã mang tên mới. `replaced`: số vị trí đã thay chữ.
    ondone: (
      outcome: DoneOutcome,
      change: { old: string; new: string; replaced: number },
    ) => void;
  }

  let { profile, preview, onrename, onretry, onclosed, ondone }: Props =
    $props();

  const before = untrack(() => profile.title);
  let seen = $state.raw(untrack(() => preview));
  let name = $state(before);
  let keepAlias = $state(true);
  let replaceText = $state(false);
  let box: UsageDialogHandle;

  const title = $derived(name.trim());
  const links = $derived(seen.usage ? placesOf(seen.usage, "link") : null);
  const replacing = $derived(replaceText && links !== null && links.length > 0);
  const volumes = $derived(
    linkVolumes(links ?? []).map(({ volume, places }) => ({
      key: volume ?? "",
      label: volume ?? t("wiki_usage.rename.no_volume"),
      icon: "volume" as const,
      places,
    })),
  );

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    if (!(event.target as HTMLElement).matches("input[type=text]")) return;
    event.preventDefault();
    void box.submit();
  }
</script>

<UsageDialog
  bind:this={box}
  selectOnOpen
  bind:seen
  {preview}
  title={t("wiki_usage.rename.title", { name: before })}
  crumb={profileCrumb(profile)}
  primary={t("wiki_usage.rename.submit")}
  staleMessage={t("wiki_usage.rename.stale")}
  disabled={title === "" || sameTitle(title, before)}
  dirty={retyped(name, before)}
  onsubmit={() =>
    onrename({
      expected_rev: seen.rev,
      title,
      keep_alias: keepAlias,
      replace_text: replacing,
    })}
  {onretry}
  {onclosed}
  ondone={(outcome: DoneOutcome) =>
    ondone(outcome, {
      old: before,
      new: title,
      replaced: replacing ? (links?.length ?? 0) : 0,
    })}
>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div {onkeydown}>
    <TextField label={t("wiki_usage.rename.new_name")} bind:value={name} />
  </div>
  <p class="note">{t("wiki_usage.rename.hint")}</p>
  <div class="checks">
    <Checkbox
      label={t("wiki_usage.rename.keep_alias")}
      bind:checked={keepAlias}
    />
    <Checkbox
      label={t("wiki_usage.rename.replace")}
      bind:checked={replaceText}
      disabled={!links?.length}
    />
  </div>
  {#if links === null}
    <p class="note" role="status">{t("wiki_usage.checking")}</p>
  {:else if links.length === 0}
    <p class="note">{t("wiki_usage.rename.no_places")}</p>
  {:else if replacing}
    <p class="head">
      {t("wiki_usage.rename.places", {
        count: links.length,
        old: before,
        new: title || "…",
      })}
    </p>
    <PlaceGroups groups={volumes} />
    <p class="note">{t("wiki_usage.rename.scope", { name: before })}</p>
  {/if}
</UsageDialog>

<style>
  .checks {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--space-5);
  }

  .head {
    margin: 0;
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }
</style>
