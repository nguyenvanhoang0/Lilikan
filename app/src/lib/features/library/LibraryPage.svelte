<!-- P01 · Thư viện, bố cục Kệ (phiếu P-B03, 16 §3): Truyện phân trang theo cỡ chọn. Đọc qua giao diện hẹp
     `LibraryAdapter` (P-B10, B05-Q6): chỉ trường lõi trả, nên chưa có bìa và số chữ trên Kệ. Bản thảo độc lập ở
     tab đầu của dải dưới Kệ (P-B59); chưa có Truyện lẫn bản thảo thì hiện màn kho trống.
     Nút Truyện mới tạo Truyện trống rồi mở trang Truyện; mở Truyện bằng liên kết tuyến. -->
<script lang="ts">
  import { tick, untrack, type Snippet } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import type { ContextId } from "../../types/gen/ContextId";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import type { Draft } from "../../types/gen/Draft";
  import type { LibDraftListRes } from "../../types/gen/LibDraftListRes";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { ShelfReturn } from "./page-size";
  import { t } from "../../i18n/translate";
  import { firstPaint } from "../../shell/first-paint.svelte";
  import { remembered } from "../../shell/session-memory";
  import type { LibraryAdapter, ShelfPage } from "./library-adapter";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import LoadError from "./LoadError.svelte";
  import type { DraftRef } from "./draft-moves";
  import DraftList from "./DraftList.svelte";
  import NewDraftButton from "./NewDraftButton.svelte";
  import { serialReader } from "./serial-reader";
  import { coverMemory } from "./cover-memory";
  import StoredImage from "./StoredImage.svelte";
  import LibraryGroups from "../../shell/LibraryGroups.svelte";
  import type { FeatureView } from "../../shell/registry";
  import { pageScroller } from "../../shell/scroll-pane";
  import Button from "../../ui/basic/Button.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { PAGE_SIZE_CHOICES } from "./page-size";

  interface Props {
    library: LibraryAdapter;
    // Trang và cỡ trang giữ ở vỏ, để quay lại từ Truyện khôi phục đúng chỗ (16 §2 Quay lại cấp trang).
    page: number;
    // `null` dùng cỡ mặc định của adapter (`lib.page_size`).
    onpagesize?: (size: number) => void;
    pageSize: number | null;
    // Giữ ở vỏ cùng trang và cỡ trang; Kệ khôi phục rồi xóa sau khi dựng xong.
    returnTo: ShelfReturn | null;
    storyHref: (storyId: StoryId) => string;
    openStory: (storyId: StoryId) => void;
    docHref: (target: DocTarget) => string;
    // Tạo bản thảo độc lập rồi mở Studio; lỗi do vỏ hiện (phiếu P-B59).
    newDraft: () => void;
    // Mở hộp «Đưa vào Truyện»; `onchanged` chạy sau khi hộp đóng mà có thay đổi (phiếu P-B60).
    moveDraft: (draft: DraftRef, onchanged: (moved: boolean) => void) => void;
    creatingDraft: boolean;
    // Mở «Mặc định cho Truyện mới» của Bộ công cụ (phiếu P-E04).
    newStoryTools: () => void;
    readOnly: boolean;
    // Thẻ Viết tiếp, trên Kệ (phiếu P-E26).
    resumeCard?: Snippet;
    // Các nhóm khác của Thư viện, hiện thành dải tab dưới Kệ (phiếu P-B62); rỗng thì không có dải.
    groups: readonly FeatureView[];
    // Kệ đã dựng xong lần đầu và thao tác được (mốc `library_ready` của HP-01).
    onready?: () => void;
    // Có nội dung mà chưa chọn nơi lưu: hiện dòng nhắc (phiếu P-B61).
    needsBackup?: boolean;
    // Chưa có nơi lưu vì thư mục kho ở nơi đồng bộ (phiếu P-E75).
    vaultSynced?: boolean;
    // Tên của phạm vi sao lưu lỗi. Câu này không ẩn được (phiếu P-E94).
    failedBackup?: string | null;
    onchoosebackup?: () => void;
    onhidebackup?: () => void;
    // Bản sao lưu cùng ổ với bản đang viết, đã tới ngày nhắc; `null` khi chưa đọc xong (phiếu P-E78).
    sameDrive?: boolean | null;
    onhidesamedrive?: () => void;
    // Chỗ đặt kho; rỗng khi tác giả đã ẩn dòng này hoặc thư mục đang vắng (phiếu P-E78).
    vaultFolder?: string | null;
    onhideplace?: () => void;
    // Hai lối vào cho người có truyện ở máy khác, hiện ở màn kho trống (phiếu P-E78, ca 8).
    openVault?: () => Promise<void>;
    restoreVault?: () => Promise<void>;
  }

  let {
    library,
    page = $bindable(),
    onpagesize,
    pageSize = $bindable(),
    returnTo = $bindable(),
    storyHref,
    openStory,
    docHref,
    newDraft,
    moveDraft,
    creatingDraft,
    newStoryTools,
    readOnly,
    resumeCard,
    groups,
    onready,
    needsBackup = false,
    vaultSynced = false,
    failedBackup = null,
    onchoosebackup,
    onhidebackup,
    sameDrive = false,
    onhidesamedrive,
    vaultFolder = null,
    onhideplace,
    openVault,
    restoreVault,
  }: Props = $props();

  const commands = appCommands();
  const covers = coverMemory(commands);
  const readCover = serialReader((assetId) => library.readImage(assetId));

  let cards = $state<HTMLElement>();

  // Kệ, bản thảo, thẻ Viết tiếp và tab đang chọn hiện cùng một nhịp; đã xem trong phiên thì hiện ngay bản lần trước
  // rồi đọc lại ngầm (phiếu P-E79).
  interface Seen {
    readonly shelf: ShelfPage;
    readonly drafts: LibDraftListRes | null;
  }
  const memory = remembered<Seen>(commands, "library.shelf");
  const showsQuery = (seen: ShelfPage | null): seen is ShelfPage =>
    seen !== null &&
    seen.page === page &&
    (pageSize === null || seen.page_size === pageSize);
  const seen = untrack(() =>
    memory.data && showsQuery(memory.data.shelf) ? memory.data : null,
  );
  const paint = firstPaint();
  const settleShelf = paint.part(seen !== null);
  const settleDrafts = paint.part();

  let shelf = $state<ShelfPage | null>(seen?.shelf ?? null);
  // Lượt đầu của danh sách bản thảo; mỗi lần vào trang đọc một lần, sang trang của Kệ không đọc lại. Lỗi đọc bản
  // thảo không che Kệ.
  let drafts = $state.raw<LibDraftListRes | null>(seen?.drafts ?? null);
  let draftsError = $state.raw<unknown>(null);
  let draftsCurrent = false;
  // Bản thảo vừa dời đi: đọc lại từ lượt đầu, dựng lại danh sách để bỏ các dòng «Hiện thêm», rồi focus về chỗ đó.
  let draftsStale = false;
  let draftsRead = $state(0);
  let draftFocus: number | null = null;
  let draftList = $state<{ focusRow(index: number): boolean }>();
  // `op_id` của lượt tạo Truyện chưa có kết quả, gửi lại khi bấm lại (MHT-06); xong thì bỏ.
  let storyOp: OpId | null = null;
  let creating = $state(false);
  let createError = $state<unknown>(null);
  let error = $state<unknown>(null);
  // Đọc lại ngầm lỗi trong khi Kệ của lần trước vẫn đang hiện.
  let staleError = $state.raw<unknown>(null);
  let attempt = $state(0);
  // Đích focus dự phòng khi đóng hộp thoại lỗi: Kệ không có liên kết quay lại.
  let title = $state<HTMLHeadingElement>();

  const pageCount = $derived(
    shelf ? Math.max(1, Math.ceil(shelf.total_stories / shelf.page_size)) : 1,
  );
  const draftLocked = $derived(readOnly || shelf?.library_context_id === null);
  const draftsPending = $derived(
    drafts === null &&
      draftsError === null &&
      shelf !== null &&
      shelf.library_context_id !== null,
  );
  // Không có Truyện mà chưa đọc xong bản thảo: chưa biết là kho trống hay không.
  const undecided = $derived(shelf?.total_stories === 0 && draftsPending);
  // Đọc bản thảo lỗi thì chưa biết kho có trống không, nên không nói là trống.
  const empty = $derived(
    shelf?.total_stories === 0 &&
      !draftsPending &&
      draftsError === null &&
      (drafts?.total ?? 0) === 0,
  );
  // Mỗi lúc một dòng: lỗi sao lưu, chưa có bản sao lưu, cùng ổ, rồi mới tới chỗ đặt kho (P-E78, ca 11).
  const showsPlace = $derived(
    vaultFolder !== null &&
      sameDrive === false &&
      failedBackup === null &&
      !needsBackup &&
      shelf !== null,
  );
  const elsewhere = $derived([
    ...(openVault ? [{ id: "open", label: t("shell.vault.open") }] : []),
    ...(restoreVault
      ? [{ id: "restore", label: t("shell.vault.restore") }]
      : []),
  ]);
  let elsewhereError = $state<unknown>(null);

  // Hủy hộp chọn thì vẫn ở màn này; chỉ lỗi của hộp chọn mới cần báo.
  async function lookElsewhere(id: string) {
    elsewhereError = null;
    try {
      await (id === "restore" ? restoreVault : openVault)?.();
    } catch (received) {
      elsewhereError = received;
    }
  }

  function hide(remember: (() => void) | undefined) {
    remember?.();
    title?.focus();
  }

  const sizeOptions = PAGE_SIZE_CHOICES.map((size) => ({
    value: String(size),
    label: t("library.shelf.page_size_option", { count: size }),
  }));

  $effect(() => {
    const query = { page, page_size: pageSize };
    void attempt;
    let current = true;
    const isCurrent = () => current;
    error = null;
    staleError = null;
    library.listShelf(query).then(
      (result) => {
        settleShelf(() => {
          if (current) shelf = result;
        });
        void readDrafts(result.library_context_id, isCurrent);
      },
      (received: unknown) => {
        settleShelf(() => {
          if (!current) return;
          if (showsQuery(shelf)) {
            staleError = received;
            return;
          }
          shelf = null;
          error = received;
        });
        settleDrafts();
      },
    );
    return () => {
      current = false;
    };
  });

  async function readDrafts(
    context_id: ContextId | null,
    isCurrent: () => boolean,
  ): Promise<void> {
    const moved = draftsStale;
    if ((draftsCurrent && !moved) || context_id === null) {
      settleDrafts();
      return;
    }
    const apply = (next: LibDraftListRes | null, failure: unknown) =>
      settleDrafts(() => {
        if (!isCurrent()) return;
        draftsError = failure;
        draftsCurrent = failure === null;
        if (next !== null) drafts = next;
        if (moved) {
          draftsStale = false;
          draftsRead += 1;
        }
        void returnToDraft();
      });
    try {
      apply(await library.listDrafts({ context_id, volume_id: null }, 0), null);
    } catch (received) {
      apply(null, received);
    }
  }

  $effect(() => {
    if (shelf) memory.data = { shelf, drafts };
  });

  // Trả focus và chỗ cuộn khi trang đã hiện đủ, vì chỗ cuộn cần đủ chiều cao trang.
  $effect(() => {
    if (!paint.shown || shelf === null) return;
    untrack(() => {
      onready?.();
      void restore();
    });
  });

  // Có Truyện mới tạo trong hộp thì Kệ cũng phải đọc lại, kể cả khi đã Hủy lượt dời.
  function draftsChanged(moved: boolean, index: number) {
    if (moved) {
      draftsStale = true;
      draftFocus = index;
    }
    attempt += 1;
  }

  async function returnToDraft() {
    const index = draftFocus;
    if (index === null) return;
    draftFocus = null;
    await tick();
    if (!draftList?.focusRow(index)) title?.focus();
  }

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
    if (!link) return;
    link.focus({ preventScroll: true });
    pageScroller(link).scrollBy({
      top: link.getBoundingClientRect().top - target.viewportTop,
    });
    link.scrollIntoView({ block: "nearest" });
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
    if (onpagesize) onpagesize(Number(value));
    else pageSize = Number(value);
    page = 1;
  }
</script>

<section
  class="library"
  class:waiting={!paint.shown}
  aria-labelledby="library-title"
>
  <h1 id="library-title" tabindex="-1" bind:this={title}>
    {t("library.page.title")}
  </h1>
  {#if error === null && shelf !== null}
    {#if !empty && !undecided}
      <div class="actions">
        <NewDraftButton
          label={t("library.draft.new")}
          busy={creatingDraft}
          locked={draftLocked}
          shortcut
          onclick={newDraft}
        />
        {@render newStory("primary")}
        {@render tools()}
      </div>
    {/if}
    {#if createError !== null}
      <ErrorState error={createError} />
    {/if}
  {/if}

  {#if failedBackup !== null}
    <div class="backup-notice" data-backup-notice>
      <p>{t("library.backup.failed", { name: failedBackup })}</p>
      <Button label={t("library.backup.view")} onclick={onchoosebackup} />
    </div>
  {:else if needsBackup}
    <div class="backup-notice" data-backup-notice>
      <p>
        {t(vaultSynced ? "library.backup.synced" : "library.backup.none")}
      </p>
      <Button label={t("library.backup.choose")} onclick={onchoosebackup} />
      <Button
        label={t("library.backup.hide")}
        onclick={() => hide(onhidebackup)}
      />
    </div>
  {:else if sameDrive}
    <div class="backup-notice" data-backup-notice>
      <p>{t("library.backup.same_drive")}</p>
      <Button
        label={t("library.backup.choose_other")}
        onclick={onchoosebackup}
      />
      <Button
        label={t("library.backup.hide")}
        onclick={() => hide(onhidesamedrive)}
      />
    </div>
  {:else if showsPlace && !empty}
    {@render place()}
  {/if}

  {#if staleError !== null}
    <ErrorState error={staleError} onretry={() => (attempt += 1)} />
  {/if}
  {#if error === null && !empty}
    <!-- Ngoài nhánh của Kệ, để thẻ đọc cùng lúc với Kệ. -->
    {@render resumeCard?.()}
  {/if}
  {#if error !== null}
    <LoadError {error} onretry={() => (attempt += 1)} focusFallback={title} />
  {:else if shelf === null || undecided}
    <LoadingState />
  {:else if empty}
    <div class="empty">
      <EmptyState
        title={t("library.empty.title")}
        description={t("library.empty.description")}
      >
        {#snippet actions()}
          <NewDraftButton
            label={t("library.draft.new_first")}
            variant="primary"
            busy={creatingDraft}
            locked={draftLocked}
            onclick={newDraft}
          />
          {@render newStory("secondary")}
          {@render tools()}
        {/snippet}
      </EmptyState>
    </div>
    {#if showsPlace}{@render place()}{/if}
    {#if elsewhere.length > 0}
      <div class="elsewhere">
        <MenuButton
          items={elsewhere}
          label={t("library.empty.elsewhere")}
          variant="ghost"
          onselect={(id: string) => void lookElsewhere(id)}
        />
      </div>
      {#if elsewhereError !== null}<ErrorState error={elsewhereError} />{/if}
    {/if}
  {:else}
    <section class="group" aria-labelledby="library-stories">
      <h2 id="library-stories">
        {t("library.shelf.stories", { count: shelf.total_stories })}
      </h2>
      {#if shelf.stories.length === 0}
        <p class="muted">
          {shelf.total_stories === 0
            ? t("library.shelf.no_stories")
            : t("library.shelf.stories_empty")}
        </p>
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
                <span class="cover placeholder" aria-hidden="true">
                  <StoredImage
                    assetId={story.cover_asset_id}
                    read={readCover}
                    {covers}
                    lazy
                  />
                </span>
                <span class="card-title">
                  {story.title || t("library.story.untitled")}
                </span>
              </a>
            </li>
          {/each}
        </ul>
      {/if}
    </section>

    {#if shelf.total_stories > 0}
      <nav class="pager" aria-label={t("library.shelf.pagination")}>
        <Dropdown
          label={t("library.shelf.page_size")}
          options={sizeOptions}
          value={String(pageSize ?? shelf.page_size)}
          disabled={readOnly}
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
  {/if}
  {#if error === null && shelf !== null && !undecided}
    {#if draftsError !== null}
      <ErrorState error={draftsError} onretry={() => (attempt += 1)} />
    {/if}
    <LibraryGroups
      views={groups}
      drafts={(drafts !== null || draftsPending) && !empty
        ? {
            label:
              drafts === null
                ? t("library.draft.heading")
                : t("library.draft.count", { count: drafts.total }),
            panel: draftPanel,
          }
        : undefined}
    />
  {/if}
</section>

{#snippet newStory(variant: "primary" | "secondary")}
  <Button
    label={t("library.shelf.new_story")}
    {variant}
    busy={creating}
    onclick={() => void createStory()}
  />
{/snippet}

{#snippet place()}
  {@const [before, after] = t("library.vault.place", {
    path: "{path}",
  }).split("{path}")}
  <div class="place" data-vault-place>
    <p>{before}<b>{vaultFolder}</b>{after}</p>
    <Button
      label={t("library.backup.hide")}
      onclick={() => hide(onhideplace)}
    />
  </div>
{/snippet}

{#snippet tools()}
  <Button label={t("library.shelf.new_story_tools")} onclick={newStoryTools} />
{/snippet}

{#snippet draftPanel()}
  {@const context_id = shelf?.library_context_id}
  {#if drafts === null}
    <LoadingState />
  {:else if context_id}
    <p class="muted about">{t("library.draft.about")}</p>
    {#key draftsRead}
      <DraftList
        bind:this={draftList}
        {library}
        home={{ context_id, volume_id: null }}
        first={drafts}
        {docHref}
        note={t("library.draft.outside_story")}
        actions={[
          {
            label: t("library.move.open"),
            locked: readOnly,
            run: ({ doc_id, title }: Draft, index: number) =>
              moveDraft(
                { target: { context_id, doc_id }, title },
                (moved: boolean) => draftsChanged(moved, index),
              ),
          },
        ]}
      />
    {/key}
  {/if}
{/snippet}

<style>
  /* Trong suốt chứ không gỡ: chỗ, focus và cuộn chạy như thường trong lúc đợi (phiếu P-E79). Phần tử của thành phần
     con cũng phải theo, nên chọn mọi con trực tiếp trừ tên trang. */
  .library.waiting > :global(:not(h1)) {
    opacity: 0;
  }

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

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  /* Màn kho trống theo Trang-thai §1: thẻ có viền, tiêu đề hai dòng chữ có chân 32 px. */
  .empty {
    display: grid;
    align-content: center;
    box-sizing: border-box;
    min-block-size: calc(var(--space-8) * 4 + var(--space-3));
    padding: 0 calc(var(--space-5) + var(--space-1));
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-bg);
  }

  .empty :global(h2) {
    font-family: var(--font-writing);
    font-size: var(--space-6);
    font-weight: var(--font-weight-medium);
    line-height: 1.2;
    white-space: pre-line;
  }

  .about {
    margin-block-end: var(--space-3);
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

  /* Dòng chỗ đặt kho là thông tin, không phải việc cần làm, nên nhẹ hơn dòng nhắc sao lưu: không khung. */
  .place {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .place p {
    min-inline-size: 0;
    margin: 0;
    overflow-wrap: anywhere;
  }

  .place b {
    color: var(--color-text);
    font-weight: var(--font-weight-medium);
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
    border-color: var(--color-control-line);
    box-shadow: var(--shadow-card-hover);
  }

  .card:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .cover {
    position: relative;
    inline-size: 100%;
    aspect-ratio: 2 / 3;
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
