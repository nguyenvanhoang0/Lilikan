<!-- P03 · Chi tiết Quyển (phiếu P-B03, 16 §3): tên Quyển, Truyện cha và danh sách Chương của Quyển.
     Đổi tên Quyển và Chương tại chỗ (P-B57). Bản thảo đặt trong Quyển sau danh sách Chương (P-B59).
     Bìa Quyển đầu trang xem và đổi được như bìa Truyện (P-B58).
     Quyển không có trong Truyện thì adapter trả `notfound.object`, hiện bằng trạng thái lỗi. -->
<script lang="ts">
  import { tick, untrack, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import type {
    ArchiveRequest,
    ArchiveResult,
  } from "../../bridge/archive-request";
  import type { Chapter } from "../../types/gen/Chapter";
  import type { ChapterId } from "../../types/gen/ChapterId";
  import type { CoverChange } from "../../types/gen/CoverChange";
  import type { DocId } from "../../types/gen/DocId";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import type { Draft } from "../../types/gen/Draft";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { Volume } from "../../types/gen/Volume";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import { firstPaint } from "../../shell/first-paint.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import EditableTitle from "../../ui/basic/EditableTitle.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import {
    objectMissing,
    type DraftHome,
    type LibraryAdapter,
  } from "./library-adapter";
  import type { ChapterBlock } from "./chapter-block";
  import { StoryReader } from "./story-reader.svelte";
  import type { DraftRef } from "./draft-moves";
  import DraftSection from "./DraftSection.svelte";
  import NewDraftButton from "./NewDraftButton.svelte";
  import CoverField from "./CoverField.svelte";
  import LoadError from "./LoadError.svelte";
  import ChapterList from "./ChapterList.svelte";
  import ChapterName from "./ChapterName.svelte";
  import { chapterCountText } from "./counts";

  interface Props {
    library: LibraryAdapter;
    storyId: StoryId;
    volumeId: VolumeId;
    storyHref: string;
    timelineHref: string;
    // `tl.lin` ở Quyển này; đọc lỗi thì không hiện lối vào (phiếu P-F62).
    timelineEnabled: (volumeId: VolumeId) => Promise<boolean>;
    docHref: (target: DocTarget) => string;
    openDoc: (target: DocTarget) => void;
    // Tạo bản thảo trong Quyển rồi mở Studio; lỗi do vỏ hiện (phiếu P-B59).
    newDraft: (home: DraftHome) => void;
    // Mở hộp «Tạo Chương từ bản thảo»; `oncreated` chạy sau khi hộp đóng mà đã tạo (phiếu P-B60).
    draftToChapter: (draft: DraftRef, oncreated: () => void) => void;
    creatingDraft: boolean;
    // Kho chỉ đọc: không đổi tên, không tạo bản thảo được.
    readOnly: boolean;
    // Danh sách Chương có menu, Dời và thứ tự kể (phiếu P-E02); không truyền thì vẽ `ChapterList`.
    chapterList?: Snippet<[ChapterBlock]>;
    // Tăng khi Truyện vừa đổi từ trang khác, và cách báo ngược lại khi trang này đã gỡ.
    version?: number;
    onchanged?: () => void;
    // Báo đường dẫn của trang cho dải khung cửa sổ; `null` khi chưa đọc xong hoặc rời trang (phiếu P-F63).
    onplace?: (place: string[] | null) => void;
    // Luồng Lưu trữ do vỏ ghép (phiếu P-E33).
    onarchive: (request: ArchiveRequest) => void;
  }

  let {
    library,
    storyId,
    volumeId,
    storyHref,
    timelineHref,
    timelineEnabled,
    docHref,
    openDoc,
    newDraft,
    draftToChapter,
    creatingDraft,
    readOnly,
    chapterList,
    version = 0,
    onchanged = () => undefined,
    onplace = () => undefined,
    onarchive,
  }: Props = $props();

  const paint = firstPaint();
  const reader = new StoryReader({
    part: (known) => paint.part(known),
    library: () => library,
    storyId: () => storyId,
    version: () => version,
    onchanged: () => onchanged(),
    openDoc: (target) => openDoc(target),
  });
  let timelineShown = $state(false);
  $effect(() => {
    let active = true;
    timelineEnabled(volumeId).then(
      (enabled) => {
        if (active) timelineShown = enabled;
      },
      () => undefined,
    );
    return () => {
      active = false;
    };
  });
  const MISSING = objectMissing();
  $effect(() => {
    if (error !== null) paint.finish();
  });
  // Số thứ tự của Quyển trong Truyện tính từ 1; 0 là Quyển không có trong Truyện.
  const number = $derived(
    (reader.loaded?.story.volumes.findIndex(
      (item) => item.volume_id === volumeId,
    ) ?? -1) + 1,
  );
  const loaded = $derived(number > 0 ? reader.loaded : null);
  const volume = $derived(loaded?.story.volumes[number - 1]);
  $effect(() => {
    onplace(
      loaded?.story.story.story_id === storyId && volume !== undefined
        ? [
            loaded.story.story.title || t("library.story.untitled"),
            volume.title || t("library.story.volume_untitled"),
          ]
        : null,
    );
  });
  $effect(() => () => onplace(null));
  const error = $derived(
    // Bản của lần trước có thể chưa có Quyển vừa tạo: đợi đọc lại rồi mới nói là không còn (phiếu P-E79).
    reader.error ??
      (reader.loaded && number === 0
        ? reader.fresh
          ? MISSING
          : reader.staleError
        : null),
  );
  const chapters = $derived(
    loaded?.chapters.filter((item) => item.volume_id === volumeId) ?? [],
  );
  const chaptersById = $derived(
    new Map(chapters.map((item) => [item.chapter_id, item])),
  );
  // Theo giá trị chứ không theo lượt đọc, để khối Bản thảo không đọc lại sau mỗi lần dời Chương.
  const contextId = $derived(loaded?.story.context_id);
  const home = $derived<DraftHome | null>(
    contextId === undefined
      ? null
      : { context_id: contextId, volume_id: volumeId },
  );
  const block = $derived.by((): ChapterBlock | null =>
    loaded === null
      ? null
      : {
          ...loaded,
          ...reader.readerOf(storyId),
          volumeId,
          label: t("library.volume.chapters"),
          empty: t("library.volume.chapters_empty"),
          readOnly,
          name: chapterName,
          open: (docId) => openChapter(docId),
          focusHeading: () => chaptersHeading?.focus(),
        },
  );

  // Quyển vừa rời trang này vào Lưu trữ hoặc bị xóa hẳn: hiện chỗ của nó thay cho câu báo không tìm thấy.
  let left = $state.raw<
    (ArchiveResult & { volumeId: VolumeId; number: number }) | null
  >(null);
  const gone = $derived(
    left?.volumeId === volumeId && number === 0 && reader.error === null
      ? left
      : null,
  );
  const goneText = $derived.by(() => {
    if (!gone) return "";
    if (!gone.archived) return t("archive.volume.gone.ungrouped_empty");
    return gone.count > 0
      ? t("archive.volume.gone.archived_detail_count", { count: gone.count })
      : t("archive.volume.gone.archived_detail");
  });
  let goneSlot = $state<HTMLSpanElement>();
  let menuSlot = $state<HTMLSpanElement>();

  function archiveVolume(volume: Volume) {
    if (!loaded) return;
    const story = loaded.story.story;
    const { refresh } = reader.readerOf(story.story_id);
    const target = { volumeId: volume.volume_id, number };
    onarchive({
      kind: "volume",
      id: volume.volume_id,
      story: { id: story.story_id, title: story.title },
      title: volume.title,
      number,
      volume: null,
      refresh,
      async onarchived(result) {
        left = { ...result, ...target };
        await refresh();
        await tick();
        (goneSlot?.querySelector("button") ?? backLink)?.focus();
      },
      async onundone() {
        await refresh();
        left = null;
        await tick();
        menuSlot?.querySelector("button")?.focus();
      },
    });
  }

  let backLink = $state<HTMLAnchorElement>();
  let chaptersHeading = $state<HTMLHeadingElement>();
  // Lượt đọc lại sau khi một bản thảo thành Chương, và chỗ của dòng đó để trả focus.
  let draftsRead = $state.raw<{ focusAt: number | null }>({ focusAt: null });

  // Truyện vừa đổi từ trang khác thì bản thảo cũng có thể đã rời đi hoặc trở lại.
  let draftsVersion = untrack(() => version);
  $effect(() => {
    if (version === draftsVersion) return;
    draftsVersion = version;
    draftsRead = { focusAt: null };
  });

  // Giữ trang đang hiện trong lúc đọc, để chỗ cuộn không đổi.
  async function readAgain(index: number) {
    await reader.readerOf(storyId).refresh();
    draftsRead = { focusAt: index };
  }

  function archiveDraft(draft: Draft, index: number) {
    if (!loaded) return;
    const shown = storyId;
    const { refresh } = reader.readerOf(shown);
    const again = async () => {
      await refresh();
      if (storyId === shown) draftsRead = { focusAt: index };
    };
    onarchive({
      kind: "doc",
      id: draft.doc_id,
      story: { id: shown, title: loaded.story.story.title },
      title: draft.title || draft.first_line,
      number: null,
      volume: volume ? { number, title: volume.title } : null,
      refresh: again,
      onarchived: again,
      onundone: again,
    });
  }

  function chapterHref(docId: DocId): string {
    return contextId === undefined
      ? ""
      : docHref({ context_id: contextId, doc_id: docId });
  }

  function openChapter(docId: DocId) {
    if (contextId !== undefined)
      openDoc({ context_id: contextId, doc_id: docId });
  }

  const renameVolume = (opId: OpId, title: string) =>
    reader.renameVolume(storyId, volumeId, opId, title);

  const changeCover = (opId: OpId, cover: CoverChange) => {
    const id = volumeId;
    return reader.write(
      storyId,
      (adapter) => adapter.changeVolumeCover(opId, storyId, id, cover),
      ({ story }, { cover_asset_id }) => {
        const volume = story.volumes.find(({ volume_id }) => volume_id === id);
        if (volume) volume.cover_asset_id = cover_asset_id;
      },
    );
  };

  const renameChapter = (opId: OpId, { chapter_id }: Chapter, title: string) =>
    reader.renameChapter(storyId, chapter_id, opId, title);
</script>

{#snippet chapterName(chapterId: ChapterId)}
  {@const chapter = chaptersById.get(chapterId)}
  {#if chapter}
    <ChapterName
      {chapter}
      docHref={chapterHref}
      {readOnly}
      onrename={renameChapter}
    />
  {/if}
{/snippet}

{#snippet goneAction()}
  {#if gone?.view}
    <span bind:this={goneSlot}>
      <Button
        label={t("archive.volume.gone.see_archive")}
        onclick={gone.view}
      />
    </span>
  {/if}
{/snippet}

<article class="volume" class:waiting={!paint.shown}>
  {#if gone}
    {@const name = t("library.story.volume_label", { number: gone.number })}
    <a class="back" href={storyHref} bind:this={backLink}>
      {t("library.volume.back")}
    </a>
    <h1>{name}</h1>
    <EmptyState
      title={t(
        `archive.volume.gone.${gone.archived ? "archived" : "ungrouped"}`,
        { volume: name },
      )}
      description={goneText}
      actions={goneAction}
    />
  {:else if error !== null}
    <a class="back" href={storyHref} bind:this={backLink}>
      {t("library.volume.back")}
    </a>
    <h1>{t("library.volume.title")}</h1>
    <LoadError
      {error}
      onretry={() => reader.retry()}
      focusFallback={backLink}
    />
  {:else if volume === undefined || loaded === null}
    <LoadingState />
  {:else}
    <a class="back" href={storyHref}>
      {t("library.volume.back_to", {
        title: loaded.story.story.title || t("library.story.untitled"),
      })}
    </a>
    {#if reader.staleError !== null}
      <ErrorState error={reader.staleError} onretry={() => reader.retry()} />
    {/if}
    <header>
      <CoverField
        {library}
        storyId={loaded.story.story.story_id}
        target={{
          name: t("library.story.volume_label", { number }),
          parent: loaded.story.story.title || t("library.story.untitled"),
          detail: volume.title || t("library.story.volume_untitled"),
        }}
        assetId={volume.cover_asset_id}
        onchange={changeCover}
        {readOnly}
      />
      <div class="facts">
        <EditableTitle
          size="page"
          value={volume.title}
          untitled={t("library.story.volume_untitled")}
          {readOnly}
          onsave={renameVolume}
        />
        <p class="muted">{chapterCountText(chapters.length)}</p>
        <div class="actions">
          {#if timelineShown}
            <a href={timelineHref}>{t("library.story.timeline")}</a>
          {/if}
          <Button
            label={t("library.story.new_chapter")}
            variant="primary"
            busy={reader.creating !== undefined}
            disabled={readOnly}
            onclick={() => void reader.createChapter(volumeId)}
          />
          <NewDraftButton
            label={t("library.draft.new_here")}
            busy={creatingDraft}
            locked={readOnly}
            onclick={() => home && newDraft(home)}
          />
          <span class="menu" bind:this={menuSlot}>
            <MenuButton
              items={[
                {
                  id: "archive",
                  label: t("archive.volume.archive"),
                  disabled: readOnly,
                },
              ]}
              label={t("archive.volume.menu", {
                volume: t("library.story.volume_label", { number }),
              })}
              onselect={() => archiveVolume(volume)}
            >
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <path d="M6 12h.01M12 12h.01M18 12h.01" />
              </svg>
            </MenuButton>
          </span>
        </div>
        {#if reader.createError}
          <ErrorState error={reader.createError.error} />
        {/if}
      </div>
    </header>
    <section aria-labelledby="volume-chapters">
      <h2 id="volume-chapters" tabindex="-1" bind:this={chaptersHeading}>
        {t("library.volume.chapters")}
      </h2>
      {#if chapterList && block}
        {@render chapterList(block)}
      {:else}
        <ChapterList
          {chapters}
          empty={t("library.volume.chapters_empty")}
          docHref={chapterHref}
          {readOnly}
          onrename={renameChapter}
        />
      {/if}
    </section>
    {#if home}
      {#key draftsRead}
        <DraftSection
          {library}
          {home}
          {docHref}
          {readOnly}
          focusAt={draftsRead.focusAt}
          ontochapter={(draft: DraftRef, index: number) =>
            draftToChapter(draft, () => void readAgain(index))}
          onarchive={archiveDraft}
        />
      {/key}
    {/if}
  {/if}
</article>

<style>
  /* Như trang Truyện: trong suốt chứ không gỡ (phiếu P-E79). */
  .volume.waiting > :not(.back) {
    opacity: 0;
  }

  .volume {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    font-family: var(--font-ui);
    color: var(--color-text);
  }

  /* Bìa trái, thông tin phải (canvas `.sh-hero`), xuống dòng khi hẹp. */
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: var(--space-5);
  }

  .facts {
    display: flex;
    flex: 1 1 calc(var(--space-8) * 4);
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-3);
    min-inline-size: 0;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .menu svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
  }

  h1 {
    margin: 0;
    font-size: var(--font-size-page-title);
    line-height: var(--line-height-page-title);
    overflow-wrap: anywhere;
  }

  h2 {
    margin: 0 0 var(--space-3);
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
  }

  a {
    color: var(--color-accent);
  }

  a:focus-visible,
  h2:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .muted {
    margin: 0;
    color: var(--color-text-muted);
  }
</style>
