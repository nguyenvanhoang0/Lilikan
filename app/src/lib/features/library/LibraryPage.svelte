<!-- P01 · Thư viện, bố cục Kệ (phiếu P-B03, 16 §3): Truyện phân trang theo cỡ chọn. Đọc qua giao diện hẹp
     `LibraryAdapter` (P-B10, B05-Q6): chỉ trường lõi trả, nên chưa có Bản thảo độc lập, bìa và số chữ trên Kệ.
     Nút Truyện mới tạo Truyện trống rồi mở trang Truyện; mở Truyện bằng liên kết tuyến. -->
<script lang="ts">
  import { tick } from "svelte";
  import { newOpId } from "../../bridge/commands";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { ShelfReturn } from "./page-size";
  import { t } from "../../i18n/translate";
  import type { LibraryAdapter, ShelfPage } from "./library-adapter";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import LoadError from "./LoadError.svelte";
  import LibraryGroups from "../../shell/LibraryGroups.svelte";
  import type { FeatureView } from "../../shell/registry";
  import Button from "../../ui/basic/Button.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { PAGE_SIZE_CHOICES } from "./page-size";

  interface Props {
    library: LibraryAdapter;
    // Trang và cỡ trang giữ ở vỏ, để quay lại từ Truyện khôi phục đúng chỗ (16 §2 Quay lại cấp trang).
    page: number;
    // `null` dùng cỡ mặc định của adapter (`lib.page_size`).
    pageSize: number | null;
    // Giữ ở vỏ cùng trang và cỡ trang; Kệ khôi phục rồi xóa sau khi dựng xong.
    returnTo: ShelfReturn | null;
    storyHref: (storyId: StoryId) => string;
    openStory: (storyId: StoryId) => void;
    // Các nhóm khác của Thư viện, hiện thành dải tab dưới Kệ (phiếu P-B62); rỗng thì không có dải.
    groups: readonly FeatureView[];
    // Kệ đã dựng xong lần đầu và thao tác được (mốc `library_ready` của HP-01).
    onready?: () => void;
    // Có nội dung mà chưa chọn nơi lưu: hiện dòng nhắc (phiếu P-B61).
    needsBackup?: boolean;
    onchoosebackup?: () => void;
    onhidebackup?: () => void;
  }

  let {
    library,
    page = $bindable(),
    pageSize = $bindable(),
    returnTo = $bindable(),
    storyHref,
    openStory,
    groups,
    onready,
    needsBackup = false,
    onchoosebackup,
    onhidebackup,
  }: Props = $props();

  let cards = $state<HTMLElement>();

  let shelf = $state<ShelfPage | null>(null);
  // `op_id` của lượt tạo Truyện chưa có kết quả, gửi lại khi bấm lại (MHT-06); xong thì bỏ.
  let storyOp: OpId | null = null;
  let creating = $state(false);
  let createError = $state<unknown>(null);
  let error = $state<unknown>(null);
  let attempt = $state(0);
  // Đích focus dự phòng khi đóng hộp thoại lỗi: Kệ không có liên kết quay lại.
  let title = $state<HTMLHeadingElement>();

  const pageCount = $derived(
    shelf ? Math.max(1, Math.ceil(shelf.total_stories / shelf.page_size)) : 1,
  );
  const sizeOptions = PAGE_SIZE_CHOICES.map((size) => ({
    value: String(size),
    label: t("library.shelf.page_size_option", { count: size }),
  }));

  $effect(() => {
    const query = { page, page_size: pageSize };
    void attempt;
    let current = true;
    error = null;
    library.listShelf(query).then(
      (result) => {
        if (!current) return;
        shelf = result;
        onready?.();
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

  async function createStory() {
    if (creating) return;
    creating = true;
    createError = null;
    storyOp ??= newOpId();
    try {
      const storyId = await library.createStory(storyOp);
      storyOp = null;
      openStory(storyId);
    } catch (received) {
      createError = received;
    } finally {
      creating = false;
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
  {#if error === null && shelf !== null}
    <div class="actions">
      <Button
        label={t("library.shelf.new_story")}
        variant="primary"
        busy={creating}
        onclick={() => void createStory()}
      />
    </div>
    {#if createError !== null}
      <ErrorState error={createError} />
    {/if}
  {/if}

  {#if needsBackup}
    <div class="backup-notice" data-backup-notice>
      <p>{t("library.backup.none")}</p>
      <Button label={t("library.backup.choose")} onclick={onchoosebackup} />
      <Button
        label={t("library.backup.hide")}
        onclick={() => {
          onhidebackup?.();
          title?.focus();
        }}
      />
    </div>
  {/if}

  {#if error !== null}
    <LoadError {error} onretry={() => (attempt += 1)} focusFallback={title} />
  {:else if shelf === null}
    <LoadingState />
  {:else if shelf.total_stories === 0}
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
                <span class="cover placeholder" aria-hidden="true"></span>
                <span class="card-title">
                  {story.title || t("library.story.untitled")}
                </span>
              </a>
            </li>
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
  {#if error === null && shelf !== null}
    <LibraryGroups views={groups} />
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

  .backup-notice {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  .backup-notice p {
    flex: 1;
    margin: 0;
  }

  /* Lưới thẻ Kệ theo canvas A0 09/12 (`.sh-cards`): cột tối thiểu 156 px, khoảng cách 18 px; bộ token
     không có hai cỡ này nên dựng từ thang khoảng cách (phiếu P-B20). */
  .cards {
    display: grid;
    grid-template-columns: repeat(
      auto-fill,
      minmax(calc(var(--space-8) * 2 + var(--space-3)), 1fr)
    );
    gap: calc(var(--space-3) * 1.5);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* `border-box`: thẻ cao đúng bằng ô lưới kể cả đệm và viền, để hai hàng cách nhau đúng 18 px
     (C3 duyệt vòng 1 #116). */
  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    box-sizing: border-box;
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
