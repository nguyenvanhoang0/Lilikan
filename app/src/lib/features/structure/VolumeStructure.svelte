<!-- Trang Quyển: nhãn, dời Chương và thứ tự kể (phiếu P-B79; A21 mục 1). Màn chỉ nhận dữ liệu và hàm xử lý qua
     props; phiếu nối lệnh thay nguồn, không sửa màn. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { newOpId } from "../../bridge/commands";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { ChapterId } from "../../types/gen/ChapterId";
  import Button from "../../ui/basic/Button.svelte";
  import ChapterRows from "./ChapterRows.svelte";
  import { chapterLabel, numbersOf, rangeText, volumeShort } from "./labels";
  import MoveDialog from "./MoveDialog.svelte";
  import OrderDialog from "./OrderDialog.svelte";
  import {
    applyStage,
    currentMark,
    currentStage,
    undoStage,
    type Stage,
    type StageCommand,
  } from "./stages";
  import type {
    MoveDone,
    MoveOutcome,
    MoveRequest,
    Structure,
    StructureChapter,
    StructureVolume,
  } from "./structure";

  type Box =
    | { kind: "move"; chapter: StructureChapter }
    | {
        kind: "order";
        chapter: StructureChapter;
        side: "before" | "after";
        other: StructureChapter;
      };

  interface Props {
    structure: Structure;
    // `null`: Truyện chưa có Quyển nào.
    volume: StructureVolume | null;
    situation: ViewState;
    // Đăng kỳ đang bật ở Truyện này.
    pubEnabled: boolean;
    onback: () => void;
    onopen: (id: ChapterId, pane: "main" | "aside") => void;
    // Một hộp vừa mở và đang cho xem vị trí kể.
    onpreview: () => void;
    onmove: (request: MoveRequest) => Promise<MoveOutcome>;
    // Các lệnh của một lượt đổi nhãn, chạy lần lượt.
    onstage: (
      id: ChapterId,
      commands: readonly StageCommand[],
    ) => Promise<void>;
  }

  let {
    structure,
    volume,
    situation,
    pubEnabled,
    onback,
    onopen,
    onpreview,
    onmove,
    onstage,
  }: Props = $props();

  const id = $props.id();
  let box = $state.raw<Box | null>(null);
  let heading = $state<HTMLHeadingElement>();
  let list = $state<{ focusChapter: (id: ChapterId) => boolean }>();

  const readOnly = $derived(
    situation === "read_only" || situation === "locked",
  );
  const numbers = $derived(numbersOf(structure));
  const chapters = $derived(
    structure.chapters.filter((item) => item.volume_id === volume?.volume_id),
  );
  const mainNumbers = $derived.by(() => {
    const main = structure.kinds
      .filter((kind) => kind.numbering === "main_seq")
      .map((kind) => kind.kind_id);
    return chapters.flatMap((item) => {
      const number = numbers.get(item.chapter_id) ?? null;
      return main.includes(item.kind_id) && number !== null ? [number] : [];
    });
  });

  // Hoàn tác vẫn chạy khi đã rời màn, chỉ không còn chỗ để đưa focus tới.
  let mounted = true;
  onMount(() => () => (mounted = false));

  async function open(next: Box): Promise<void> {
    box = next;
    await tick();
    onpreview();
  }

  // Focus theo Chương ở chỗ mới; Chương đã rời trang thì về tiêu đề khối.
  async function focusChapter(chapterId: ChapterId): Promise<void> {
    await tick();
    if (mounted && !list?.focusChapter(chapterId)) heading?.focus();
  }

  function announce(
    outcome: MoveDone,
    chapterId: ChapterId,
    message: string,
    undone: string,
  ): void {
    void focusChapter(chapterId);
    const undo = async () => {
      await outcome.undo();
      showToast({ message: undone });
      await focusChapter(chapterId);
    };
    showToast({ message, onundo: () => void undo() });
  }

  function moved(
    chapter: StructureChapter,
    outcome: MoveDone,
    change: { volume: string; created: boolean; from: string; to: string },
  ): void {
    const { title } = chapter;
    announce(
      outcome,
      chapter.chapter_id,
      t("structure.toast.moved", {
        title,
        volume: change.volume,
        chapter: change.to,
      }),
      t(`structure.toast.move_undone${change.created ? "_new" : ""}`, {
        title,
        chapter: change.from,
        volume: change.volume,
      }),
    );
  }

  async function setStage(
    chapter: StructureChapter,
    stage: Stage,
  ): Promise<void> {
    const command = applyStage(chapter, stage, newOpId);
    if (command?.kind !== "confirm") return;
    const name = chapterLabel(
      structure.kinds,
      chapter,
      numbers.get(chapter.chapter_id) ?? null,
    );
    const revisionNo = (revisionId: string | null | undefined) =>
      chapter.revisions.find((item) => item.revision_id === revisionId)
        ?.revision_no;
    const text = (
      key: string,
      code: Stage,
      revisionId: string | null | undefined,
    ) => {
      const revision = revisionNo(revisionId);
      const values = { chapter: name, stage: t(`structure.stage.${code}`) };
      return revision === undefined
        ? t(`structure.toast.${key}`, values)
        : t(`structure.toast.${key}_revision`, { ...values, revision });
    };
    await onstage(chapter.chapter_id, [command]);
    const undo = async () => {
      await onstage(chapter.chapter_id, undoStage(chapter, command, newOpId));
      showToast({
        message: text(
          "stage_undone",
          currentStage(chapter),
          currentMark(chapter)?.revision_id,
        ),
      });
    };
    showToast({
      message: text("stage", stage, command.revision_id),
      onundo: () => void undo(),
    });
  }
</script>

{#snippet arrow()}
  <svg viewBox="0 0 24 24"><path d="M19 12H5M11 6l-6 6 6 6" /></svg>
{/snippet}

<article>
  <span class="back">
    <Button label={structure.story_title} icon={arrow} onclick={onback} />
  </span>
  {#if volume}
    <header>
      <p class="kicker">
        {t("structure.page.volume_of", {
          volume: volumeShort(structure, volume.volume_id),
          story: structure.story_title,
        })}
      </p>
      <h1>{volume.title || volumeShort(structure, volume.volume_id)}</h1>
    </header>
    <ViewStateNotice state={situation} />
    <section aria-labelledby={`${id}-chapters`}>
      <h2 id={`${id}-chapters`} tabindex="-1" bind:this={heading}>
        {t("structure.page.chapters")}
        <small>{chapters.length}</small>
      </h2>
      {#if chapters.length === 0}
        <p class="hint">{t("structure.page.empty")}</p>
      {:else}
        {#if mainNumbers.length > 0}
          <p class="hint">
            {t("structure.page.hint", { range: rangeText(mainNumbers) })}
          </p>
        {/if}
        <ChapterRows
          bind:this={list}
          label={t("structure.page.chapters")}
          {chapters}
          {numbers}
          kinds={structure.kinds}
          {pubEnabled}
          {readOnly}
          {onopen}
          onmove={(chapter: StructureChapter) =>
            void open({ kind: "move", chapter })}
          onorder={(
            chapter: StructureChapter,
            side: "before" | "after",
            other: StructureChapter,
          ) => void open({ kind: "order", chapter, side, other })}
          onstage={(chapter: StructureChapter, stage: Stage) =>
            void setStage(chapter, stage)}
        />
      {/if}
    </section>
  {:else}
    <ViewStateNotice state={situation} />
    <p>{t("structure.first")}</p>
  {/if}
</article>

{#if box?.kind === "move"}
  {@const { chapter } = box}
  <MoveDialog
    {structure}
    {chapter}
    {onmove}
    onclosed={() => (box = null)}
    ondone={(
      outcome: MoveDone,
      change: { volume: string; created: boolean; from: string; to: string },
    ) => moved(chapter, outcome, change)}
  />
{:else if box?.kind === "order" && volume}
  {@const { chapter, side, other } = box}
  <OrderDialog
    {structure}
    {volume}
    {chapter}
    {side}
    {other}
    {onmove}
    onclosed={() => (box = null)}
    ondone={(outcome: MoveDone, to: string) =>
      announce(
        outcome,
        chapter.chapter_id,
        t("structure.toast.ordered", { title: chapter.title, chapter: to }),
        t("structure.toast.order_undone"),
      )}
  />
{/if}

<style>
  article {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .back {
    align-self: flex-start;
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .kicker {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    letter-spacing: var(--label-tracking);
    line-height: var(--line-height-label);
    text-transform: uppercase;
  }

  h1 {
    margin: 0;
    font-size: var(--font-size-page-title);
    line-height: var(--line-height-page-title);
    overflow-wrap: anywhere;
  }

  h2 {
    margin: 0;
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
  }

  h2:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  h2 small,
  .hint {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-regular);
    line-height: var(--line-height-secondary);
  }

  .hint {
    margin: var(--space-1) 0 var(--space-3);
  }
</style>
