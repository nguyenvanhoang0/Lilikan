<!-- P03 · Chi tiết Quyển (phiếu P-B03, 16 §3): tên Quyển, Truyện cha và danh sách Chương của Quyển.
     Đổi tên Quyển và Chương tại chỗ (P-B57). Bản thảo đặt trong Quyển sau danh sách Chương (P-B59).
     Bìa Quyển đầu trang xem và đổi được như bìa Truyện (P-B58).
     Quyển không có trong Truyện thì adapter trả `notfound.object`, hiện bằng trạng thái lỗi. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { Chapter } from "../../types/gen/Chapter";
  import type { CoverChange } from "../../types/gen/CoverChange";
  import type { DocId } from "../../types/gen/DocId";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import EditableTitle from "../../ui/basic/EditableTitle.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import type {
    DraftHome,
    LibraryAdapter,
    StoryDetails,
  } from "./library-adapter";
  import type { DraftRef } from "./draft-moves";
  import DraftSection from "./DraftSection.svelte";
  import NewDraftButton from "./NewDraftButton.svelte";
  import CoverField from "./CoverField.svelte";
  import LoadError from "./LoadError.svelte";
  import ChapterList from "./ChapterList.svelte";
  import { chapterCountText } from "./counts";

  interface Props {
    library: LibraryAdapter;
    storyId: StoryId;
    volumeId: VolumeId;
    storyHref: string;
    docHref: (target: DocTarget) => string;
    // Tạo bản thảo trong Quyển rồi mở Studio; lỗi do vỏ hiện (phiếu P-B59).
    newDraft: (home: DraftHome) => void;
    // Mở hộp «Tạo Chương từ bản thảo»; `oncreated` chạy sau khi hộp đóng mà đã tạo (phiếu P-B60).
    draftToChapter: (draft: DraftRef, oncreated: () => void) => void;
    creatingDraft: boolean;
    // Kho chỉ đọc: không đổi tên, không tạo bản thảo được.
    readOnly: boolean;
  }

  let {
    library,
    storyId,
    volumeId,
    storyHref,
    docHref,
    newDraft,
    draftToChapter,
    creatingDraft,
    readOnly,
  }: Props = $props();

  interface Loaded {
    story: StoryDetails;
    // Số thứ tự của Quyển trong Truyện, tính từ 1.
    number: number;
    title: string;
    cover: string | null;
    chapters: Chapter[];
    home: DraftHome;
  }

  let loaded = $state<Loaded | null>(null);
  let error = $state<unknown>(null);
  let attempt = $state(0);
  let backLink = $state<HTMLAnchorElement>();
  // Lượt đọc lại sau khi một bản thảo thành Chương, và chỗ của dòng đó để trả focus.
  let draftsRead = $state.raw<{ focusAt: number | null }>({ focusAt: null });

  async function load(story_id: StoryId, volume_id: VolumeId): Promise<Loaded> {
    const [story, chapters] = await Promise.all([
      library.getStory(story_id),
      library.listChapters(story_id, { kind: "volume", volume_id }),
    ]);
    const index = story.volumes.findIndex(
      (item) => item.volume_id === volume_id,
    );
    const volume = story.volumes[index];
    const home = { context_id: story.context_id, volume_id };
    return {
      story,
      number: index + 1,
      title: volume?.title ?? "",
      cover: volume?.cover_asset_id ?? null,
      chapters,
      home,
    };
  }

  // Giữ trang đang hiện trong lúc đọc, để Quyển đang thu và chỗ cuộn không đổi.
  async function readAgain(index: number) {
    const ids = [storyId, volumeId] as const;
    const current = () => ids[0] === storyId && ids[1] === volumeId;
    try {
      const result = await load(...ids);
      if (!current()) return;
      loaded = result;
      draftsRead = { focusAt: index };
    } catch (received) {
      if (current()) error = received;
    }
  }

  $effect(() => {
    const ids = [storyId, volumeId] as const;
    void attempt;
    let current = true;
    loaded = null;
    error = null;
    load(...ids).then(
      (result) => {
        if (current) loaded = result;
      },
      (received: unknown) => {
        if (current) error = received;
      },
    );
    return () => {
      current = false;
    };
  });

  async function renameVolume(shown: Loaded, opId: OpId, title: string) {
    const renamed = await library.renameVolume(
      opId,
      shown.story.story.story_id,
      volumeId,
      title,
    );
    shown.title = renamed.title;
  }

  async function changeCover(shown: Loaded, opId: OpId, cover: CoverChange) {
    const changed = await library.changeVolumeCover(
      opId,
      shown.story.story.story_id,
      volumeId,
      cover,
    );
    shown.cover = changed.cover_asset_id;
  }

  async function renameChapter(opId: OpId, chapter: Chapter, title: string) {
    const renamed = await library.renameChapter(
      opId,
      storyId,
      chapter.chapter_id,
      title,
    );
    chapter.title = renamed.title;
  }
</script>

<article class="volume">
  {#if error !== null}
    <a class="back" href={storyHref} bind:this={backLink}>
      {t("library.volume.back")}
    </a>
    <h1>{t("library.volume.title")}</h1>
    <LoadError
      {error}
      onretry={() => (attempt += 1)}
      focusFallback={backLink}
    />
  {:else if loaded === null}
    <LoadingState />
  {:else}
    {@const shown = loaded}
    {@const contextId = loaded.story.context_id}
    <a class="back" href={storyHref}>
      {t("library.volume.back_to", {
        title: loaded.story.story.title || t("library.story.untitled"),
      })}
    </a>
    <header>
      <CoverField
        {library}
        storyId={loaded.story.story.story_id}
        target={{
          name: t("library.story.volume_label", { number: loaded.number }),
          parent: loaded.story.story.title || t("library.story.untitled"),
          detail: loaded.title || t("library.story.volume_untitled"),
        }}
        assetId={loaded.cover}
        onchange={(opId: OpId, cover: CoverChange) =>
          changeCover(shown, opId, cover)}
        {readOnly}
      />
      <div class="facts">
        <EditableTitle
          size="page"
          value={loaded.title}
          untitled={t("library.story.volume_untitled")}
          {readOnly}
          onsave={(opId: OpId, title: string) =>
            renameVolume(shown, opId, title)}
        />
        <p class="muted">{chapterCountText(loaded.chapters.length)}</p>
        <NewDraftButton
          label={t("library.draft.new_here")}
          busy={creatingDraft}
          locked={readOnly}
          onclick={() => newDraft(shown.home)}
        />
      </div>
    </header>
    <section aria-labelledby="volume-chapters">
      <h2 id="volume-chapters">{t("library.volume.chapters")}</h2>
      <ChapterList
        chapters={loaded.chapters}
        empty={t("library.volume.chapters_empty")}
        docHref={(docId: DocId) =>
          docHref({ context_id: contextId, doc_id: docId })}
        {readOnly}
        onrename={renameChapter}
      />
    </section>
    {#key draftsRead}
      <DraftSection
        {library}
        home={loaded.home}
        {docHref}
        {readOnly}
        focusAt={draftsRead.focusAt}
        ontochapter={(draft: DraftRef, index: number) =>
          draftToChapter(draft, () => void readAgain(index))}
      />
    {/key}
  {/if}
</article>

<style>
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

  a:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .muted {
    margin: 0;
    color: var(--color-text-muted);
  }
</style>
