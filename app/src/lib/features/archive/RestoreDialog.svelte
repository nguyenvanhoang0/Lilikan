<!-- Hộp hỏi nơi khôi phục khi Quyển cũ của Chương hoặc bản thảo cũng đang ở Lưu trữ (phiếu P-B80; A20 mục 1). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import SelectionCards from "../../ui/basic/SelectionCards.svelte";
  import { countAll, type ArchiveRow, type CommandOutcome } from "./archive";
  import { rowName, volumeShort, withAttached } from "./labels";
  import PreviewDialog from "./PreviewDialog.svelte";

  interface Props {
    row: ArchiveRow;
    volume: ArchiveRow;
    onopened: () => void;
    onsubmit: (outsideVolume: boolean) => Promise<CommandOutcome>;
    onclosed: () => void;
    ondone: () => void;
  }

  let { row, volume, onopened, onsubmit, onclosed, ondone }: Props = $props();

  let choice = $state("volume_first");

  const name = $derived(rowName(row));
  const story = $derived(volume.story_title ?? "");
  const number = $derived(volume.number ?? 0);
  const place = $derived(
    volume.after === null
      ? t("archive.restore.place", { story })
      : t("archive.restore.place_after", {
          story,
          after: volumeShort(volume.after),
        }),
  );
  const cards = $derived([
    {
      id: "volume_first",
      title: t("archive.restore.volume_first", { number }),
      description: t(
        row.number === null
          ? "archive.restore.volume_first_detail"
          : "archive.restore.volume_first_detail_chapter",
        {
          volume: withAttached(rowName(volume), countAll(volume.attached)),
          place,
          name,
          number: row.number ?? 0,
        },
      ),
    },
    {
      id: "outside",
      title: t(`archive.restore.outside.${row.kind}`),
      description: t(`archive.restore.outside_detail.${row.kind}`, {
        name,
        story,
        number,
      }),
    },
  ]);
</script>

<PreviewDialog
  title={t("archive.restore.title", { name })}
  crumb={t("archive.crumb.restore")}
  primary={t("archive.restore.submit")}
  {onopened}
  onsubmit={() => onsubmit(choice === "outside")}
  {onclosed}
  {ondone}
>
  <p>
    {t(`archive.restore.lead.${row.kind}`, { volume: rowName(volume) })}
  </p>
  <SelectionCards
    label={t("archive.restore.choice")}
    {cards}
    bind:value={choice}
  />
  <p class="note">{t("archive.restore.note")}</p>
</PreviewDialog>
