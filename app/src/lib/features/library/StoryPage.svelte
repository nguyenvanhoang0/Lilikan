<!-- P02 · Chi tiết Truyện (phiếu P-B03, 16 §3): bìa, tên, thể loại, tổng Chương và chữ, Chương ngoài
     Quyển và các Quyển mở sẵn kèm Chương của từng Quyển. Đọc qua `LibraryAdapter`. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { LibraryAdapter, StoryDetails } from "../../samples";
  import type { Chapter } from "../../samples/workspace";
  import { KIND } from "../../types/gen/codes";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import LoadError from "./LoadError.svelte";
  import ChapterList from "./ChapterList.svelte";
  import { chapterCountText, volumeCountText, wordCountText } from "./counts";

  interface Props {
    library: LibraryAdapter;
    storyId: StoryId;
    libraryHref: string;
    volumeHref: (volumeId: VolumeId) => string;
  }

  let { library, storyId, libraryHref, volumeHref }: Props = $props();

  interface Loaded {
    story: StoryDetails;
    outside: Chapter[];
    volumes: { volume: StoryDetails["volumes"][number]; chapters: Chapter[] }[];
  }

  let loaded = $state<Loaded | null>(null);
  let error = $state<unknown>(null);
  let attempt = $state(0);
  let backLink = $state<HTMLAnchorElement>();

  async function load(id: StoryId): Promise<Loaded> {
    const [story, outside] = await Promise.all([
      library.getStory(id),
      library.listChapters({ kind: "outside_volume", story_id: id }),
    ]);
    const volumes = await Promise.all(
      story.volumes.map(async (volume) => ({
        volume,
        chapters: await library.listChapters({
          kind: KIND.volume,
          story_id: id,
          volume_id: volume.volume_id,
        }),
      })),
    );
    return { story, outside, volumes };
  }

  $effect(() => {
    const id = storyId;
    void attempt;
    let current = true;
    loaded = null;
    error = null;
    load(id).then(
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

<article class="story">
  <a class="back" href={libraryHref} bind:this={backLink}>
    {t("library.story.back")}
  </a>

  {#if error !== null}
    <h1>{t("library.story.title")}</h1>
    <LoadError
      {error}
      onretry={() => (attempt += 1)}
      focusFallback={backLink}
    />
  {:else if loaded === null}
    <LoadingState />
  {:else}
    {@const story = loaded.story}
    <header class="head">
      {#if story.cover}
        <img class="cover" src={story.cover.src} alt="" />
      {:else}
        <span class="cover placeholder" aria-hidden="true"></span>
      {/if}
      <div class="facts">
        <h1>{story.title}</h1>
        <dl>
          <dt>{t("library.story.genre")}</dt>
          <dd>{story.genre ?? t("library.story.genre_unset")}</dd>
          <dt>{t("library.story.totals")}</dt>
          <dd>
            {t("library.story.totals_value", {
              volumes: volumeCountText(story.volumes.length),
              chapters: chapterCountText(story.chapter_count),
              words: wordCountText(story.word_count),
            })}
          </dd>
        </dl>
        {#if story.description}
          <p class="description">{story.description}</p>
        {/if}
      </div>
    </header>

    <section aria-labelledby="story-outside">
      <h2 id="story-outside">{t("library.story.outside_volume")}</h2>
      <ChapterList
        chapters={loaded.outside}
        empty={t("library.story.outside_volume_empty")}
      />
    </section>

    <section aria-labelledby="story-volumes">
      <h2 id="story-volumes">{t("library.story.volumes")}</h2>
      {#if loaded.volumes.length === 0}
        <p class="muted">{t("library.story.volumes_empty")}</p>
      {:else}
        {#each loaded.volumes as { volume, chapters } (volume.volume_id)}
          <details class="volume" open>
            <summary>
              <span class="volume-title">{volume.title}</span>
              <span class="muted">{chapterCountText(chapters.length)}</span>
            </summary>
            <ChapterList
              {chapters}
              empty={t("library.volume.chapters_empty")}
            />
            <a href={volumeHref(volume.volume_id)}>
              {t("library.story.open_volume", { title: volume.title })}
            </a>
          </details>
        {/each}
      {/if}
    </section>
  {/if}
</article>

<style>
  .story {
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

  a:focus-visible,
  summary:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-5);
  }

  .cover {
    inline-size: calc(var(--space-8) * 3);
    aspect-ratio: 2 / 3;
    object-fit: cover;
    border-radius: var(--radius-control);
  }

  .placeholder {
    background: var(--color-selected);
  }

  .facts {
    display: flex;
    flex: 1 1 calc(var(--space-8) * 4);
    flex-direction: column;
    gap: var(--space-3);
  }

  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--space-1) var(--space-4);
    margin: 0;
  }

  dt {
    color: var(--color-text-muted);
  }

  dd {
    margin: 0;
  }

  .description {
    margin: 0;
    max-inline-size: var(--writing-measure);
  }

  .muted {
    margin: 0;
    color: var(--color-text-muted);
  }

  .volume {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  summary {
    display: flex;
    gap: var(--space-3);
    align-items: baseline;
    cursor: pointer;
  }

  .volume-title {
    font-weight: var(--font-weight-medium);
  }
</style>
