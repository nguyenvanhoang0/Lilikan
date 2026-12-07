<!-- P01 · Thư viện, bố cục Kệ (phiếu P-B03, 16 §3): Truyện ở trên, Bản thảo độc lập ở dưới,
     mỗi danh sách phân trang theo cỡ chọn. Đọc qua `LibraryAdapter`; mở Truyện bằng liên kết tuyến. -->
<script lang="ts">
  import { tick } from "svelte";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { ShelfReturn } from "./page-size";
  import { t } from "../../i18n/translate";
  import type { LibraryAdapter, LibraryShelf } from "../../samples";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import LoadError from "./LoadError.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { pageSizeChoices } from "./page-size";
  import { wordCountText } from "./counts";

  interface Props {
    library: LibraryAdapter;
    // Trang và cỡ trang giữ ở vỏ, để quay lại từ Truyện khôi phục đúng chỗ (16 §2 Quay lại cấp trang).
    page: number;
    // `null` dùng cỡ mặc định của adapter (`lib.page_size`).
    pageSize: number | null;
    // Giữ ở vỏ cùng trang và cỡ trang; Kệ khôi phục rồi xóa sau khi dựng xong.
    returnTo: ShelfReturn | null;
    storyHref: (storyId: StoryId) => string;
  }

  let {
    library,
    page = $bindable(),
    pageSize = $bindable(),
    returnTo = $bindable(),
    storyHref,
  }: Props = $props();

  let cards = $state<HTMLElement>();

  let shelf = $state<LibraryShelf | null>(null);
  let error = $state<unknown>(null);
  let attempt = $state(0);
  // Đích focus dự phòng khi đóng hộp thoại lỗi: Kệ không có liên kết quay lại.
  let title = $state<HTMLHeadingElement>();

  const pageCount = $derived(
    shelf
      ? Math.max(
          1,
          Math.ceil(
            Math.max(shelf.total_stories, shelf.total_drafts) / shelf.page_size,
          ),
        )
      : 1,
  );
  const sizeOptions = $derived(
    shelf
      ? pageSizeChoices(shelf.page_size).map((size) => ({
          value: String(size),
          label: t("library.shelf.page_size_option", { count: size }),
        }))
      : [],
  );

  $effect(() => {
    const query = pageSize === null ? { page } : { page, page_size: pageSize };
    void attempt;
    let current = true;
    error = null;
    library.listShelf(query).then(
      (result) => {
        if (!current) return;
        shelf = result;
        void restore();
      },
      (received: unknown) => {
        if (current) {
          shelf = null;
          error = received;
        }
      },
    );
    return () => {
      current = false;
    };
  });

  // Chạy sau khi danh sách đúng trang đã dựng: trả focus về thẻ vừa mở, đặt thẻ về đúng khoảng cách
  // với đỉnh khung nhìn như lúc rời. Bố cục đổi làm chỗ đó nằm ngoài khung thì cuộn vừa đủ để thẻ hiện.
  async function restore() {
    const target = returnTo;
    if (target === null) return;
    returnTo = null;
    await tick();
    const link = cards?.querySelector<HTMLElement>(
      `[data-story-id="${CSS.escape(target.storyId)}"]`,
    );
    const view = link?.ownerDocument.defaultView;
    if (!link || !view) return;
    link.focus({ preventScroll: true });
    view.scrollBy({
      top: link.getBoundingClientRect().top - target.viewportTop,
    });
    const rect = link.getBoundingClientRect();
    if (rect.top < 0 || rect.bottom > view.innerHeight) {
      link.scrollIntoView({ block: "nearest" });
    }
  }

  function changePageSize(value: string) {
    pageSize = Number(value);
    page = 1;
  }
</script>

<section class="library" aria-labelledby="library-title">
  <h1 id="library-title" tabindex="-1" bind:this={title}>
    {t("library.page.title")}
  </h1>

  {#if error !== null}
    <LoadError {error} onretry={() => (attempt += 1)} focusFallback={title} />
  {:else if shelf === null}
    <LoadingState />
  {:else if shelf.total_stories === 0 && shelf.total_drafts === 0}
    <EmptyState
      title={t("library.empty.title")}
      description={t("library.empty.description")}
    />
  {:else}
    <section class="group" aria-labelledby="library-stories">
      <h2 id="library-stories">
        {t("library.shelf.stories", { count: shelf.total_stories })}
      </h2>
      {#if shelf.stories.length === 0}
        <p class="muted">{t("library.shelf.stories_empty")}</p>
      {:else}
        <ul class="cards" bind:this={cards}>
          {#each shelf.stories as story (story.story_id)}
            <li>
              <a
                class="card"
                href={storyHref(story.story_id)}
                data-story-id={story.story_id}
                onclick={(event) =>
                  (returnTo = {
                    storyId: story.story_id,
                    viewportTop:
                      event.currentTarget.getBoundingClientRect().top,
                  })}
              >
                {#if story.cover}
                  <img class="cover" src={story.cover.src} alt="" />
                {:else}
                  <span class="cover placeholder" aria-hidden="true"></span>
                {/if}
                <span class="card-title">{story.title}</span>
                <span class="muted">{wordCountText(story.word_count)}</span>
              </a>
            </li>
          {/each}
        </ul>
      {/if}
    </section>

    <section class="group" aria-labelledby="library-drafts">
      <h2 id="library-drafts">
        {t("library.shelf.drafts", { count: shelf.total_drafts })}
      </h2>
      {#if shelf.drafts.length === 0}
        <p class="muted">{t("library.shelf.drafts_empty")}</p>
      {:else}
        <ul class="rows">
          {#each shelf.drafts as draft (draft.doc_id)}
            <li>{draft.title}</li>
          {/each}
        </ul>
      {/if}
    </section>

    <nav class="pager" aria-label={t("library.shelf.pagination")}>
      <Dropdown
        label={t("library.shelf.page_size")}
        options={sizeOptions}
        value={String(shelf.page_size)}
        onchange={changePageSize}
      />
      <span class="pages">
        <Button
          label={t("library.shelf.previous")}
          disabled={page <= 1}
          onclick={() => (page -= 1)}
        />
        <span aria-live="polite">
          {t("library.shelf.page_of", { page, count: pageCount })}
        </span>
        <Button
          label={t("library.shelf.next")}
          disabled={page >= pageCount}
          onclick={() => (page += 1)}
        />
      </span>
    </nav>
  {/if}
</section>

<style>
  .library {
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
  }

  h2 {
    margin: 0 0 var(--space-3);
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
  }

  .muted {
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    color: var(--color-text-muted);
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(
      auto-fill,
      minmax(calc(var(--space-8) * 3), 1fr)
    );
    gap: var(--space-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    block-size: 100%;
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
    color: inherit;
    text-decoration: none;
  }

  .card:hover {
    border-color: var(--color-accent);
  }

  .card:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .cover {
    inline-size: 100%;
    aspect-ratio: 2 / 3;
    object-fit: cover;
    border-radius: var(--radius-control);
  }

  .placeholder {
    background: var(--color-selected);
  }

  .card-title {
    font-weight: var(--font-weight-medium);
    overflow-wrap: anywhere;
  }

  .rows {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .rows li {
    padding: var(--space-2) 0;
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .pager {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }

  .pages {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
