<!-- Hộp Xóa Quyển: chỉ bỏ nhóm, nội dung về cấp Truyện (phiếu P-B80; A20 mục 1, A1.2 #118). -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { CommandOutcome } from "./archive";
  import type { GroupLine } from "./group-line";
  import GroupList from "./GroupList.svelte";
  import { ICONS } from "./icons";
  import { kindName, rangeText, volumeName, volumeShort } from "./labels";
  import PreviewDialog from "./PreviewDialog.svelte";
  import { sameContents, type VolumeView } from "./volume-view";

  interface Props {
    view: VolumeView;
    // Lưu trữ cả Quyển chỉ có ở nhánh chính.
    canArchive: boolean;
    onarchive: () => void;
    onopened: () => void;
    onsubmit: () => Promise<CommandOutcome>;
    onclosed: () => void;
    ondone: (outcome: CommandOutcome & { kind: "done" }) => void;
  }

  let {
    view,
    canArchive,
    onarchive,
    onopened,
    onsubmit,
    onclosed,
    ondone,
  }: Props = $props();

  let seen = $state.raw(untrack(() => view));

  const short = $derived(volumeShort(seen.volume.number));
  const lines = $derived.by(() => {
    const numbers = seen.chapters.map(({ number }) => number);
    const first = numbers[0];
    const result: GroupLine[] = [];
    if (numbers.length > 0)
      result.push({
        icon: ICONS.chapter,
        title: kindName("chapter"),
        detail: t("archive.ungroup.chapters", { range: rangeText(numbers) }),
        value: String(numbers.length),
      });
    if (seen.drafts.length > 0)
      result.push({
        icon: ICONS.doc,
        title: kindName("doc"),
        detail: t("archive.ungroup.drafts"),
        value: String(seen.drafts.length),
      });
    if (seen.volume.anchors > 0 && first !== undefined)
      result.push({
        icon: ICONS.anchor,
        title: kindName("anchor"),
        detail: t("archive.ungroup.anchors", { volume: short, number: first }),
        value: String(seen.volume.anchors),
      });
    return result;
  });
</script>

<PreviewDialog
  title={t("archive.ungroup.title", { volume: volumeName(seen.volume) })}
  crumb={t("archive.crumb.volume", { story: seen.story_title, volume: short })}
  primary={t("archive.ungroup.submit")}
  danger
  staleMessage={sameContents(seen, view)
    ? null
    : t("archive.dialog.stale", {
        name: short,
        action: t("archive.dialog.action.delete"),
      })}
  onrefresh={() => (seen = view)}
  {...canArchive
    ? {
        secondary: {
          label: t("archive.ungroup.archive_instead"),
          run: onarchive,
        },
      }
    : {}}
  {onopened}
  {onsubmit}
  {onclosed}
  {ondone}
>
  <p>{t("archive.ungroup.lead")}</p>
  {#if lines.length > 0}<GroupList {lines} />{/if}
  {#if seen.archivedChapters > 0}
    <p>
      {t("archive.ungroup.archived_chapters", { count: seen.archivedChapters })}
    </p>
  {/if}
  {#if seen.archivedDrafts > 0}
    <p>
      {t("archive.ungroup.archived_drafts", { count: seen.archivedDrafts })}
    </p>
  {/if}
  <p class="note">{t("archive.ungroup.lost")}</p>
</PreviewDialog>
