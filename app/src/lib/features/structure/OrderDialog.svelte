<!-- Hộp «Thứ tự kể» cho Lên, Xuống và kéo thả trong một Quyển (phiếu P-B79; A21 mục 1). -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { chapterLabel, volumeShort } from "./labels";
  import MovePreview from "./MovePreview.svelte";
  import MoveSteps from "./MoveSteps.svelte";
  import { planMove } from "./renumber";
  import type {
    MoveDone,
    MoveOutcome,
    MoveRequest,
    Structure,
    StructureChapter,
    StructureVolume,
  } from "./structure";

  interface Props {
    structure: Structure;
    volume: StructureVolume;
    chapter: StructureChapter;
    side: "before" | "after";
    other: StructureChapter;
    onmove: (request: MoveRequest) => Promise<MoveOutcome>;
    onclosed: () => void;
    // `to`: tên theo số mới, ví dụ «Chương 11».
    ondone: (outcome: MoveDone, to: string) => void;
  }

  let {
    structure,
    volume,
    chapter,
    side,
    other,
    onmove,
    onclosed,
    ondone,
  }: Props = $props();

  // Bản tác giả đang xem; chỉ thay khi bấm «Xem trước lại».
  let seen = $state.raw(untrack(() => structure));
  const plan = $derived(
    planMove(
      seen,
      [chapter.chapter_id],
      volume.volume_id,
      side === "before"
        ? { before: other.chapter_id }
        : { after: other.chapter_id },
    ),
  );
</script>

<MoveSteps
  title={t(`structure.order.${side}`, {
    title: chapter.title,
    other: other.title,
  })}
  crumb={t("structure.crumb.three", {
    first: seen.story_title,
    second: volumeShort(seen, volume.volume_id),
    third: t("structure.order.crumb"),
  })}
  primary={t("structure.order.submit")}
  ready={!plan.unchanged}
  stale={seen.rev !== structure.rev}
  onrefresh={() => (seen = structure)}
  onsubmit={() => onmove(plan.request)}
  {onclosed}
  ondone={(outcome: MoveDone) =>
    ondone(
      outcome,
      chapterLabel(seen.kinds, chapter, plan.moved[0]?.to ?? null),
    )}
>
  {#snippet preview()}
    <MovePreview {plan} kinds={seen.kinds} />
  {/snippet}
</MoveSteps>
