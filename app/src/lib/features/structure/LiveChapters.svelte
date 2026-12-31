<!-- Danh sách Chương của trang Truyện và trang Quyển trên kho thật (phiếu P-E02). `App.svelte` đưa thành phần này vào
     hai trang của Thư viện; trang giữ dữ liệu, ô tên và liên kết, ở đây chỉ dời Chương. -->
<script lang="ts">
  import { onMount, tick, untrack, type Snippet } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import { navigate } from "../../../app/router";
  import { paintPart } from "../../shell/first-paint.svelte";
  import { currentToast, showToast } from "../../shell/toast";
  import { t } from "../../i18n/translate";
  import type { ArchiveRequest } from "../../bridge/archive-request";
  import type { ScopeFeatures } from "../../bridge/scope-features";
  import Button from "../../ui/basic/Button.svelte";
  import type { Chapter } from "../../types/gen/Chapter";
  import type { ChapterId } from "../../types/gen/ChapterId";
  import type { ContextId } from "../../types/gen/ContextId";
  import type { DocId } from "../../types/gen/DocId";
  import type { LibChaptersMoveReq } from "../../types/gen/LibChaptersMoveReq";
  import type { LibChaptersMoveRes } from "../../types/gen/LibChaptersMoveRes";
  import type { LibProgressConfirmReq } from "../../types/gen/LibProgressConfirmReq";
  import type { LibVolumeCreateRes } from "../../types/gen/LibVolumeCreateRes";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import ChapterPanel from "./ChapterPanel.svelte";
  import GatherDialog from "./GatherDialog.svelte";
  import { volumeLabel } from "./labels";
  import { gatherSession } from "./live-gather";
  import { stageFields, stageSession } from "./live-stages";
  import type { StageCommand, StageUndo } from "./stages";
  import { offerUndo } from "./undo-toast";
  import {
    moveSession,
    samePlaces,
    type ChapterSpot,
    type Placed,
    type StoryRead,
  } from "./live-moves";
  import type {
    ChapterKind,
    MoveDone,
    MoveOutcome,
    MoveRequest,
    Structure,
    StructureChapter,
  } from "./structure";

  interface StoryHome {
    readonly story_id: StoryId;
    readonly context_id: ContextId;
  }

  interface LibraryCommands {
    listDrafts(
      home: { context_id: ContextId; volume_id: VolumeId | null },
      offset: number,
    ): Promise<{ total: number }>;
    createVolume(opId: OpId, storyId: StoryId): Promise<LibVolumeCreateRes>;
    deleteEmptyVolume(
      opId: OpId,
      home: StoryHome,
      volumeId: VolumeId,
    ): Promise<boolean>;
    moveChapter(
      opId: OpId,
      home: StoryHome,
      chapterId: ChapterId,
      to: ChapterSpot,
    ): Promise<unknown>;
    moveChapters(req: LibChaptersMoveReq): Promise<LibChaptersMoveRes>;
    undoMoveChapters(opId: OpId, moveOpId: OpId): Promise<unknown>;
    confirmStage(req: LibProgressConfirmReq): Promise<unknown>;
    undoStage(progressId: string): Promise<unknown>;
  }

  interface Props {
    story: StoryRead["story"];
    chapters: Chapter[];
    stamp: string | null;
    stages: StoryRead["stages"];
    library: LibraryCommands;
    // Đọc `lib.pub` theo Quyển hoặc Truyện của danh sách.
    features: Pick<ScopeFeatures, "isEnabled">;
    // `null`: Chương ngoài Quyển ở trang Truyện.
    volumeId: VolumeId | null;
    label: string;
    empty: string;
    readOnly: boolean;
    name: Snippet<[ChapterId]>;
    open: (docId: DocId) => void;
    read: () => Promise<StoryRead>;
    show: (read: StoryRead) => void;
    refresh: () => Promise<void>;
    focusHeading: () => void;
    // Luồng Lưu trữ do vỏ ghép (phiếu P-E33).
    onarchive: (request: ArchiveRequest) => void;
    // Tiêu đề khối Chương ngoài Quyển, để nút Gom nằm cùng hàng (A21 mục 2).
    heading?: Snippet;
  }

  let {
    library,
    features,
    story,
    chapters,
    stamp,
    stages,
    volumeId,
    label,
    empty,
    readOnly,
    name: title,
    open,
    read,
    show,
    refresh,
    focusHeading,
    onarchive,
    heading,
  }: Props = $props();

  // Có cách đánh số của các loại thì tính trước được mọi Chương. Đọc nhãn lỗi thì chỉ tính được khi mọi Chương cùng
  // loại và số của lõi là một dãy liền; không thì không cho dời, để bước xem trước không ghi số sai.
  const predictable = $derived(
    stages !== null ||
      chapters.every(
        (item, index) =>
          item.kind_id === chapters[0]?.kind_id &&
          item.chapter_no === index + 1,
      ),
  );
  const kinds = $derived<ChapterKind[]>(
    stages?.kinds.map((kind) => ({
      ...kind,
      numbering: kind.numbering as ChapterKind["numbering"],
    })) ?? [
      {
        kind_id: chapters[0]?.kind_id ?? "",
        name: t("structure.chapter.kind"),
        counts_in_order: true,
        numbering: "main_seq",
      },
    ],
  );
  const stagesOf = $derived(
    new Map(stages?.chapters.map((item) => [item.chapter_id, item])),
  );
  const numbers = $derived(
    new Map(chapters.map((item) => [item.chapter_id, item.chapter_no])),
  );

  // Đổi mỗi khi vị trí kể đổi, không đổi khi chỉ sửa tên.
  let places: readonly Placed[] = [];
  let placesStamp: string | null = null;
  let placesRev = 0;
  const rev = $derived.by(() => {
    const next = chapters.map(({ chapter_id, volume_id }) => ({
      chapter_id,
      volume_id,
    }));
    // Dấu của lõi còn đổi khi Chương rời đi rồi về đúng chỗ.
    if (stamp !== placesStamp || !samePlaces(places, next)) placesRev += 1;
    placesStamp = stamp;
    places = next;
    return placesRev;
  });

  // Quyển không tên, không bìa, không Chương; còn bản thảo thì hỏi lúc mở hộp.
  const withDrafts = new SvelteSet<VolumeId>();
  const blankVolumes = $derived.by(() => {
    const used = new Set(chapters.map((item) => item.volume_id));
    return story.volumes.filter(
      (item) =>
        item.title === "" &&
        item.cover_asset_id === null &&
        !used.has(item.volume_id),
    );
  });

  const structure = $derived<Structure>({
    rev,
    story_title: story.story.title || t("structure.story.untitled"),
    branch_title: "",
    volumes: story.volumes,
    chapters: chapters.map((item) => ({
      chapter_id: item.chapter_id,
      volume_id: item.volume_id,
      kind_id: item.kind_id,
      title: item.title || t("structure.chapter.untitled"),
      doc_id: item.doc_id,
      word_count: null,
      note: "",
      ...stageFields(stagesOf.get(item.chapter_id)),
      reader_marks: 0,
    })),
    kinds,
    progress_read: stages !== null,
    reader_marks_read: false,
    empty_volume_id:
      blankVolumes.find((item) => !withDrafts.has(item.volume_id))?.volume_id ??
      null,
  });

  async function readDrafts(): Promise<void> {
    const { context_id } = story;
    await Promise.all(
      blankVolumes.map(async ({ volume_id }) => {
        try {
          const { total } = await library.listDrafts(
            { context_id, volume_id },
            0,
          );
          if (total > 0) withDrafts.add(volume_id);
        } catch {
          // Chưa biết thì coi là Quyển trống: hộp không mời tạo thêm Quyển.
        }
      }),
    );
  }

  // Giữ hàm của Truyện đang xem: Hoàn tác có thể chạy khi trang đã sang Truyện khác hoặc đã gỡ.
  function newSession() {
    const home = {
      story_id: story.story.story_id,
      context_id: story.context_id,
    };
    const commands = library;
    return {
      refresh,
      storyId: home.story_id,
      ...moveSession({
        read,
        show,
        refresh,
        moveChapter: (opId, id, to) => commands.moveChapter(opId, home, id, to),
        createVolume: (opId) => commands.createVolume(opId, home.story_id),
        deleteEmptyVolume: (opId, id) =>
          commands.deleteEmptyVolume(opId, home, id),
      }),
    };
  }

  async function closed(): Promise<void> {
    const current = session;
    // MoveSteps báo thành công ngay trước onclosed. Chỉ giữ Hoàn tác của lượt
    // đó nếu thông báo chưa bị dùng, đóng hay thay trong lúc đọc kho.
    const notice = currentToast();
    const onundo = result === "done" ? notice?.onundo : undefined;
    const volumeId = await current.close(result === "failed");
    if (
      volumeId === null ||
      !mounted ||
      session !== current ||
      currentToast() !== notice
    )
      return;
    showToast({
      ...(onundo ? { onundo } : {}),
      message: t("structure.toast.empty_volume"),
      viewLabel: t("structure.toast.open_volume"),
      onview: () =>
        navigate({ page: "volume", storyId: current.storyId, volumeId }),
    });
  }

  function newGather() {
    const home = {
      story_id: story.story.story_id,
      context_id: story.context_id,
    };
    const commands = library;
    return gatherSession({
      read,
      show,
      refresh,
      moveChapters: (batch) =>
        commands.moveChapters({ ...home, ...batch, moves: [...batch.moves] }),
      undoMoveChapters: (opId, moveOpId) =>
        commands.undoMoveChapters(opId, moveOpId),
    });
  }

  // Theo giá trị, để lượt đọc lại Truyện không đọc lại tính năng. Chưa biết thì coi là bật: hai nhãn đăng mờ.
  const storyId = $derived(story.story.story_id);
  let pubEnabled = $state(true);
  const settlePub = paintPart();
  $effect(() => {
    let active = true;
    features
      .isEnabled(
        volumeId === null
          ? { kind: "story", id: storyId }
          : { kind: "volume", id: volumeId },
        "lib.pub",
      )
      .then(
        (enabled) =>
          settlePub(() => {
            if (active) pubEnabled = enabled;
          }),
        () =>
          settlePub(() => {
            if (active) pubEnabled = true;
          }),
      );
    return () => (active = false);
  });

  function stageCommands() {
    const commands = library;
    return stageSession(
      {
        read,
        show,
        refresh,
        confirmStage: (req) => commands.confirmStage(req),
        undoStage: (progressId) => commands.undoStage(progressId),
      },
      story.context_id,
    );
  }

  // Giữ kho và Truyện lúc bấm: Hoàn tác có thể chạy khi trang đã sang Truyện khác.
  async function setStage(
    id: ChapterId,
    commands: readonly StageCommand[],
  ): Promise<StageUndo | void> {
    const { confirm, undo } = stageCommands();
    const [command] = commands;
    const language = stagesOf.get(id)?.language_tag;
    if (command?.kind !== "confirm" || !language)
      throw new TypeError("Chapter has no main document to label");
    await confirm(id, language, command);
    return (before) => undo(before, command.progress_id);
  }

  // Nút Thử lại mất đi khi đọc xong thì đưa focus về tiêu đề khối.
  async function readStages(): Promise<void> {
    await refresh();
    await tick();
    if (mounted && stages !== null) focusHeading();
  }

  let gathering = $state(false);
  let gatherSlot = $state<HTMLSpanElement>();
  let gather = untrack(newGather);
  let gatherResult: MoveOutcome["kind"] | null = null;

  async function openGather(): Promise<void> {
    gather = newGather();
    gatherResult = null;
    withDrafts.clear();
    gathering = true;
    await tick();
    void readDrafts();
  }

  async function moveGathered(request: MoveRequest): Promise<MoveOutcome> {
    if (request.expected_rev !== rev || stamp === null)
      return { kind: "stale" };
    const readAgain = refresh;
    const outcome = await gather(request, stamp);
    gatherResult = outcome.kind;
    if (outcome.kind === "stale") void readDrafts();
    if (outcome.kind === "failed" && !mounted) void readAgain();
    return outcome;
  }

  // Lượt gom lỗi có thể đã ghi, nên đóng hộp thì đọc lại.
  function gatherClosed(): void {
    gathering = false;
    if (gatherResult === "failed") void refresh();
  }

  // Còn gom tiếp được thì về nút Gom, không thì về tiêu đề khối.
  async function focusGather(): Promise<void> {
    await tick();
    if (!mounted) return;
    const button = gatherSlot?.querySelector("button");
    if (button && !button.disabled) button.focus();
    else focusHeading();
  }

  function gathered(
    outcome: MoveDone,
    { count, volume: chosen }: { count: number; volume: string },
  ): void {
    const reused = outcome.reused_volume_id;
    const known =
      reused !== undefined &&
      story.volumes.some((item) => item.volume_id === reused);
    const volume =
      reused === undefined
        ? chosen
        : known
          ? volumeLabel(structure, reused)
          : t("structure.volume.reused");
    void focusGather();
    offerUndo(
      outcome,
      t("structure.toast.gathered", { count, volume }),
      (undone) =>
        undone === "volume_removed"
          ? t("structure.toast.gather_undone_new", { volume })
          : undone === "volume_kept"
            ? t("structure.toast.gather_undone_kept", { volume })
            : t("structure.toast.gather_undone"),
      focusGather,
    );
  }

  let panel = $state<{ focusChapter: (id: ChapterId) => Promise<void> }>();

  function archiveChapter({ chapter_id }: StructureChapter): void {
    const rows = chapters.filter((item) => item.volume_id === volumeId);
    const index = rows.findIndex((item) => item.chapter_id === chapter_id);
    const chapter = rows[index];
    if (!chapter) return;
    const at = story.volumes.findIndex((item) => item.volume_id === volumeId);
    const volume = story.volumes[at];
    // Focus sang dòng kế; hết dòng thì `ChapterPanel` đưa về tiêu đề khối.
    const next = (rows[index + 1] ?? rows[index - 1])?.chapter_id ?? chapter_id;
    const readAgain = refresh;
    const showAt = async (id: ChapterId) => {
      await readAgain();
      if (mounted) await panel?.focusChapter(id);
    };
    onarchive({
      kind: "chapter",
      id: chapter_id,
      story: { id: story.story.story_id, title: story.story.title },
      title: chapter.title,
      number: chapter.chapter_no,
      volume: volume ? { number: at + 1, title: volume.title } : null,
      refresh: readAgain,
      onarchived: () => showAt(next),
      onundone: () => showAt(chapter_id),
    });
  }

  let session = untrack(newSession);
  let result: MoveOutcome["kind"] | null = null;
  let mounted = true;
  onMount(() => () => (mounted = false));

  function opened(): void {
    session = newSession();
    result = null;
    withDrafts.clear();
    void readDrafts();
  }

  async function move(request: MoveRequest): Promise<MoveOutcome> {
    if (request.expected_rev !== rev) return { kind: "stale" };
    const { submit, refresh: readAgain } = session;
    const outcome = await submit(request, chapters);
    result = outcome.kind;
    if (outcome.kind === "stale") void readDrafts();
    // Trang đã gỡ thì không còn lượt đóng hộp nào để đọc lại.
    if (result === "failed" && !mounted) void readAgain();
    return outcome;
  }
</script>

{#if heading}
  <div class="head">
    {@render heading()}
    {#if chapters.some((item) => item.volume_id === null)}
      <span bind:this={gatherSlot}>
        <Button
          label={t("structure.page.gather")}
          disabled={readOnly || !predictable}
          onclick={() => void openGather()}
        />
      </span>
    {/if}
  </div>
{/if}

{#if stages === null && chapters.some((item) => item.volume_id === volumeId)}
  <div class="unread">
    <p role="alert">{t("structure.stage.unread")}</p>
    <Button
      label={t("ui.basic.error_state.retry")}
      onclick={() => void readStages()}
    />
  </div>
{/if}

<ChapterPanel
  bind:this={panel}
  onarchive={archiveChapter}
  {structure}
  {volumeId}
  {numbers}
  {label}
  {empty}
  readOnly={readOnly || !predictable}
  lockReason={readOnly
    ? t("structure.row.read_only")
    : t("structure.row.no_numbering")}
  onopen={({ doc_id }: StructureChapter) => {
    if (doc_id !== null) open(doc_id);
  }}
  onpreview={opened}
  onmove={move}
  onclosed={() => void closed()}
  onleft={focusHeading}
  {pubEnabled}
  onstage={stages === null ? undefined : setStage}
>
  {#snippet name({ chapter_id }: StructureChapter)}
    {@render title(chapter_id)}
  {/snippet}
</ChapterPanel>

{#if gathering}
  <GatherDialog
    {structure}
    onmove={moveGathered}
    onclosed={gatherClosed}
    ondone={gathered}
  />
{/if}

<style>
  .head,
  .unread {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2) var(--space-3);
  }

  .head {
    margin-block-end: var(--space-3);
  }

  .head :global(h2) {
    margin: 0;
  }

  .unread {
    justify-content: flex-start;
    margin-block-end: var(--space-2);
  }

  .unread p {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }
</style>
