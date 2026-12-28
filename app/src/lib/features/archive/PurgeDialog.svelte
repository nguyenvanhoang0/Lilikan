<!-- Hộp Xóa vĩnh viễn (phiếu P-B80; A20 mục 1). Truyện phải gõ đúng tên, so không phân biệt dấu và hoa thường. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { foldVi } from "../../text/fold-vi";
  import TextField from "../../ui/basic/TextField.svelte";
  import {
    countAll,
    sameGroups,
    type ArchiveRow,
    type CommandOutcome,
  } from "./archive";
  import GroupList from "./GroupList.svelte";
  import { ICONS } from "./icons";
  import { groupLines, rowName } from "./labels";
  import PreviewDialog from "./PreviewDialog.svelte";

  interface Props {
    // Bản mới nhất của hàng; hộp giữ riêng bản tác giả đang xem.
    row: ArchiveRow;
    onopened: () => void;
    onsubmit: () => Promise<CommandOutcome>;
    onclosed: () => void;
    ondone: () => void;
  }

  let { row, onopened, onsubmit, onclosed, ondone }: Props = $props();

  let seen = $state.raw(untrack(() => row));
  let typed = $state("");

  const name = $derived(rowName(seen));
  const total = $derived(countAll(seen.attached));
  const isStory = $derived(seen.kind === "story");
  const confirmed = $derived(
    !isStory || foldVi(typed.trim()) === foldVi(seen.name),
  );
  const stale = $derived(
    !sameGroups(seen.attached, row.attached) ||
      seen.kept.chapters !== row.kept.chapters ||
      seen.kept.drafts !== row.kept.drafts,
  );
</script>

<PreviewDialog
  title={t("archive.purge.title", { name })}
  crumb={t("archive.crumb.archive")}
  primary={total > 0
    ? t("archive.purge.submit_count", { count: total + 1 })
    : t("archive.purge.submit")}
  danger
  disabled={!confirmed}
  staleMessage={stale
    ? t("archive.dialog.stale", {
        name,
        action: t("archive.dialog.action.purge"),
      })
    : null}
  onrefresh={() => (seen = row)}
  {onopened}
  {onsubmit}
  {onclosed}
  {ondone}
>
  <p>
    {total > 0
      ? t("archive.purge.lead_attached", { count: total })
      : t("archive.purge.lead")}
  </p>
  <GroupList
    lines={total > 0
      ? groupLines(seen.attached)
      : [
          {
            icon: ICONS[seen.kind],
            title: t("archive.purge.only"),
            value: t("archive.purge.none_attached"),
          },
        ]}
  />
  {#if seen.kept.chapters > 0}
    <p>{t("archive.purge.kept_chapters", { count: seen.kept.chapters })}</p>
  {/if}
  {#if seen.kept.drafts > 0}
    <p>{t("archive.purge.kept_drafts", { count: seen.kept.drafts })}</p>
  {/if}
  {#if seen.uses > 0}
    <p>{t("archive.purge.uses", { count: seen.uses })}</p>
  {/if}
  {#if isStory}
    <TextField
      label={t("archive.purge.type_name", { name: seen.name })}
      bind:value={typed}
    />
  {/if}
</PreviewDialog>
