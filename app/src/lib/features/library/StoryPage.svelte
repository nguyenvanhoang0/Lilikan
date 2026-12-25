<!-- P02 · Chi tiết Truyện (phiếu P-B03, 16 §3): bìa, tên, thể loại, tổng Chương và chữ, Chương ngoài
     Quyển và các Quyển mở sẵn kèm Chương của từng Quyển. Đọc qua `LibraryAdapter`; nút Chương mới tạo Chương
     ở cuối Truyện rồi mở Doc của nó (phiếu P-B10). Bìa Truyện mở khung xem và hộp đổi, bìa Quyển
     chỉ mở trang (P-B58).
     Mục Quyển có hai kiểu xem Cột / Lưới theo canvas A0 09/12 (phiếu P-B20). Đổi tên tại chỗ Truyện, Quyển (kiểu
     Cột) và Chương (P-B57). Bản thảo đặt thẳng trong Truyện ở cuối trang (P-B59). -->
<script lang="ts" module>
  export type VolumeView = "column" | "grid";

  // Kiểu xem Quyển chọn gần nhất, chung cho mọi Truyện; chỉ giữ trong lần chạy này, mở lại app về Cột
  // (phiếu P-B20, Đã chốt "Nơi nhớ kiểu xem").
  let rememberedView: VolumeView = "column";
</script>

<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";
  import { t } from "../../i18n/translate";
  import { newOpId } from "../../bridge/commands";
  import type { Chapter } from "../../types/gen/Chapter";
  import type { CoverChange } from "../../types/gen/CoverChange";
  import type { DocId } from "../../types/gen/DocId";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { Volume } from "../../types/gen/Volume";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import Button from "../../ui/basic/Button.svelte";
  import EditableTitle from "../../ui/basic/EditableTitle.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import type {
    DraftHome,
    LibraryAdapter,
    StoryDetails,
  } from "./library-adapter";
  import type { DraftRef } from "./draft-moves";
  import DraftSection from "./DraftSection.svelte";
  import NewDraftButton from "./NewDraftButton.svelte";
  import CoverField from "./CoverField.svelte";
  import StoredImage from "./StoredImage.svelte";
  import { serialReader } from "./serial-reader";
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
    // Tạo bản thảo trong Truyện rồi mở Studio; lỗi do vỏ hiện (phiếu P-B59).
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
    libraryHref,
    volumeHref,
    docHref,
    openDoc,
    newDraft,
    draftToChapter,
    creatingDraft,
    readOnly,
  }: Props = $props();

  interface Loaded {
    story: StoryDetails;
    outside: Chapter[];
    volumes: { volume: Volume; chapters: Chapter[] }[];
    home: DraftHome;
  }

  let loaded = $state<Loaded | null>(null);
  let error = $state<unknown>(null);
  let attempt = $state(0);
  let backLink = $state<HTMLAnchorElement>();
  // Lượt đọc lại sau khi một bản thảo thành Chương, và chỗ của dòng đó để trả focus.
  let draftsRead = $state.raw<{ focusAt: number | null }>({ focusAt: null });
  // `op_id` của lượt tạo Chương chưa có kết quả, kèm Quyển đích (`null` là cuối Truyện, ngoài Quyển).
  // Bấm lại cùng đích gửi lại cùng `op_id` (MHT-06); xong thì bỏ.
  let chapterOp: { volumeId: VolumeId | null; opId: OpId } | null = null;
  // Đích của lượt tạo đang chạy; một lượt một lúc. `undefined` là không có lượt nào.
  let creating = $state<VolumeId | null | undefined>(undefined);
  let createError = $state<{
    volumeId: VolumeId | null;
    error: unknown;
  } | null>(null);
  let view = $state<VolumeView>(rememberedView);
  // Quyển đang thu ở kiểu Cột; giữ khi đổi sang Lưới rồi về Cột. Quyển mặc định mở.
  const collapsed = new SvelteSet<VolumeId>();
  // Dòng Quyển đang sửa tên, ô sửa và dòng `<summary>` của từng Quyển ở kiểu Cột.
  const renaming = new SvelteSet<VolumeId>();
  const volumeTitles: Record<VolumeId, { edit(): Promise<void> } | undefined> =
    $state({});
  const summaries: Record<VolumeId, HTMLElement | undefined> = $state({});

  const readVolumeCover = serialReader((assetId) => library.readImage(assetId));

  async function load(id: StoryId): Promise<Loaded> {
    const [story, outside] = await Promise.all([
      library.getStory(id),
      library.listChapters(id, { kind: "outside_volume" }),
    ]);
    const home = { context_id: story.context_id, volume_id: null };
    const volumes = await Promise.all(
      story.volumes.map(async (volume) => ({
        volume,
        chapters: await library.listChapters(id, {
          kind: "volume",
          volume_id: volume.volume_id,
        }),
      })),
    );
    return { story, outside, volumes, home };
  }

  // Giữ trang đang hiện trong lúc đọc, để Quyển đang thu và chỗ cuộn không đổi.
  async function readAgain(index: number) {
    const id = storyId;
    const current = () => id === storyId;
    try {
      const result = await load(id);
      if (!current()) return;
      loaded = result;
      draftsRead = { focusAt: index };
    } catch (received) {
      if (current()) error = received;
    }
  }

  $effect(() => {
    const id = storyId;
    void attempt;
    let current = true;
    loaded = null;
    error = null;
    collapsed.clear();
    renaming.clear();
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

  // Chương mới ở cuối Truyện (ngoài Quyển) hoặc cuối một Quyển, rồi mở Doc chính của nó trong Studio.
  async function createChapter(story: StoryDetails, volumeId: VolumeId | null) {
    if (creating !== undefined) return;
    creating = volumeId;
    createError = null;
    if (chapterOp?.volumeId !== volumeId) {
      chapterOp = { volumeId, opId: newOpId() };
    }
    try {
      const created = await library.createChapter({
        op_id: chapterOp.opId,
        story_id: story.story.story_id,
        context_id: story.context_id,
        volume_id: volumeId,
      });
      chapterOp = null;
      openDoc({ context_id: story.context_id, doc_id: created.doc_id });
    } catch (received) {
      createError = { volumeId, error: received };
    } finally {
      creating = undefined;
    }
  }

  async function changeCover(shown: Loaded, opId: OpId, cover: CoverChange) {
    const { story } = shown.story;
    const changed = await library.changeStoryCover(opId, story.story_id, cover);
    story.cover_asset_id = changed.cover_asset_id;
  }

  async function renameStory(shown: Loaded, opId: OpId, title: string) {
    shown.story.story = await library.renameStory(
      opId,
      shown.story.story.story_id,
      title,
    );
  }

  async function renameVolume(volume: Volume, opId: OpId, title: string) {
    const renamed = await library.renameVolume(
      opId,
      storyId,
      volume.volume_id,
      title,
    );
    volume.title = renamed.title;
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

  // F2 ở dòng Quyển; ô sửa nằm ngoài `<summary>` nên dòng gọi sang.
  function volumeKeys(event: KeyboardEvent, volumeId: VolumeId) {
    if (event.key !== "F2") return;
    event.preventDefault();
    void volumeTitles[volumeId]?.edit();
  }

  function chooseView(next: VolumeView) {
    // Kiểu Lưới không có ô sửa: bỏ lượt đang sửa ở kiểu Cột, về lại sẽ thấy tên đang lưu.
    renaming.clear();
    view = next;
    rememberedView = next;
  }

  // Nhãn theo vị trí trong mạch ("Quyển 2"), tên đầy đủ ("Quyển 2 · Tên") và tên đọc của bìa.
  function volumeLabel(number: number): string {
    return t("library.story.volume_label", { number });
  }

  function volumeFullTitle(number: number, title: string): string {
    return title
      ? t("library.story.volume_full", { number, title })
      : t("library.story.volume_full_untitled", { number });
  }

  function volumeCoverLabel(number: number, title: string): string {
    return t("library.story.volume_cover", {
      volume: title
        ? t("library.story.volume_full", { number, title })
        : volumeLabel(number),
    });
  }

  function toggleVolume(volumeId: VolumeId, open: boolean) {
    if (open) collapsed.delete(volumeId);
    else collapsed.add(volumeId);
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
    {@const shown = loaded}
    {@const story = loaded.story}
    <header class="head">
      <CoverField
        {library}
        storyId={story.story.story_id}
        target={{
          name: story.story.title || t("library.story.untitled"),
          parent: t("library.page.title"),
        }}
        assetId={story.story.cover_asset_id}
        onchange={(opId: OpId, cover: CoverChange) =>
          changeCover(shown, opId, cover)}
        {readOnly}
      />
      <div class="facts">
        <EditableTitle
          size="page"
          value={story.story.title}
          untitled={t("library.story.untitled")}
          {readOnly}
          onsave={(opId: OpId, title: string) =>
            renameStory(shown, opId, title)}
        />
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
            busy={creating === null}
            onclick={() => void createChapter(story, null)}
          />
          <NewDraftButton
            label={t("library.draft.new_here")}
            busy={creatingDraft}
            locked={readOnly}
            onclick={() => newDraft(shown.home)}
          />
        </div>
        {#if createError !== null && createError.volumeId === null}
          <ErrorState error={createError.error} />
        {/if}
      </div>
    </header>

    <section aria-labelledby="story-outside">
      <h2 id="story-outside">{t("library.story.outside_volume")}</h2>
      <ChapterList
        chapters={loaded.outside}
        empty={t("library.story.outside_volume_empty")}
        docHref={chapterHref}
        {readOnly}
        onrename={renameChapter}
      />
    </section>

    <section aria-labelledby="story-volumes">
      <div class="section-head">
        <h2 id="story-volumes">{t("library.story.volumes")}</h2>
        {#if loaded.volumes.length > 0}
          <div
            class="segmented"
            role="radiogroup"
            aria-label={t("library.story.volume_view")}
          >
            {#each [["column", "library.story.volume_view_column"], ["grid", "library.story.volume_view_grid"]] as const as [value, key] (value)}
              <label>
                <input
                  type="radio"
                  name="volume-view"
                  {value}
                  checked={view === value}
                  onchange={() => chooseView(value)}
                />
                {t(key)}
              </label>
            {/each}
          </div>
        {/if}
      </div>
      {#if loaded.volumes.length === 0}
        <p class="muted">{t("library.story.volumes_empty")}</p>
      {:else if view === "grid"}
        <ul class="volume-grid">
          {#each loaded.volumes as { volume, chapters }, index (volume.volume_id)}
            {@const number = index + 1}
            <li class="volume-card">
              <a
                class="volume-cover placeholder"
                href={volumeHref(volume.volume_id)}
                aria-label={volumeCoverLabel(number, volume.title)}
              >
                <StoredImage
                  assetId={volume.cover_asset_id}
                  read={readVolumeCover}
                  lazy
                >
                  <small>
                    {story.story.title || t("library.story.untitled")}
                  </small>
                  <b>{volumeLabel(number)}</b>
                  <em>{volume.title || t("library.story.volume_untitled")}</em>
                </StoredImage>
              </a>
              <span class="volume-info">
                <b>{volumeFullTitle(number, volume.title)}</b>
                <small>{chapterCountText(chapters.length)}</small>
                <button
                  type="button"
                  class="add-chapter"
                  aria-busy={creating === volume.volume_id}
                  onclick={() => void createChapter(story, volume.volume_id)}
                >
                  {t("library.story.volume_new_chapter", { number })}
                </button>
                {#if createError !== null && createError.volumeId === volume.volume_id}
                  <ErrorState error={createError.error} />
                {/if}
              </span>
            </li>
          {/each}
        </ul>
      {:else}
        {#each loaded.volumes as { volume, chapters }, index (volume.volume_id)}
          {@const number = index + 1}
          {@const editing = renaming.has(volume.volume_id)}
          <div class="volume">
            <a
              class="volume-thumb placeholder"
              href={volumeHref(volume.volume_id)}
              aria-label={volumeCoverLabel(number, volume.title)}
            >
              <StoredImage
                assetId={volume.cover_asset_id}
                read={readVolumeCover}
                lazy
              >
                {volumeLabel(number)}
              </StoredImage>
            </a>
            <div class="volume-main">
              <!-- Bút và ô sửa ở ngoài `<summary>`, nên dấu cách hay cú bấm trong đó không gập Quyển. -->
              <div
                class="volume-rename"
                class:editing
                class:open={!collapsed.has(volume.volume_id)}
              >
                {#if editing}
                  <span>{t("library.story.volume_prefix", { number })}</span>
                {/if}
                <EditableTitle
                  bind:this={volumeTitles[volume.volume_id]}
                  bind:editing={
                    () => editing,
                    (next: boolean) =>
                      next
                        ? renaming.add(volume.volume_id)
                        : renaming.delete(volume.volume_id)
                  }
                  value={volume.title}
                  untitled={t("library.story.volume_untitled")}
                  {readOnly}
                  onsave={(opId: OpId, title: string) =>
                    renameVolume(volume, opId, title)}
                  returnFocus={() => summaries[volume.volume_id]}
                />
                {#if editing}
                  <span class="muted">{chapterCountText(chapters.length)}</span>
                {/if}
              </div>
              <!-- `bind:open` chứ không phải `open` kèm `ontoggle`: sự kiện `toggle` tới sau, lượt vẽ khi vào sửa tên sẽ
                   ghi đè trạng thái vừa gập bằng giá trị cũ. -->
              <details
                bind:open={
                  () => !collapsed.has(volume.volume_id),
                  (open: boolean) => toggleVolume(volume.volume_id, open)
                }
              >
                <summary
                  bind:this={summaries[volume.volume_id]}
                  hidden={editing}
                  class:renamable={!readOnly}
                  onkeydown={(event) => volumeKeys(event, volume.volume_id)}
                >
                  <span class="volume-title">
                    {volumeFullTitle(number, volume.title)}
                  </span>
                  <span class="muted">{chapterCountText(chapters.length)}</span>
                </summary>
                <ChapterList
                  {chapters}
                  empty={t("library.volume.chapters_empty")}
                  docHref={chapterHref}
                  {readOnly}
                  onrename={renameChapter}
                />
                <div class="volume-actions">
                  <a href={volumeHref(volume.volume_id)}>
                    {t("library.story.open_volume", {
                      title: volume.title || t("library.story.volume_untitled"),
                    })}
                  </a>
                  <button
                    type="button"
                    class="add-chapter"
                    aria-busy={creating === volume.volume_id}
                    onclick={() => void createChapter(story, volume.volume_id)}
                  >
                    {t("library.story.volume_new_chapter", { number })}
                  </button>
                </div>
                {#if createError !== null && createError.volumeId === volume.volume_id}
                  <ErrorState error={createError.error} />
                {/if}
              </details>
            </div>
          </div>
        {/each}
      {/if}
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

  .placeholder {
    background: var(--color-selected);
  }

  .facts {
    display: flex;
    flex: 1 1 calc(var(--space-8) * 4);
    flex-direction: column;
    gap: var(--space-3);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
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

  .section-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-block-end: var(--space-3);
  }

  .section-head h2 {
    margin: 0;
  }

  /* Bộ chọn hai lựa chọn như `.seg` của canvas A0: radio gốc nên Tab vào lựa chọn đang chọn, mũi tên đổi. */
  .segmented {
    display: inline-flex;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    overflow: hidden;
  }

  .segmented label {
    position: relative;
    display: inline-flex;
    align-items: center;
    min-block-size: calc(var(--space-6) - var(--space-1) / 2);
    padding: 0 var(--space-3);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    cursor: pointer;
  }

  .segmented label + label {
    border-inline-start: var(--border-width) solid var(--color-line);
  }

  .segmented label:has(input:checked) {
    background: var(--color-accent);
    color: var(--color-on-accent);
  }

  .segmented label:has(input:focus-visible) {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(var(--focus-ring-width) * -1);
  }

  .segmented input {
    position: absolute;
    inset: 0;
    margin: 0;
    opacity: 0;
    cursor: pointer;
  }

  .volume {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: start;
    gap: var(--space-3);
    margin-block-end: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  details {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  summary {
    display: flex;
    gap: var(--space-3);
    align-items: baseline;
    cursor: pointer;
  }

  summary[hidden] {
    display: none;
  }

  /* Chỗ của bút ở cuối dòng; tên dài không chạy xuống dưới bút. */
  summary.renamable {
    padding-inline-end: calc(var(--space-5) + var(--space-2));
  }

  .volume-main {
    position: relative;
    min-inline-size: 0;
  }

  .volume-rename {
    position: absolute;
    inset-block-start: 0;
    inset-inline-end: 0;
  }

  .volume-main:has(> details > summary:is(:hover, :focus-visible))
    > .volume-rename {
    --editable-title-pencil: 1;
  }

  /* Đang sửa: hàng này thay chỗ `<summary>` đang ẩn, giữ khoảng cách tới danh sách Chương. */
  .volume-rename.editing {
    position: static;
    display: flex;
    align-items: baseline;
    gap: var(--space-1);
    font-weight: var(--font-weight-medium);
  }

  .volume-rename.editing.open {
    margin-block-end: var(--space-2);
  }

  .volume-rename.editing span {
    flex: none;
  }

  .volume-rename .muted {
    margin-inline-start: var(--space-2);
    font-weight: var(--font-weight-regular);
  }

  .volume-title {
    font-weight: var(--font-weight-medium);
    overflow-wrap: anywhere;
  }

  /* Thêm Chương cuối Quyển: nút dạng liên kết chữ như `.lnk3` của canvas A0; nhãn dài xuống dòng, không cắt. */
  .add-chapter {
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-label);
    text-align: start;
    cursor: pointer;
  }

  .add-chapter[aria-busy="true"] {
    cursor: progress;
  }

  .add-chapter:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .volume-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-4);
  }

  /* Bìa nhỏ ở kiểu Cột: rộng 46 px, tỉ lệ 2:3 (canvas `.sh-bthumb`). */
  .volume-thumb {
    position: relative;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    box-sizing: border-box;
    inline-size: calc(var(--space-7) - var(--space-1) / 2);
    aspect-ratio: 2 / 3;
    padding: var(--space-1);
    border-radius: var(--radius-control);
    color: var(--color-text);
    font-family: var(--font-writing);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    text-decoration: none;
    overflow-wrap: anywhere;
  }

  /* Lưới thẻ Quyển: cột tối thiểu 150 px, khoảng cách 18 px (canvas `.sh-bgrid`). */
  .volume-grid {
    display: grid;
    grid-template-columns: repeat(
      auto-fill,
      minmax(calc(var(--space-3) * 12.5), 1fr)
    );
    gap: calc(var(--space-3) * 1.5);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .volume-card {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  /* Bìa giữ đúng 2:3 với mọi độ dài tên: `overflow: hidden` để chiều cao tối thiểu không theo nội dung
     (aspect-ratio chỉ là tỉ lệ ưu tiên khi nội dung tràn), chữ dài cắt theo dòng. Tên đầy đủ đọc qua
     `aria-label` của bìa (C2 duyệt vòng 1 #116). Bìa nhỏ nhất 150 × 225 px chứa đủ 2 + 1 + 4 dòng. */
  .volume-cover {
    position: relative;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    gap: var(--space-1);
    box-sizing: border-box;
    inline-size: 100%;
    aspect-ratio: 2 / 3;
    padding: var(--space-3);
    border-radius: var(--radius-control);
    color: var(--color-text);
    font-family: var(--font-writing);
    text-decoration: none;
    overflow: hidden;
    overflow-wrap: anywhere;
  }

  .volume-cover small,
  .volume-cover em {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .volume-cover small {
    -webkit-line-clamp: 2;
    line-clamp: 2;
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    color: var(--color-text-muted);
  }

  .volume-cover b {
    font-size: var(--font-size-writing);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-heading);
  }

  .volume-cover em {
    -webkit-line-clamp: 4;
    line-clamp: 4;
    font-size: var(--font-size-secondary);
    font-style: normal;
    line-height: var(--line-height-secondary);
  }

  .volume-info {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: calc(var(--space-1) / 2);
    min-inline-size: 0;
  }

  .volume-info b {
    max-inline-size: 100%;
    overflow: hidden;
    font-weight: var(--font-weight-strong);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .volume-info small {
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    color: var(--color-text-muted);
  }
</style>
