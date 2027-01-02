<!-- Trang Quyển: lưu trữ, xóa Chương và cả Quyển (phiếu P-B80; A20 mục 1). Màn chỉ nhận dữ liệu và hàm xử lý qua
     props; phiếu nối lệnh thay nguồn, không sửa màn. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import type { MenuItem } from "../../ui/overlay/menu";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import {
    countAll,
    nextFocus,
    type ArchiveChapter,
    type ArchiveCommand,
    type CommandOutcome,
  } from "./archive";
  import ArchiveDialog from "./ArchiveDialog.svelte";
  import ChapterRows from "./ChapterRows.svelte";
  import type { ChapterCommand } from "./chapter-command";
  import { rangeText, volumeName, volumeShort, withAttached } from "./labels";
  import { offerUndo } from "../../shell/structure-undo";
  import UngroupDialog from "./UngroupDialog.svelte";
  import type { VolumeView } from "./volume-view";

  type Verb = "archive" | "delete";
  type Done = CommandOutcome & { kind: "done" };
  type Box =
    | { kind: "chapter"; chapter: ArchiveChapter; verb: Verb }
    | { kind: "archive_volume" }
    | { kind: "ungroup" };
  // Việc đã hỏng vì kho bận, giữ đủ để làm lại đúng nó.
  type Failed = { chapterId: string; verb: Verb } | "ungroup";

  interface Props {
    // `null`: Truyện không có Quyển này.
    view: VolumeView | null;
    situation: ViewState;
    // Nhánh chính mới lưu trữ được cả Quyển.
    mainBranch: boolean;
    failedChapterId?: string | null;
    onrun: (command: ArchiveCommand) => Promise<CommandOutcome>;
    onpreview: () => void;
    onreopen: () => void;
    // Mở trang Lưu trữ; có ID thì tới đúng hàng đó.
    onarchive: (focusId: string | null) => void;
    onvolume: (volumeId: string) => void;
    onback: () => void;
    // Việc thuộc màn khác: mở, đổi tên, dời, thêm Chương…
    onother: (command: string, chapterId: string | null) => void;
  }

  let {
    view,
    situation,
    mainBranch,
    failedChapterId = null,
    onrun,
    onpreview,
    onreopen,
    onarchive,
    onvolume,
    onback,
    onother,
  }: Props = $props();

  let box = $state.raw<Box | null>(null);
  let failed = $state.raw<Failed | null>(
    untrack(() =>
      failedChapterId === null
        ? null
        : { chapterId: failedChapterId, verb: "archive" },
    ),
  );
  let running = false;
  let root: HTMLElement;
  let list = $state<{ focusChapter: (id: string | null) => boolean }>();

  const readOnly = $derived(situation === "read_only");
  const short = $derived(view ? volumeShort(view.volume.number) : "");
  const story = $derived(view?.story_title ?? "");
  const resume = $derived(
    view?.chapters.find((item) => item.stage === "writing") ??
      view?.chapters[0],
  );
  // Lệnh vừa xong thì Chương đã rời danh sách mà hộp còn đang đóng: giữ bản lúc mở.
  const boxChapter = $derived.by(() => {
    if (box?.kind !== "chapter") return null;
    const { chapter } = box;
    return view?.chapters.find((item) => item.id === chapter.id) ?? chapter;
  });
  const volumeMenu = $derived<MenuItem[]>([
    {
      id: "rename",
      label: t("archive.volume.rename"),
      disabled: readOnly,
    },
    { id: "cover", label: t("archive.volume.cover"), disabled: readOnly },
    { id: "export", label: t("archive.volume.export") },
    ...(mainBranch
      ? [
          {
            id: "archive",
            label: t("archive.volume.archive"),
            disabled: readOnly,
            separatorBefore: true,
          },
        ]
      : []),
    {
      id: "delete",
      label: t("archive.volume.delete"),
      disabled: readOnly,
      danger: true,
      separatorBefore: true,
    },
  ]);

  // Hoàn tác vẫn chạy khi đã rời màn, chỉ không còn chỗ để đưa focus tới.
  let mounted = true;
  onMount(() => () => (mounted = false));

  // Dòng đã rời danh sách thì về ⋯ của Quyển; Quyển cũng đã rời thì về nút của khối thay thế.
  async function focusChapter(id: string | null): Promise<void> {
    await tick();
    if (!mounted || list?.focusChapter(id)) return;
    root
      .querySelector<HTMLElement>(
        "[data-volume-menu] button, [data-gone] button",
      )
      ?.focus();
  }

  function announce(
    ids: readonly string[],
    outcome: Done,
    text: { message: string; undone: string },
    after: { focus: string | null; view: string | null; back: string | null },
  ): void {
    failed = null;
    const { undo } = outcome;
    const { view: target } = after;
    const runUndo = async () => {
      await undo?.();
      showToast({ message: text.undone });
      await focusChapter(after.back);
    };
    const notice = {
      message: text.message,
      ...(target === null ? {} : { onview: () => onarchive(target) }),
    };
    if (undo) offerUndo(null, notice, runUndo, ids);
    else showToast(notice);
    void focusChapter(after.focus);
  }

  function chapterDone(
    chapter: ArchiveChapter,
    seen: VolumeView,
    verb: Verb,
    outcome: Done,
  ): void {
    const name = withAttached(chapter.label, countAll(chapter.attached));
    announce(
      [chapter.id],
      outcome,
      {
        message: t(
          verb === "delete"
            ? "archive.toast.deleted"
            : "archive.toast.archived",
          { name },
        ),
        undone: t("archive.toast.chapter_undone", {
          number: chapter.number,
          volume: volumeShort(seen.volume.number),
        }),
      },
      {
        focus: mounted
          ? nextFocus(seen.chapters, view?.chapters ?? [], chapter.id)
          : null,
        view: chapter.id,
        back: chapter.id,
      },
    );
  }

  // Chương có mục đi kèm thì xem trước; không có gì đi kèm thì đi ngay, có Hoàn tác.
  async function removeChapter(id: string, verb: Verb): Promise<void> {
    const seen = view;
    const chapter = seen?.chapters.find((item) => item.id === id);
    if (!seen || !chapter || readOnly || running) return;
    if (chapter.attached.length > 0) {
      box = { kind: "chapter", chapter, verb };
      return;
    }
    running = true;
    const outcome = await onrun({ kind: "archive", id });
    running = false;
    if (outcome.kind === "busy") failed = { chapterId: id, verb };
    else chapterDone(chapter, seen, verb, outcome);
  }

  function ungroupDone(seen: VolumeView, outcome: Done): void {
    const numbers = seen.chapters.map(({ number }) => number);
    const values = {
      volume: volumeShort(seen.volume.number),
      range: rangeText(numbers),
      count: numbers.length,
    };
    const suffix = numbers.length > 0 ? "_chapters" : "";
    announce(
      [seen.volume.id],
      outcome,
      {
        message: t(`archive.toast.ungrouped${suffix}`, values),
        undone: t(`archive.toast.ungroup_undone${suffix}`, values),
      },
      { focus: null, view: null, back: null },
    );
  }

  async function removeVolume(): Promise<void> {
    if (!view || readOnly || running) return;
    if (!view.empty) {
      box = { kind: "ungroup" };
      return;
    }
    const seen = view;
    running = true;
    const outcome = await onrun({ kind: "ungroup", id: seen.volume.id });
    running = false;
    if (outcome.kind === "busy") failed = "ungroup";
    else ungroupDone(seen, outcome);
  }

  function archiveVolumeDone(seen: VolumeView, outcome: Done): void {
    const members = [...seen.chapters, ...seen.drafts].map(({ id }) => id);
    announce(
      [seen.volume.id, ...members],
      outcome,
      {
        message: t("archive.toast.archived", {
          name: withAttached(volumeName(seen.volume), members.length),
        }),
        undone: t("archive.toast.volume_undone", {
          volume: volumeShort(seen.volume.number),
          story: seen.story_title,
        }),
      },
      { focus: null, view: seen.volume.id, back: null },
    );
  }

  // Việc báo sau khi hộp đóng, giữ theo dữ liệu lúc bấm nút chính: lệnh chạy xong thì `view` đã khác.
  let afterBox: ((outcome: Done) => void) | undefined;

  function submit(
    command: ArchiveCommand,
    done: (seen: VolumeView, outcome: Done) => void,
  ): Promise<CommandOutcome> {
    const seen = view;
    afterBox = (outcome) => {
      if (seen) done(seen, outcome);
    };
    return onrun(command);
  }

  function retry(): void {
    const work = failed;
    failed = null;
    if (work === "ungroup") void removeVolume();
    else if (work) void removeChapter(work.chapterId, work.verb);
  }

  function runVolume(command: string): void {
    if (command === "archive") box = { kind: "archive_volume" };
    else if (command === "delete") void removeVolume();
    else onother(command, null);
  }

  function runChapter(command: ChapterCommand, id: string): void {
    if (command === "archive" || command === "delete")
      void removeChapter(id, command);
    else onother(command, id);
  }

  const goneText = $derived.by(() => {
    if (!view) return "";
    const { chapters, drafts } = view.released;
    if (view.presence === "archived")
      return view.along > 0
        ? t("archive.volume.gone.archived_detail_count", { count: view.along })
        : t("archive.volume.gone.archived_detail");
    if (view.presence === "purged")
      return t("archive.volume.gone.purged_detail");
    const parts = [
      ...(chapters.length > 0
        ? [
            t("archive.volume.gone.ungrouped_chapters", {
              range: rangeText(chapters),
              story,
            }),
          ]
        : []),
      ...(drafts > 0 ? [t("archive.volume.gone.ungrouped_drafts")] : []),
    ];
    return parts.join(" ") || t("archive.volume.gone.ungrouped_empty");
  });
</script>

{#snippet goneAction()}
  {#if view?.presence === "archived"}
    {@const { id } = view.volume}
    <Button
      label={t("archive.volume.gone.see_archive")}
      onclick={() => onarchive(id)}
    />
  {:else if view?.fallback}
    {@const { id, number } = view.fallback}
    <Button
      label={t("archive.volume.gone.go_volume", {
        volume: volumeShort(number),
      })}
      onclick={() => onvolume(id)}
    />
  {:else}
    <Button label={t("archive.volume.gone.go_back")} onclick={onback} />
  {/if}
{/snippet}

<article bind:this={root}>
  <p class="crumb">{t("archive.crumb.library", { story })}</p>
  {#if failed}
    <ViewStateNotice state="busy" onretry={retry} />
  {:else if situation !== "busy"}
    <ViewStateNotice state={situation} {onreopen} />
  {/if}
  {#if situation === "loading"}
    <LoadingState />
  {:else if situation === "locked"}
    <!-- Chưa đọc được kho: chỉ có dải báo ở trên. -->
  {:else if !view}
    <p>{t("archive.volume.missing")}</p>
  {:else if view.presence !== "active"}
    <div data-gone>
      <EmptyState
        level={2}
        title={t(`archive.volume.gone.${view.presence}`, { volume: short })}
        description={goneText}
        actions={goneAction}
      />
    </div>
  {:else}
    <header>
      <div>
        <h1>{volumeName(view.volume)}</h1>
        <p class="summary">
          {view.drafts.length > 0
            ? t("archive.volume.summary_drafts", {
                chapters: view.chapters.length,
                drafts: view.drafts.length,
              })
            : t("archive.volume.summary", { chapters: view.chapters.length })}
          {#if view.volume.edited}
            · {t("archive.volume.edited", { day: view.volume.edited })}
          {/if}
        </p>
      </div>
      <div class="actions">
        {#if resume}
          {@const { id, number } = resume}
          <Button
            variant="primary"
            label={t("archive.volume.resume", { number })}
            onclick={() => onother("open", id)}
          />
        {/if}
        {#snippet plus()}
          <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg>
        {/snippet}
        <Button
          icon={plus}
          label={t("archive.volume.add_chapter")}
          disabled={readOnly}
          onclick={() => onother("add_chapter", null)}
        />
        <Button
          label={t("archive.volume.open_archive")}
          onclick={() => onarchive(null)}
        />
        <span data-volume-menu>
          <MenuButton
            items={volumeMenu}
            label={t("archive.volume.menu", { volume: short })}
            onselect={runVolume}
          >
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M6 12h.01M12 12h.01M18 12h.01" />
            </svg>
          </MenuButton>
        </span>
      </div>
    </header>
    {#if view.chapters.length + view.drafts.length === 0}
      <p class="summary">{t("archive.volume.empty")}</p>
    {:else}
      <ChapterRows
        bind:this={list}
        label={t("archive.volume.list", { volume: short })}
        chapters={view.chapters}
        drafts={view.drafts}
        {readOnly}
        onselect={runChapter}
      />
      <p class="summary">{t("archive.volume.hint")}</p>
    {/if}
  {/if}
</article>

{#if view && box}
  {@const { id: volumeId } = view.volume}
  {#if box.kind === "ungroup"}
    <UngroupDialog
      {view}
      canArchive={mainBranch}
      onarchive={() => (box = { kind: "archive_volume" })}
      onopened={onpreview}
      onsubmit={() => submit({ kind: "ungroup", id: volumeId }, ungroupDone)}
      onclosed={() => (box = null)}
      ondone={(outcome: Done) => afterBox?.(outcome)}
    />
  {:else if box.kind === "archive_volume"}
    <ArchiveDialog
      {view}
      chapter={null}
      verb="archive"
      onopened={onpreview}
      onsubmit={() =>
        submit({ kind: "archive", id: volumeId }, archiveVolumeDone)}
      onclosed={() => (box = null)}
      ondone={(outcome: Done) => afterBox?.(outcome)}
    />
  {:else if boxChapter}
    {@const chapter = boxChapter}
    {@const { verb } = box}
    <ArchiveDialog
      {view}
      {chapter}
      {verb}
      onopened={onpreview}
      onsubmit={() => {
        const seen = { chapter, verb };
        return submit({ kind: "archive", id: chapter.id }, (volume, outcome) =>
          chapterDone(seen.chapter, volume, seen.verb, outcome),
        );
      }}
      onclosed={() => (box = null)}
      ondone={(outcome: Done) => afterBox?.(outcome)}
    />
  {/if}
{/if}

<style>
  article {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .crumb,
  .summary {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: var(--space-4);
  }

  header > div:first-child {
    flex: 1;
    min-inline-size: calc(var(--space-8) * 4);
  }

  h1 {
    margin: 0;
    font-family: var(--font-writing);
    font-size: var(--font-size-page-title);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-page-title);
    overflow-wrap: anywhere;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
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

  [data-volume-menu] svg {
    stroke-width: 2.4;
  }
</style>
