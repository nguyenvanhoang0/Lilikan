<!-- Hộp «Thứ tự kể» cho Lên, Xuống và kéo thả trong một Quyển hay giữa các Chương ngoài Quyển (phiếu P-B79, P-F06; A21 mục 1). -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ChapterId } from "../../types/gen/ChapterId";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import { chapterLabel, volumeLabel, volumeShort } from "./labels";
  import MovePreview from "./MovePreview.svelte";
  import MoveSteps from "./MoveSteps.svelte";
  import { planMove } from "./renumber";
  import type {
    MoveDone,
    MoveOutcome,
    MoveRequest,
    Structure,
    StructureChapter,
  } from "./structure";

  interface Props {
    structure: Structure;
    // `null`: Chương ở lại ngoài Quyển, dù `other` thuộc Quyển nào.
    volumeId: VolumeId | null;
    chapter: StructureChapter;
    side: "before" | "after";
    other: StructureChapter;
    hasScenes?: ((id: ChapterId) => Promise<boolean>) | undefined;
    onmove: (request: MoveRequest) => Promise<MoveOutcome>;
    onclosed: () => void;
    // `to`: tên theo số mới, ví dụ «Chương 11».
    ondone: (outcome: MoveDone, to: string) => void;
  }

  let {
    structure,
    volumeId,
    chapter,
    side,
    other,
    hasScenes,
    onmove,
    onclosed,
    ondone,
  }: Props = $props();

  // Bản tác giả đang xem. Vị trí kể đổi thì giữ bản cũ tới khi bấm «Xem trước lại».
  let held = $state.raw(untrack(() => structure));
  const seen = $derived(held.rev === structure.rev ? structure : held);
  // Tên theo số mới của lượt vừa gửi: báo xong có thể chạy khi màn đã gỡ.
  let sent = "";
  let scenesFollow = $state(false);
  onMount(() => {
    hasScenes?.(chapter.chapter_id).then(
      (found) => (scenesFollow = found),
      () => undefined,
    );
  });
  const plan = $derived(
    planMove(
      seen,
      [chapter.chapter_id],
      volumeId,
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
    second:
      volumeId === null ? volumeLabel(seen, null) : volumeShort(seen, volumeId),
    third: t("structure.order.crumb"),
  })}
  primary={t("structure.order.submit")}
  ready={!plan.unchanged}
  stale={seen.rev !== structure.rev}
  onrefresh={() => (held = structure)}
  onsubmit={() => {
    sent = chapterLabel(seen.kinds, chapter, plan.moved[0]?.to ?? null);
    return onmove(plan.request);
  }}
  {onclosed}
  ondone={(outcome: MoveDone) => ondone(outcome, sent)}
>
  {#snippet preview()}
    <MovePreview
      {plan}
      kinds={seen.kinds}
      progressRead={seen.progress_read}
      readerMarksRead={seen.reader_marks_read}
      {scenesFollow}
    />
  {/snippet}
</MoveSteps>
