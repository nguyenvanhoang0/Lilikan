<!-- Hộp xem trước khi lưu trữ hoặc xóa một Chương có mục đi kèm, hay lưu trữ cả Quyển (phiếu P-B80; A20 mục 1). -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import {
    countAll,
    sameGroups,
    type ArchiveChapter,
    type CommandOutcome,
    type Group,
  } from "./archive";
  import GroupList from "./GroupList.svelte";
  import { groupLines, volumeName, volumeShort, withAttached } from "./labels";
  import PreviewDialog from "./PreviewDialog.svelte";
  import type { VolumeView } from "./volume-view";

  interface Props {
    view: VolumeView;
    // `null`: lưu trữ cả Quyển.
    chapter: ArchiveChapter | null;
    verb: "archive" | "delete";
    onopened: () => void;
    onsubmit: () => Promise<CommandOutcome>;
    onclosed: () => void;
    ondone: (outcome: CommandOutcome & { kind: "done" }) => void;
  }

  let { view, chapter, verb, onopened, onsubmit, onclosed, ondone }: Props =
    $props();

  const groups = $derived.by((): readonly Group[] => {
    if (chapter) return chapter.attached;
    const all: readonly Group[] = [
      { code: "chapter", count: view.chapters.length },
      { code: "doc", count: view.drafts.length },
    ];
    return all.filter(({ count }) => count > 0);
  });
  let seen = $state.raw(untrack(() => groups));

  const total = $derived(countAll(seen));
  const short = $derived(volumeShort(view.volume.number));
  const name = $derived(chapter ? chapter.label : volumeName(view.volume));
  const primary = $derived(
    total === 0
      ? t("archive.preview.archive_one")
      : t(`archive.preview.${verb}_submit`, { count: total + 1 }),
  );
  const lead = $derived.by(() => {
    if (chapter) return t(`archive.preview.${verb}_lead`, { volume: short });
    const key = total > 0 ? "volume_lead" : "volume_lead_alone";
    return t(`archive.preview.${key}`, { story: view.story_title });
  });
  const lines = $derived(
    groupLines(seen).map((line, index) =>
      !chapter && seen[index]?.code === "doc"
        ? { ...line, title: t("archive.group.volume_drafts") }
        : line,
    ),
  );
</script>

<PreviewDialog
  title={t(`archive.preview.${verb}_title`, {
    name: withAttached(name, total),
  })}
  crumb={t("archive.crumb.volume", { story: view.story_title, volume: short })}
  {primary}
  danger={verb === "delete"}
  staleMessage={sameGroups(seen, groups)
    ? null
    : t("archive.dialog.stale", {
        name,
        action: t(`archive.dialog.action.${verb}`),
      })}
  onrefresh={() => (seen = groups)}
  {onopened}
  {onsubmit}
  {onclosed}
  {ondone}
>
  <p>{lead}</p>
  {#if lines.length > 0}<GroupList {lines} />{/if}
  <p class="note">
    {chapter
      ? `${t("archive.preview.chapter_note_timeline")} ${t("archive.preview.chapter_note_wiki")}`
      : t("archive.preview.volume_note")}
  </p>
</PreviewDialog>
