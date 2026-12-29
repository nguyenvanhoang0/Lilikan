<!-- Hộp «Gom Chương vào Quyển» (phiếu P-B79; A21 mục 2). -->
<script lang="ts">
  import { untrack } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import { t } from "../../i18n/translate";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { chapterLabel, numbersOf, volumeLabel } from "./labels";
  import MovePreview from "./MovePreview.svelte";
  import MoveSteps from "./MoveSteps.svelte";
  import { gatheredVolumeNumber, lastPlace, planMove } from "./renumber";
  import type {
    MoveDone,
    MoveOutcome,
    MoveRequest,
    Structure,
    TargetVolume,
  } from "./structure";
  import { volumeOptions, volumeValue } from "./volume-options";

  interface Props {
    structure: Structure;
    onmove: (request: MoveRequest) => Promise<MoveOutcome>;
    onclosed: () => void;
    ondone: (
      outcome: MoveDone,
      change: { count: number; volume: string },
    ) => void;
  }

  let { structure, onmove, onclosed, ondone }: Props = $props();

  // Bản tác giả đang xem. Vị trí kể đổi thì giữ bản cũ tới khi bấm «Xem trước lại».
  let held = $state.raw(untrack(() => structure));
  const seen = $derived(held.rev === structure.rev ? structure : held);
  const outside = $derived(
    seen.chapters.filter((item) => item.volume_id === null),
  );

  // Đánh dấu sẵn Chương thuộc dãy chính, vào Quyển cuối, như bản thử.
  const picked = new SvelteSet(
    untrack(() => {
      const main = seen.kinds
        .filter((kind) => kind.numbering === "main_seq")
        .map((kind) => kind.kind_id);
      return outside
        .filter((item) => main.includes(item.kind_id))
        .map((item) => item.chapter_id);
    }),
  );
  let volume = $state<TargetVolume>(
    untrack(() => seen.volumes.at(-1)?.volume_id ?? "new"),
  );

  const numbers = $derived(numbersOf(seen));
  const ids = $derived(
    outside
      .map((item) => item.chapter_id)
      .filter((chapterId) => picked.has(chapterId)),
  );
  const place = $derived(lastPlace(seen.chapters, ids, volume));
  const plan = $derived(planMove(seen, ids, volume, place));
  const volumeName = $derived(
    volumeLabel(seen, volume, gatheredVolumeNumber(seen, ids, place)),
  );
  const destination = $derived(
    t(place === "keep" ? "structure.dest.keep" : "structure.dest.last", {
      volume: volumeName,
    }),
  );
</script>

<MoveSteps
  title={t("structure.gather.title")}
  crumb={t("structure.crumb.two", {
    first: seen.story_title,
    second: t("structure.volume.outside"),
  })}
  firstStep={t("structure.dialog.step_pick")}
  primary={t("structure.gather.submit", { count: ids.length })}
  ready={ids.length > 0}
  stale={seen.rev !== structure.rev}
  onrefresh={() => (held = structure)}
  onsubmit={() => onmove(plan.request)}
  {onclosed}
  ondone={(outcome: MoveDone) =>
    ondone(outcome, {
      count: ids.length,
      volume: volumeName,
    })}
>
  {#snippet first()}
    <div class="picks" role="group" aria-label={t("structure.gather.pick")}>
      {#each outside as item (item.chapter_id)}
        <Checkbox
          label={t("structure.chapter.full", {
            label: chapterLabel(
              seen.kinds,
              item,
              numbers.get(item.chapter_id) ?? null,
            ),
            title: item.title,
          })}
          checked={picked.has(item.chapter_id)}
          onchange={(checked: boolean) => {
            if (checked) picked.add(item.chapter_id);
            else picked.delete(item.chapter_id);
          }}
        />
      {/each}
    </div>
    <div class="field">
      <span>{t("structure.dialog.gather_into")}</span>
      <Dropdown
        label={t("structure.dialog.volume")}
        options={volumeOptions(seen, "gather")}
        value={volume ?? "new"}
        onchange={(value: string) => (volume = volumeValue(value))}
      />
    </div>
    <p class="note">{t("structure.gather.hint")}</p>
  {/snippet}
  {#snippet preview()}
    <MovePreview
      {plan}
      kinds={seen.kinds}
      progressRead={seen.progress_read}
      readerMarksRead={seen.reader_marks_read}
      {destination}
    />
  {/snippet}
</MoveSteps>

<style>
  .picks {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    max-block-size: calc(var(--space-6) * 6);
    overflow: auto;
  }

  /* A21 `.chks.col .chk`: mỗi Chương một hàng 34 px có viền. */
  .picks :global(.checkbox) {
    box-sizing: border-box;
    flex: none;
    min-block-size: calc(var(--control-height) + var(--space-1) / 2);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    font-size: var(--font-size-secondary);
  }

  .picks :global(.checkbox:has(input:checked)) {
    border-color: var(--color-accent);
  }
</style>
