<!-- Danh sách Chương của trang Truyện và trang Quyển trên kho thật (phiếu P-E02). `App.svelte` đưa thành phần này vào
     hai trang của Thư viện; trang giữ dữ liệu, ô tên và liên kết, ở đây chỉ dời Chương. -->
<script lang="ts">
  import { onMount, untrack, type Snippet } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import { navigate } from "../../../app/router";
  import { currentToast, showToast } from "../../shell/toast";
  import { t } from "../../i18n/translate";
  import type { Chapter } from "../../types/gen/Chapter";
  import type { ChapterId } from "../../types/gen/ChapterId";
  import type { ContextId } from "../../types/gen/ContextId";
  import type { DocId } from "../../types/gen/DocId";
  import type { LibVolumeCreateRes } from "../../types/gen/LibVolumeCreateRes";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import ChapterPanel from "./ChapterPanel.svelte";
  import {
    moveSession,
    samePlaces,
    type ChapterSpot,
    type Placed,
    type StoryRead,
  } from "./live-moves";
  import type {
    ChapterKind,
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
  }

  interface Props {
    story: StoryRead["story"];
    chapters: Chapter[];
    library: LibraryCommands;
    // `null`: Chương ngoài Quyển ở trang Truyện, chỉ có Mở và Dời.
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
  }

  let {
    library,
    story,
    chapters,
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
  }: Props = $props();

  // Lệnh chưa trả cách đánh số của loại Chương. Chỉ tính trước được khi mọi Chương cùng loại và số của lõi là một
  // dãy liền; không thì không cho dời, để bước xem trước không ghi số sai.
  const predictable = $derived(
    chapters.every(
      (item, index) =>
        item.kind_id === chapters[0]?.kind_id && item.chapter_no === index + 1,
    ),
  );
  const kinds = $derived<ChapterKind[]>([
    {
      kind_id: chapters[0]?.kind_id ?? "",
      name: t("structure.chapter.kind"),
      counts_in_order: true,
      numbering: "main_seq",
    },
  ]);
  const numbers = $derived(
    new Map(chapters.map((item) => [item.chapter_id, item.chapter_no])),
  );

  // Đổi mỗi khi vị trí kể đổi, không đổi khi chỉ sửa tên.
  let places: readonly Placed[] = [];
  let placesRev = 0;
  const rev = $derived.by(() => {
    const next = chapters.map(({ chapter_id, volume_id }) => ({
      chapter_id,
      volume_id,
    }));
    if (!samePlaces(places, next)) placesRev += 1;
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
      revisions: [],
      progress: [],
      reader_marks: 0,
    })),
    kinds,
    marks_read: false,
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

<ChapterPanel
  {structure}
  {volumeId}
  {numbers}
  {label}
  {empty}
  readOnly={readOnly || !predictable}
  ordering={volumeId !== null}
  onopen={({ doc_id }: StructureChapter) => {
    if (doc_id !== null) open(doc_id);
  }}
  onpreview={opened}
  onmove={move}
  onclosed={() => void closed()}
  onleft={focusHeading}
>
  {#snippet name({ chapter_id }: StructureChapter)}
    {@render title(chapter_id)}
  {/snippet}
</ChapterPanel>
