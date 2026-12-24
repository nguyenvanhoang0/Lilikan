<!-- Hộp «Dời» một Chương (phiếu P-B79; A21 mục 1). -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ChapterId } from "../../types/gen/ChapterId";
  import type { ChoiceOption } from "../../ui/overlay/choice";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { chapterLabel, numbersOf, volumeLabel, volumeShort } from "./labels";
  import MovePreview from "./MovePreview.svelte";
  import MoveSteps from "./MoveSteps.svelte";
  import { planMove, type Place } from "./renumber";
  import type {
    MoveDone,
    MoveOutcome,
    MoveRequest,
    Structure,
    StructureChapter,
    TargetVolume,
  } from "./structure";
  import { volumeOptions, volumeValue } from "./volume-options";

  interface Props {
    structure: Structure;
    chapter: StructureChapter;
    onmove: (request: MoveRequest) => Promise<MoveOutcome>;
    onclosed: () => void;
    // Chữ nơi đến và Quyển vừa tạo (nếu có), để báo sau khi ghi.
    ondone: (
      outcome: MoveDone,
      change: { volume: string; created: boolean; from: string; to: string },
    ) => void;
  }

  let { structure, chapter, onmove, onclosed, ondone }: Props = $props();

  // Bản tác giả đang xem; chỉ thay khi bấm «Xem trước lại».
  let seen = $state.raw(untrack(() => structure));
  const id: ChapterId = untrack(() => chapter.chapter_id);

  // Mặc định sang Quyển kề trước, không có thì Quyển kề sau.
  let volume = $state<TargetVolume>(
    untrack(() => {
      const index = seen.volumes.findIndex(
        (item) => item.volume_id === chapter.volume_id,
      );
      const other = seen.volumes[index - 1] ?? seen.volumes[index + 1];
      return other?.volume_id ?? "new";
    }),
  );
  let chosen = $state<string | null>(null);

  const numbers = $derived(numbersOf(seen));
  const full = (item: StructureChapter) =>
    t("structure.chapter.full", {
      label: chapterLabel(
        seen.kinds,
        item,
        numbers.get(item.chapter_id) ?? null,
      ),
      title: item.title,
    });
  const siblings = $derived(
    seen.chapters.filter(
      (item) => item.volume_id === volume && item.chapter_id !== id,
    ),
  );
  const places = $derived.by((): ChoiceOption[] => {
    if (volume === null)
      return [{ value: "end", label: t("structure.place.end") }];
    if (volume === "new" || siblings.length === 0)
      return [{ value: "keep", label: t("structure.place.keep") }];
    return [
      {
        value: "first",
        label: t("structure.place.first", {
          volume: volumeShort(seen, volume),
        }),
      },
      ...siblings.map((item) => ({
        value: item.chapter_id,
        label: t("structure.drop.after", { chapter: full(item) }),
      })),
    ];
  });
  // Chưa chọn, hoặc Chương làm mốc đã rời Quyển: sau Chương cuối.
  const placeValue = $derived(
    places.find((item) => item.value === chosen)?.value ??
      places.at(-1)?.value ??
      "end",
  );
  const anchor = $derived(
    siblings.find((item) => item.chapter_id === placeValue),
  );
  const place = $derived.by((): Place => {
    if (anchor) return { after: anchor.chapter_id };
    const head = siblings[0];
    if (placeValue === "first" && head) return { before: head.chapter_id };
    return placeValue === "keep" ? "keep" : "end";
  });
  const plan = $derived(planMove(seen, [id], volume, place));
  const change = $derived(plan.moved[0]);
  const from = $derived(
    chapterLabel(seen.kinds, chapter, change?.from ?? null),
  );
  const to = $derived(chapterLabel(seen.kinds, chapter, change?.to ?? null));
  const destination = $derived.by(() => {
    const values = { volume: volumeLabel(seen, volume) };
    if (anchor)
      return t("structure.dest.after", { ...values, chapter: full(anchor) });
    return t(`structure.dest.${placeValue}`, values);
  });
</script>

<MoveSteps
  title={t("structure.move.title", {
    chapter: t("structure.chapter.full", { label: from, title: chapter.title }),
  })}
  crumb={chapter.volume_id === null
    ? t("structure.crumb.two", { first: seen.story_title, second: from })
    : t("structure.crumb.three", {
        first: seen.story_title,
        second: volumeShort(seen, chapter.volume_id),
        third: from,
      })}
  firstStep={t("structure.dialog.step_place")}
  primary={t("structure.move.submit")}
  ready={!plan.unchanged}
  stale={seen.rev !== structure.rev}
  onrefresh={() => (seen = structure)}
  onsubmit={() => onmove(plan.request)}
  {onclosed}
  ondone={(outcome: MoveDone) =>
    ondone(outcome, {
      volume: volumeLabel(seen, volume),
      created: volume === "new",
      from,
      to,
    })}
>
  {#snippet first()}
    <p class="lead">{t("structure.move.scope")}</p>
    <div class="field">
      <span>{t("structure.dialog.story")}</span>
      <span>
        {t("structure.dialog.story_branch", {
          story: seen.story_title,
          branch: seen.branch_title,
        })}
      </span>
    </div>
    <div class="field">
      <span>{t("structure.dialog.volume")}</span>
      <Dropdown
        label={t("structure.dialog.volume")}
        options={volumeOptions(seen, "move")}
        value={volume ?? "outside"}
        onchange={(value: string) => {
          volume = volumeValue(value);
          chosen = null;
        }}
      />
    </div>
    <div class="field">
      <span>{t("structure.dialog.place")}</span>
      <Dropdown
        label={t("structure.dialog.place")}
        options={places}
        value={placeValue}
        onchange={(value: string) => (chosen = value)}
      />
    </div>
    {#if plan.unchanged}
      <p class="note" role="status">{t("structure.dialog.same_place")}</p>
    {/if}
  {/snippet}
  {#snippet preview()}
    <p class="lead">{t("structure.move.lead")}</p>
    <MovePreview {plan} kinds={seen.kinds} {destination} />
  {/snippet}
</MoveSteps>
