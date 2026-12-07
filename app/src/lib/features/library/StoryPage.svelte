<!-- P02 · Chi tiết Truyện (phiếu P-B03, 16 §3): bìa, tên, thể loại, tổng Chương và chữ, Chương ngoài
     Quyển và các Quyển mở sẵn kèm Chương của từng Quyển. Đọc qua `LibraryAdapter`; nút Chương mới tạo Chương
     ở cuối Truyện rồi mở Doc của nó (phiếu P-B10). Lõi chưa giải bìa thành ảnh nên bìa là bìa mặc định. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import { newOpId } from "../../bridge/commands";
  import type { Chapter } from "../../types/gen/Chapter";
  import type { DocId } from "../../types/gen/DocId";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import type { LibraryAdapter, StoryDetails } from "./library-adapter";
  import LoadError from "./LoadError.svelte";
  import ChapterList from "./ChapterList.svelte";
  import { chapterCountText, volumeCountText, wordCountText } from "./counts";

  interface Props {
    library: LibraryAdapter;
    storyId: StoryId;
    libraryHref: string;
    volumeHref: (volumeId: VolumeId) => string;
    docHref: (target: DocTarget) => string;
    openDoc: (target: DocTarget) => void;
  }

  let { library, storyId, libraryHref, volumeHref, docHref, openDoc }: Props =
    $props();

  interface Loaded {
    story: StoryDetails;
    outside: Chapter[];
    volumes: { volume: StoryDetails["volumes"][number]; chapters: Chapter[] }[];
  }

  let loaded = $state<Loaded | null>(null);
  let error = $state<unknown>(null);
  let attempt = $state(0);
  let backLink = $state<HTMLAnchorElement>();
  // `op_id` của lượt tạo Chương chưa có kết quả, gửi lại khi bấm lại (MHT-06); xong thì bỏ.
  let chapterOp: OpId | null = null;
  let creating = $state(false);
  let createError = $state<unknown>(null);

  async function load(id: StoryId): Promise<Loaded> {
    const [story, outside] = await Promise.all([
      library.getStory(id),
      library.listChapters(id, { kind: "outside_volume" }),
    ]);
    const volumes = await Promise.all(
      story.volumes.map(async (volume) => ({
        volume,
        chapters: await library.listChapters(id, {
          kind: "volume",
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

  function chapterHref(docId: DocId): string {
    return loaded === null
      ? ""
      : docHref({ context_id: loaded.story.context_id, doc_id: docId });
  }

  // Chương mới ở cuối Truyện, ngoài Quyển, rồi mở Doc chính của nó trong Studio.
  async function createChapter(story: StoryDetails) {
    if (creating) return;
    creating = true;
    createError = null;
    chapterOp ??= newOpId();
    try {
      const created = await library.createChapter({
        op_id: chapterOp,
        story_id: story.story.story_id,
        context_id: story.context_id,
        volume_id: null,
      });
      chapterOp = null;
      openDoc({ context_id: story.context_id, doc_id: created.doc_id });
    } catch (received) {
      createError = received;
    } finally {
      creating = false;
    }
  }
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
      <span class="cover placeholder" aria-hidden="true"></span>
      <div class="facts">
        <h1>{story.story.title || t("library.story.untitled")}</h1>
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
        {#if story.story.description}
          <p class="description">{story.story.description}</p>
        {/if}
        <div class="actions">
          <Button
            label={t("library.story.new_chapter")}
            variant="primary"
            busy={creating}
            onclick={() => void createChapter(story)}
          />
        </div>
        {#if createError !== null}
          <ErrorState error={createError} />
        {/if}
      </div>
    </header>

    <section aria-labelledby="story-outside">
      <h2 id="story-outside">{t("library.story.outside_volume")}</h2>
      <ChapterList
        chapters={loaded.outside}
        empty={t("library.story.outside_volume_empty")}
        docHref={chapterHref}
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
              docHref={chapterHref}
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
