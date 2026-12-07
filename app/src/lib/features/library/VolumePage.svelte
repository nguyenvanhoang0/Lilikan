<!-- P03 · Chi tiết Quyển (phiếu P-B03, 16 §3): tên Quyển, Truyện cha và danh sách Chương của Quyển.
     Quyển không có trong Truyện thì adapter trả `notfound.object`, hiện bằng trạng thái lỗi. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { Chapter } from "../../types/gen/Chapter";
  import type { DocId } from "../../types/gen/DocId";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import type { LibraryAdapter, StoryDetails } from "./library-adapter";
  import LoadError from "./LoadError.svelte";
  import ChapterList from "./ChapterList.svelte";
  import { chapterCountText } from "./counts";

  interface Props {
    library: LibraryAdapter;
    storyId: StoryId;
    volumeId: VolumeId;
    storyHref: string;
    docHref: (target: DocTarget) => string;
  }

  let { library, storyId, volumeId, storyHref, docHref }: Props = $props();

  interface Loaded {
    story: StoryDetails;
    title: string;
    chapters: Chapter[];
  }

  let loaded = $state<Loaded | null>(null);
  let error = $state<unknown>(null);
  let attempt = $state(0);
  let backLink = $state<HTMLAnchorElement>();

  async function load(story_id: StoryId, volume_id: VolumeId): Promise<Loaded> {
    const [story, chapters] = await Promise.all([
      library.getStory(story_id),
      library.listChapters(story_id, { kind: "volume", volume_id }),
    ]);
    const volume = story.volumes.find((item) => item.volume_id === volume_id);
    return { story, title: volume?.title ?? "", chapters };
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
    {@const contextId = loaded.story.context_id}
    <a class="back" href={storyHref}>
      {t("library.volume.back_to", {
        title: loaded.story.story.title || t("library.story.untitled"),
      })}
    </a>
    <header>
      <h1>{loaded.title}</h1>
      <p class="muted">{chapterCountText(loaded.chapters.length)}</p>
    </header>
    <section aria-labelledby="volume-chapters">
      <h2 id="volume-chapters">{t("library.volume.chapters")}</h2>
      <ChapterList
        chapters={loaded.chapters}
        empty={t("library.volume.chapters_empty")}
        docHref={(docId: DocId) =>
          docHref({ context_id: contextId, doc_id: docId })}
      />
    </section>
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
