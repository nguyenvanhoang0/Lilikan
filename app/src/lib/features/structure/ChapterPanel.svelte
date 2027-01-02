<!-- Danh sách Chương nhúng được, cùng hai hộp Dời, Thứ tự kể và thông báo Hoàn tác (phiếu P-B79, P-E02, P-F06). Trang mẫu và
     trang thật dùng chung; việc ghi do `onmove` làm. -->
<script lang="ts">
  import { onMount, tick, type Snippet } from "svelte";
  import { SvelteMap } from "svelte/reactivity";
  import { newOpId } from "../../bridge/commands";
  import { t } from "../../i18n/translate";
  import {
    offerUndo,
    whileWriting,
    type TurnHome,
  } from "../../shell/structure-undo";
  import { showToast } from "../../shell/toast";
  import type { ChapterId } from "../../types/gen/ChapterId";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import ChapterRows from "./ChapterRows.svelte";
  import {
    afterText,
    chapterLabel,
    rangeText,
    reachedVolume,
    savedText,
  } from "./labels";
  import MoveDialog from "./MoveDialog.svelte";
  import OrderDialog from "./OrderDialog.svelte";
  import type { ChapterNumbers } from "./renumber";
  import { outsideEntries, volumeEntries } from "./story-order";
  import {
    applyStage,
    currentMark,
    currentStage,
    undoStage,
    type Stage,
    type StageCommand,
    type StageUndo,
    type StageUndoResult,
  } from "./stages";
  import type {
    MoveDone,
    MoveOutcome,
    MoveRequest,
    Structure,
    StructureChapter,
    UndoResult,
  } from "./structure";
  import { offerMoveUndo } from "./undo-toast";

  type Side = "before" | "after";
  type Box =
    | { kind: "move"; chapter: StructureChapter }
    | {
        kind: "order";
        chapter: StructureChapter;
        side: Side;
        other: StructureChapter;
      };

  interface Props {
    structure: Structure;
    // `null`: các Chương ngoài Quyển.
    volumeId: VolumeId | null;
    // Truyện nhớ các lượt ở đây cho Ctrl+Z; màn mẫu không truyền.
    home?: TurnHome | null;
    numbers: ChapterNumbers;
    // Tên danh sách và câu khi chưa có Chương, đã qua t().
    label: string;
    empty: string;
    readOnly: boolean;
    // Vì sao các lệnh sửa mờ khi `readOnly`, đã qua t().
    lockReason?: string | undefined;
    pubEnabled?: boolean;
    name?: Snippet<[StructureChapter]> | undefined;
    onopen: (chapter: StructureChapter) => void;
    onopenaside?: ((chapter: StructureChapter) => void) | undefined;
    // Chương có cảnh của Timeline không, để hộp xem trước nói cảnh đi theo. Không truyền thì không nói.
    hasScenes?: ((id: ChapterId) => Promise<boolean>) | undefined;
    // Một hộp vừa mở và đang cho xem vị trí kể.
    onpreview: () => void;
    onmove: (request: MoveRequest) => Promise<MoveOutcome>;
    // Hộp đã đóng, dù có ghi hay không.
    onclosed?: (() => void) | undefined;
    // Không truyền thì menu không có «Lưu trữ».
    onarchive?: ((chapter: StructureChapter) => void) | undefined;
    // Các lệnh của một lượt đổi nhãn, chạy lần lượt. Không truyền thì không có nút nhãn. Ném lỗi thì báo chưa đổi.
    // Trả hàm hoàn tác của lõi, gắn với Truyện lúc bấm; không trả thì ghép từ `undoStage` như bản mẫu.
    onstage?:
      | ((
          id: ChapterId,
          commands: readonly StageCommand[],
        ) => Promise<StageUndo | void>)
      | undefined;
    // Chương vừa dời không còn trong danh sách: đưa focus về tiêu đề khối.
    onleft: () => void;
  }

  let {
    structure,
    volumeId,
    home = null,
    numbers,
    label,
    empty,
    readOnly,
    lockReason = t("structure.row.read_only"),
    pubEnabled = false,
    name,
    onopen,
    onopenaside,
    hasScenes,
    onpreview,
    onmove,
    onclosed,
    onarchive,
    onstage,
    onleft,
  }: Props = $props();

  let box = $state.raw<Box | null>(null);
  let list = $state<{ focusChapter: (id: ChapterId) => boolean }>();

  const chapters = $derived(
    structure.chapters.filter((item) => item.volume_id === volumeId),
  );
  const entries = $derived(
    volumeId === null
      ? outsideEntries(structure.chapters)
      : volumeEntries(structure.chapters, volumeId),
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

  // Chỗ đứng của một nhóm Chương ngoài Quyển trong thứ tự kể.
  function groupText(after: StructureChapter | null): string {
    if (after === null) return t("structure.place.story_first");
    const { kinds } = structure;
    const label = chapterLabel(
      kinds,
      after,
      numbers.get(after.chapter_id) ?? null,
    );
    return afterText(
      structure,
      after,
      t("structure.chapter.full", { label, title: after.title }),
    );
  }

  // Hoàn tác vẫn chạy khi đã rời màn, chỉ không còn chỗ để đưa focus tới.
  let mounted = true;
  onMount(() => () => (mounted = false));

  // Truyện lúc mở hộp: báo xong có thể chạy khi trang đã sang Truyện khác hoặc đã gỡ.
  let boxHome: TurnHome | null = null;

  async function open(next: Box): Promise<void> {
    boxHome = home;
    box = next;
    await tick();
    onpreview();
  }

  function closed(): void {
    box = null;
    onclosed?.();
  }

  // Focus theo Chương ở chỗ mới; Chương đã rời danh sách thì về tiêu đề khối.
  export async function focusChapter(chapterId: ChapterId): Promise<void> {
    await tick();
    if (mounted && !list?.focusChapter(chapterId)) onleft();
  }

  function announce(
    outcome: MoveDone,
    chapterId: ChapterId,
    message: string,
    undone: (result: UndoResult) => string,
  ): void {
    void focusChapter(chapterId);
    offerMoveUndo(boxHome, outcome, message, undone, () =>
      focusChapter(chapterId),
    );
  }

  function moved(
    { chapter_id, title }: StructureChapter,
    outcome: MoveDone,
    change: { volume: string; from: string; to: string },
  ): void {
    const volume = reachedVolume(structure, outcome, change.volume);
    announce(
      outcome,
      chapter_id,
      t("structure.toast.moved", { title, volume, chapter: change.to }),
      (result) =>
        t(
          result === "volume_removed"
            ? "structure.toast.move_undone_new"
            : result === "volume_kept"
              ? "structure.toast.move_undone_kept"
              : "structure.toast.move_undone",
          { title, chapter: change.from, volume },
        ),
    );
  }

  // Lượt đặt nhãn bị lỗi theo Chương: chọn lại đúng nhãn đó thì gửi lại cùng `op_id` (MHT-06).
  const unsent = new SvelteMap<ChapterId, StageCommand & { kind: "confirm" }>();

  // Nhãn vừa chọn, hiện ngay trong lúc ghi (phiếu P-E79). Chỉ là hình: ghi và đọc lại xong thì theo lõi.
  const sending = new SvelteMap<ChapterId, { readonly stage: Stage }>();

  async function setStage(
    chapter: StructureChapter,
    stage: Stage,
  ): Promise<void> {
    const send = onstage;
    const at = home;
    const fresh = applyStage(chapter, stage, newOpId);
    if (!send || fresh?.kind !== "confirm") return;
    const last = unsent.get(chapter.chapter_id);
    const command =
      last?.stage_code === stage && last.revision_id === fresh.revision_id
        ? last
        : fresh;
    const name = chapterLabel(
      structure.kinds,
      chapter,
      numbers.get(chapter.chapter_id) ?? null,
    );
    const text = (
      key: string,
      code: Stage,
      revisionId: string | null | undefined,
    ) => {
      const revision = chapter.revisions.find(
        (item) => item.revision_id === revisionId,
      );
      const values = { chapter: name, stage: t(`structure.stage.${code}`) };
      return revision === undefined
        ? t(`structure.toast.${key}`, values)
        : t(`structure.toast.${key}_revision`, {
            ...values,
            revision: savedText(revision),
          });
    };
    let undoLive: StageUndo | void;
    const chosen = { stage };
    sending.set(chapter.chapter_id, chosen);
    try {
      undoLive = await send(chapter.chapter_id, [command]);
    } catch {
      unsent.set(chapter.chapter_id, command);
      showToast({
        message: t("structure.toast.stage_failed", { chapter: name }),
      });
      return;
    } finally {
      if (sending.get(chapter.chapter_id) === chosen)
        sending.delete(chapter.chapter_id);
    }
    unsent.delete(chapter.chapter_id);
    offerUndo(
      at,
      { message: text("stage", stage, command.revision_id) },
      async (again) => {
        let result: StageUndoResult = "done";
        try {
          if (undoLive) result = await undoLive(chapter);
          else
            await send(
              chapter.chapter_id,
              undoStage(chapter, command, newOpId),
            );
        } catch {
          again({ message: t("structure.toast.undo_failed") });
          return;
        }
        showToast({
          message:
            result === "outdated"
              ? t("structure.toast.stage_undo_outdated")
              : text(
                  "stage_undone",
                  currentStage(chapter),
                  currentMark(chapter)?.revision_id,
                ),
        });
      },
    );
  }
</script>

{#if chapters.length === 0}
  <p class="hint">{empty}</p>
{:else}
  {#if volumeId !== null && mainNumbers.length > 0}
    <p class="hint">
      {t(onstage ? "structure.page.hint" : "structure.page.hint_order", {
        range: rangeText(mainNumbers),
      })}
    </p>
  {/if}
  <ChapterRows
    bind:this={list}
    {label}
    {entries}
    {numbers}
    kinds={structure.kinds}
    {pubEnabled}
    {readOnly}
    {lockReason}
    edgeReasons={volumeId === null
      ? {
          start: t("structure.row.at_start"),
          end: t("structure.row.at_end"),
        }
      : undefined}
    groupText={volumeId === null && structure.volumes.length > 0
      ? groupText
      : undefined}
    {name}
    {onopen}
    {onopenaside}
    {onarchive}
    onmove={(chapter: StructureChapter) => void open({ kind: "move", chapter })}
    onorder={(chapter: StructureChapter, side: Side, other: StructureChapter) =>
      void open({ kind: "order", chapter, side, other })}
    onstage={onstage
      ? (chapter: StructureChapter, stage: Stage) =>
          void whileWriting(setStage(chapter, stage))
      : undefined}
    sendingStage={(id: ChapterId) => sending.get(id)?.stage}
  />
{/if}

{#if box?.kind === "move"}
  {@const { chapter } = box}
  <MoveDialog
    {structure}
    {chapter}
    {onmove}
    onclosed={closed}
    ondone={(
      outcome: MoveDone,
      change: { volume: string; from: string; to: string },
    ) => moved(chapter, outcome, change)}
  />
{:else if box?.kind === "order"}
  {@const { chapter, side, other } = box}
  <OrderDialog
    {structure}
    {volumeId}
    {chapter}
    {side}
    {other}
    {hasScenes}
    {onmove}
    onclosed={closed}
    ondone={(outcome: MoveDone, to: string) =>
      announce(
        outcome,
        chapter.chapter_id,
        t("structure.toast.ordered", { title: chapter.title, chapter: to }),
        () => t("structure.toast.order_undone"),
      )}
  />
{/if}

<style>
  .hint {
    margin: var(--space-1) 0 var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-regular);
    line-height: var(--line-height-secondary);
  }
</style>
