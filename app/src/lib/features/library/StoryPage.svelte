<!-- P02 · Chi tiết Truyện (phiếu P-B03, 16 §3): bìa, tên, thể loại, tổng Chương và chữ, Chương ngoài
     Quyển và các Quyển mở sẵn kèm Chương của từng Quyển. Đọc qua `LibraryAdapter`; nút Chương mới tạo Chương
     ở cuối Truyện rồi mở Doc của nó (phiếu P-B10). Bìa Truyện mở khung xem và hộp đổi, bìa Quyển
     chỉ mở trang (P-B58).
     Mục Quyển có hai kiểu xem Cột / Lưới theo canvas A0 09/12 (phiếu P-B20). Đổi tên tại chỗ Truyện, Quyển (kiểu
     Cột) và Chương (P-B57). Bản thảo đặt thẳng trong Truyện ở cuối trang (P-B59).
     Dưới đầu trang là hàng tab: «Quyển và Chương» rồi các màn đăng ký với `storyTab` (P-F18). -->
<script lang="ts" module>
  export type VolumeView = "column" | "grid";

  // Kiểu xem Quyển chọn gần nhất, chung cho mọi Truyện; chỉ giữ trong lần chạy này, mở lại app về Cột
  // (phiếu P-B20, Đã chốt "Nơi nhớ kiểu xem").
  let rememberedView: VolumeView = "column";

  // Dấu `:` không có trong id của màn đăng ký nên không trùng.
  const CHAPTERS = "story:chapters";
</script>

<script lang="ts">
  import { tick, untrack, type Snippet } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import { t } from "../../i18n/translate";
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import type { ArchiveRequest } from "../../bridge/archive-request";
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
  import { firstPaint, type Settle } from "../../shell/first-paint.svelte";
  import { remembered } from "../../shell/session-memory";
  import { offerUndo } from "../../shell/structure-undo";
  import { showToast } from "../../shell/toast";
  import type { FeatureView } from "../../shell/registry";
  import Button from "../../ui/basic/Button.svelte";
  import EditableTitle from "../../ui/basic/EditableTitle.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import Tabs from "../../ui/basic/Tabs.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import { MAIN_CHAPTER_KIND } from "../../bridge/chapter-kind";
  import { hasPendingSaves } from "../../workspace/pending-saves";
  import type {
    DraftHome,
    FirstChapterChange,
    LibraryAdapter,
    StoryDetails,
    StoryHome,
    StoryRead,
  } from "./library-adapter";
  import { chaptersByVolume, type ChapterBlock } from "./chapter-block";
  import { StoryReader } from "./story-reader.svelte";
  import type { DraftRef } from "./draft-moves";
  import DraftSection from "./DraftSection.svelte";
  import NewDraftButton from "./NewDraftButton.svelte";
  import CoverField from "./CoverField.svelte";
  import { coverMemory } from "./cover-memory";
  import { newChapterPlace } from "./new-chapter";
  import StoredImage from "./StoredImage.svelte";
  import { toAppError } from "../../workspace/autosave";
  import { serialReader } from "./serial-reader";
  import LoadError from "./LoadError.svelte";
  import StorySettingsDialog from "./StorySettingsDialog.svelte";
  import { offerFirstChapterUndo } from "./first-chapter-undo";
  import ChapterList from "./ChapterList.svelte";
  import ChapterName from "./ChapterName.svelte";
  import { chapterCountText, volumeCountText, wordCountText } from "./counts";

  interface Props {
    library: LibraryAdapter;
    storyId: StoryId;
    libraryHref: string;
    links: { href: string; titleKey: string }[];
    // Các tab sau «Quyển và Chương», và tab mà địa chỉ nêu (thiếu là tab đầu). Bấm tab chỉ xin đổi địa chỉ, vì
    // cổng chờ lưu có thể giữ lại (phiếu P-F18).
    tabs: readonly FeatureView[];
    tab: string | undefined;
    ontab: (id: string | undefined) => void;
    // Truyện không còn hay ID sai mà nơi mở không muốn hiện lỗi.
    onmissing?: (() => void) | undefined;
    journeyHref: string;
    timelineHref: string;
    // `tl.lin` có bật ở Truyện hay ở một Quyển không; đọc lỗi thì không hiện lối vào.
    timelineEnabled: (volumes: readonly VolumeId[]) => Promise<boolean>;
    // Thuật ngữ bản dịch, chỉ hiện khi `lang.term` bật ở Truyện (phiếu P-E12).
    termsHref: string;
    termsEnabled: () => Promise<boolean>;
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
    // Danh sách Chương ngoài Quyển có menu và Dời (phiếu P-E02); không truyền thì vẽ `ChapterList`.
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
    libraryHref,
    links,
    tabs,
    tab,
    ontab,
    onmissing,
    journeyHref,
    timelineHref,
    timelineEnabled,
    termsHref,
    termsEnabled,
    volumeHref,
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

  // Truyện, bản thảo và công cụ hiện cùng một nhịp (phiếu P-E79).
  const paint = firstPaint();
  const settleTimeline = paint.part();
  const settleTerms = paint.part();
  const commands = appCommands();

  const reader = new StoryReader({
    part: (known) => paint.part(known),
    library: () => library,
    storyId: () => storyId,
    version: () => version,
    onchanged: () => onchanged(),
    openDoc: (target) => openDoc(target),
  });
  const loaded = $derived(reader.loaded);
  const error = $derived(reader.error);
  $effect(() => {
    onplace(
      loaded?.story.story.story_id === storyId
        ? [loaded.story.story.title || t("library.story.untitled")]
        : null,
    );
  });
  $effect(() => () => onplace(null));
  const groups = $derived(chaptersByVolume(loaded?.chapters ?? []));
  const chaptersById = $derived(
    new Map(loaded?.chapters.map((item) => [item.chapter_id, item])),
  );
  // Theo giá trị chứ không theo lượt đọc, để khối Bản thảo không đọc lại sau mỗi lần dời Chương.
  const contextId = $derived(loaded?.story.context_id);
  const home = $derived<DraftHome | null>(
    contextId === undefined ? null : { context_id: contextId, volume_id: null },
  );
  const block = $derived.by((): ChapterBlock | null =>
    loaded === null
      ? null
      : {
          ...loaded,
          ...reader.readerOf(storyId),
          volumeId: null,
          label: t("library.story.outside_volume"),
          empty: t("library.story.outside_volume_empty"),
          readOnly,
          name: chapterName,
          open: (docId) => openChapter(docId),
          focusHeading: () => outsideHeading?.focus(),
          heading: outsideTitle,
        },
  );

  const tabItems = $derived([
    { id: CHAPTERS, label: t("library.story.chapters_tab") },
    ...tabs.map(({ id, titleKey }) => ({ id, label: t(titleKey) })),
  ]);
  const shownTab = $derived(
    tab !== undefined && tabs.some(({ id }) => id === tab) ? tab : CHAPTERS,
  );
  const tabParams = $derived(new URLSearchParams({ story: storyId }));

  let settingsOpen = $state(false);
  // Chương thuộc dãy chính; chưa đọc được loại thì chỉ biết loại «Chương».
  const mainChapters = $derived.by(() => {
    if (loaded === null) return 0;
    const main = new Set(
      loaded.stages?.kinds
        .filter(({ numbering }) => numbering === "main_seq")
        .map(({ kind_id }) => kind_id) ?? [MAIN_CHAPTER_KIND],
    );
    return loaded.chapters.filter(({ kind_id }) => main.has(kind_id)).length;
  });
  // Số đầu mà màn trong tab đang hiện. Đổi số thì dựng lại màn để nó đọc lại, trừ khi màn còn chữ chưa lưu.
  let shownFirst: number | null = null;
  const tabFirst = $derived.by(() => {
    const first = loaded?.first_chapter_no ?? null;
    if (first === null || shownFirst === null || !hasPendingSaves())
      shownFirst = first;
    return shownFirst;
  });

  function settingsClosed(change: FirstChapterChange | null) {
    settingsOpen = false;
    if (change !== null)
      offerFirstChapterUndo(library, storyId, change, () => onchanged());
  }

  $effect(() => {
    if (error !== null) paint.finish();
  });

  $effect(() => {
    if (error === null || onmissing === undefined) return;
    const { code } = toAppError(error);
    if (code === "notfound.object" || code === "input.invalid") onmissing();
  });

  // Theo giá trị, để đọc lại Truyện mà các Quyển vẫn vậy thì liên kết không nháy.
  const volumeIds = $derived(
    loaded?.story.volumes.map(({ volume_id }) => volume_id).join(" "),
  );
  // Lối vào công cụ giữ như lần đọc trước cho tới khi đọc lại xong; đọc lỗi thì không hiện.
  const linkMemory = (tool: string) =>
    remembered<boolean>(commands, `library.story-link:${tool}:${storyId}`);
  function readLink(
    tool: string,
    read: () => Promise<boolean>,
    settle: Settle,
    show: (enabled: boolean) => void,
  ) {
    let current = true;
    const memory = linkMemory(tool);
    show(memory.data ?? false);
    const done = (enabled: boolean) =>
      settle(() => {
        if (!current) return;
        memory.data = enabled;
        show(enabled);
      });
    void read().then(done, () => done(false));
    return () => {
      current = false;
    };
  }
  let timelineShown = $state(untrack(() => linkMemory("tl").data ?? false));
  $effect(() => {
    if (volumeIds === undefined) return;
    const volumes = volumeIds.split(" ").filter(Boolean) as VolumeId[];
    return readLink(
      "tl",
      () => timelineEnabled(volumes),
      settleTimeline,
      (enabled) => (timelineShown = enabled),
    );
  });

  let termsShown = $state(untrack(() => linkMemory("terms").data ?? false));
  $effect(() =>
    readLink(
      "terms",
      () => termsEnabled(),
      settleTerms,
      (enabled) => (termsShown = enabled),
    ),
  );

  let backLink = $state<HTMLAnchorElement>();
  let outsideHeading = $state<HTMLHeadingElement>();
  let volumesHeading = $state<HTMLHeadingElement>();
  // Lượt đọc lại sau khi một bản thảo thành Chương, và chỗ của dòng đó để trả focus.
  let draftsRead = $state.raw<{ focusAt: number | null }>({ focusAt: null });
  // `op_id` của lượt tạo Quyển chưa có kết quả; bấm lại gửi lại cùng `op_id` (MHT-06).
  let volumeOp: OpId | null = null;
  let creatingVolume = $state(false);
  let volumeError = $state.raw<unknown>(null);
  let view = $state<VolumeView>(rememberedView);
  // Quyển đang thu ở kiểu Cột; giữ khi đổi sang Lưới rồi về Cột. Quyển mặc định mở.
  const collapsed = new SvelteSet<VolumeId>();
  // Dòng Quyển đang sửa tên, ô sửa và dòng `<summary>` của từng Quyển ở kiểu Cột.
  const renaming = new SvelteSet<VolumeId>();
  const volumeTitles: Record<VolumeId, { edit(): Promise<void> } | undefined> =
    $state({});
  const summaries: Record<VolumeId, HTMLElement | undefined> = $state({});
  const covers: Record<VolumeId, HTMLElement | undefined> = $state({});
  // Kiểu Lưới chỉ có ô sửa tên cho Quyển vừa tạo.
  let gridRename = $state<VolumeId | null>(null);

  const images = coverMemory(commands);
  const readVolumeCover = serialReader((assetId) => library.readImage(assetId));

  // Truyện vừa đổi từ trang khác thì bản thảo cũng có thể đã rời đi hoặc trở lại.
  let draftsVersion = untrack(() => version);
  $effect(() => {
    if (version === draftsVersion) return;
    draftsVersion = version;
    draftsRead = { focusAt: null };
  });

  // Giữ trang đang hiện trong lúc đọc, để Quyển đang thu và chỗ cuộn không đổi.
  async function readAgain(index: number) {
    await reader.readerOf(storyId).refresh();
    draftsRead = { focusAt: index };
  }

  $effect(() => {
    void storyId;
    collapsed.clear();
    renaming.clear();
    gridRename = null;
    volumeOp = null;
    volumeError = null;
  });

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
      volume: null,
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

  // Quyển mới ở cuối Truyện, ô tên vào chế độ sửa ngay. Truyện đang có Quyển trống thì lõi mở lại Quyển đó.
  async function createVolume(story: StoryDetails) {
    if (creatingVolume) return;
    const { story_id } = story.story;
    const { refresh } = reader.readerOf(story_id);
    const target = { story_id, context_id: story.context_id };
    creatingVolume = true;
    volumeError = null;
    volumeOp ??= newOpId();
    try {
      const { volume_id, reused } = await library.createVolume(
        volumeOp,
        story_id,
      );
      volumeOp = null;
      await refresh();
      if (reused) showToast({ message: t("library.story.volume_reused") });
      else offerVolumeUndo(target, volume_id, refresh);
      if (storyId === story_id) await editVolume(volume_id);
    } catch (received) {
      volumeError = received;
    } finally {
      creatingVolume = false;
    }
  }

  async function editVolume(volumeId: VolumeId) {
    collapsed.delete(volumeId);
    if (view === "grid") gridRename = volumeId;
    await tick();
    await volumeTitles[volumeId]?.edit();
  }

  function offerVolumeUndo(
    target: StoryHome,
    volumeId: VolumeId,
    refresh: () => Promise<void>,
  ) {
    const opId = newOpId();
    const adapter = library;
    offerUndo(
      { story: target.story_id, inLibrary: false },
      { message: t("library.story.volume_created") },
      async (again) => {
        try {
          const deleted = await adapter.deleteEmptyVolume(
            opId,
            target,
            volumeId,
          );
          if (deleted) volumesHeading?.focus();
          await refresh();
          showToast({
            message: t(
              deleted
                ? "library.story.volume_undone"
                : "library.story.volume_not_empty",
            ),
          });
        } catch {
          await refresh();
          again({ message: t("library.story.volume_undo_failed") });
        }
      },
    );
  }

  const changeCover = (id: StoryId, opId: OpId, cover: CoverChange) =>
    reader.write(
      id,
      (adapter) => adapter.changeStoryCover(opId, id, cover),
      ({ story: { story } }, { cover_asset_id }) => {
        story.cover_asset_id = cover_asset_id;
      },
    );

  const renameStory = (id: StoryId, opId: OpId, title: string) =>
    reader.renameStory(id, opId, title);

  const renameVolume = ({ volume_id }: Volume, opId: OpId, title: string) =>
    reader.renameVolume(storyId, volume_id, opId, title);

  const renameChapter = (opId: OpId, { chapter_id }: Chapter, title: string) =>
    reader.renameChapter(storyId, chapter_id, opId, title);

  // F2 ở dòng Quyển; ô sửa nằm ngoài `<summary>` nên dòng gọi sang.
  function volumeKeys(event: KeyboardEvent, volumeId: VolumeId) {
    if (event.key !== "F2") return;
    event.preventDefault();
    void volumeTitles[volumeId]?.edit();
  }

  function chooseView(next: VolumeView) {
    // Kiểu Lưới không có ô sửa: bỏ lượt đang sửa ở kiểu Cột, về lại sẽ thấy tên đang lưu.
    renaming.clear();
    gridRename = null;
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

{#snippet outsideTitle()}
  <h2 id="story-outside" tabindex="-1" bind:this={outsideHeading}>
    {t("library.story.outside_volume")}
  </h2>
{/snippet}

<article class="story" class:waiting={!paint.shown}>
  <a class="back" href={libraryHref} bind:this={backLink}>
    {t("library.story.back")}
  </a>

  <!-- Đọc lại lỗi khi đang ở tab khác thì giữ tab đó, vì nó có thể còn chữ chưa lưu. -->
  {#if error !== null && (loaded === null || shownTab === CHAPTERS)}
    <h1>{t("library.story.title")}</h1>
    <LoadError
      {error}
      onretry={() => reader.retry()}
      focusFallback={backLink}
    />
  {:else if loaded === null}
    <LoadingState />
  {:else}
    {@const shown = loaded}
    {@const story = loaded.story}
    {@const newChapter = newChapterPlace(story.volumes, loaded.chapters)}
    {#if reader.staleError !== null}
      <ErrorState error={reader.staleError} onretry={() => reader.retry()} />
    {/if}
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
          changeCover(story.story.story_id, opId, cover)}
        {readOnly}
      />
      <div class="facts">
        <EditableTitle
          size="page"
          value={story.story.title}
          untitled={t("library.story.untitled")}
          {readOnly}
          onsave={(opId: OpId, title: string) =>
            renameStory(story.story.story_id, opId, title)}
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
          {#each links as link (link.href)}<a href={link.href}>
              {t(link.titleKey)}
            </a>{/each}
          <a href={journeyHref}>{t("library.story.journey")}</a>
          {#if timelineShown}
            <a href={timelineHref}>{t("library.story.timeline")}</a>
          {/if}
          {#if termsShown}
            <a href={termsHref}>{t("library.story.terms")}</a>
          {/if}
          <Button
            label={newChapter.label}
            variant="primary"
            busy={reader.creating === "page"}
            disabled={readOnly}
            onclick={() =>
              void reader.createChapter(newChapter.volume_id, "page")}
          />
          <NewDraftButton
            label={t("library.draft.new_here")}
            busy={creatingDraft}
            locked={readOnly}
            onclick={() => home && newDraft(home)}
          />
          <span class="menu">
            <MenuButton
              items={[
                {
                  id: "settings",
                  label: t("library.settings.open"),
                  disabled: readOnly,
                },
              ]}
              label={t("library.settings.menu")}
              onselect={() => (settingsOpen = true)}
            >
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <path d="M6 12h.01M12 12h.01M18 12h.01" />
              </svg>
            </MenuButton>
          </span>
        </div>
        {#if reader.createError?.spot === "page"}
          <ErrorState error={reader.createError.error} />
        {/if}
      </div>
    </header>

    <div class="page-tabs">
      <Tabs
        label={t("library.story.tabs")}
        tabs={tabItems}
        selected={shownTab}
        controlled
        onselect={(id: string) => ontab(id === CHAPTERS ? undefined : id)}
      >
        {#snippet panel(selected)}
          {@const view = tabs.find(({ id }) => id === selected)}
          {#if view}
            <!-- Màn đọc Truyện, và số Chương, một lần lúc dựng. -->
            {#key `${storyId} ${tabFirst}`}
              <view.component
                params={tabParams}
                onback={() => ontab(undefined)}
              />
            {/key}
          {:else}
            {@render chaptersPanel(shown)}
          {/if}
        {/snippet}
      </Tabs>
    </div>
  {/if}
</article>

<!-- Ngoài nhánh trên: đọc lại trang lỗi thì hộp vẫn còn để báo xong và cho Hoàn tác. -->
{#if settingsOpen && loaded !== null}
  {#key storyId}
    <StorySettingsDialog
      {library}
      {storyId}
      story={loaded.story.story.title || t("library.story.untitled")}
      {mainChapters}
      onrenumbered={onchanged}
      onclosed={settingsClosed}
    />
  {/key}
{/if}

{#snippet chaptersPanel(shown: StoryRead)}
  {@const story = shown.story}
  <div class="chapters">
    <section aria-labelledby="story-outside">
      {#if chapterList && block}
        {@render chapterList(block)}
      {:else}
        {@render outsideTitle()}
        <ChapterList
          chapters={groups.get(null) ?? []}
          empty={t("library.story.outside_volume_empty")}
          docHref={chapterHref}
          {readOnly}
          onrename={renameChapter}
        />
      {/if}
      {#if story.volumes.length > 0}
        <button
          type="button"
          class="add-chapter outside"
          aria-busy={reader.creating === "outside"}
          disabled={readOnly}
          onclick={() => void reader.createChapter(null, "outside")}
        >
          {t("library.story.add_outside_chapter")}
        </button>
        {#if reader.createError?.spot === "outside"}
          <ErrorState error={reader.createError.error} />
        {/if}
      {/if}
    </section>

    <section aria-labelledby="story-volumes">
      <div class="section-head">
        <h2 id="story-volumes" tabindex="-1" bind:this={volumesHeading}>
          {t("library.story.volumes")}
        </h2>
        <span class="new-volume">
          <Button
            label={t("library.story.new_volume")}
            busy={creatingVolume}
            disabled={readOnly}
            onclick={() => void createVolume(story)}
          />
        </span>
        {#if story.volumes.length > 0}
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
      {#if volumeError !== null}
        <ErrorState error={volumeError} />
      {/if}
      {#if story.volumes.length === 0}
        <p class="muted">{t("library.story.volumes_empty")}</p>
      {:else if view === "grid"}
        <ul class="volume-grid">
          {#each story.volumes as volume, index (volume.volume_id)}
            {@const number = index + 1}
            {@const chapters = groups.get(volume.volume_id) ?? []}
            <li class="volume-card">
              <a
                class="volume-cover placeholder"
                bind:this={covers[volume.volume_id]}
                href={volumeHref(volume.volume_id)}
                aria-label={volumeCoverLabel(number, volume.title)}
              >
                <StoredImage
                  assetId={volume.cover_asset_id}
                  read={readVolumeCover}
                  covers={images}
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
                {#if gridRename === volume.volume_id}
                  <EditableTitle
                    bind:this={volumeTitles[volume.volume_id]}
                    bind:editing={
                      () => renaming.has(volume.volume_id),
                      (next: boolean) => {
                        if (next) renaming.add(volume.volume_id);
                        else {
                          renaming.delete(volume.volume_id);
                          gridRename = null;
                        }
                      }
                    }
                    value={volume.title}
                    untitled={t("library.story.volume_untitled")}
                    {readOnly}
                    onsave={(opId: OpId, title: string) =>
                      renameVolume(volume, opId, title)}
                    returnFocus={() => covers[volume.volume_id]}
                  />
                {:else}
                  <b>{volumeFullTitle(number, volume.title)}</b>
                {/if}
                <small>{chapterCountText(chapters.length)}</small>
                <button
                  type="button"
                  class="add-chapter"
                  aria-busy={reader.creating === volume.volume_id}
                  disabled={readOnly}
                  onclick={() =>
                    void reader.createChapter(
                      volume.volume_id,
                      volume.volume_id,
                    )}
                >
                  {t("library.story.volume_new_chapter", { number })}
                </button>
                {#if reader.createError?.spot === volume.volume_id}
                  <ErrorState error={reader.createError.error} />
                {/if}
              </span>
            </li>
          {/each}
        </ul>
      {:else}
        {#each story.volumes as volume, index (volume.volume_id)}
          {@const number = index + 1}
          {@const chapters = groups.get(volume.volume_id) ?? []}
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
                covers={images}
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
                <div class="volume-actions">
                  <!-- Tên đọc giữ tên Quyển: chữ hiện giống nhau ở mọi Quyển, còn bìa đã có tên đọc riêng. -->
                  <a
                    href={volumeHref(volume.volume_id)}
                    aria-label={t("library.story.open_volume", {
                      title: volume.title || t("library.story.volume_untitled"),
                    })}
                  >
                    {t("library.story.open_volume_short")}
                  </a>
                  <button
                    type="button"
                    class="add-chapter"
                    aria-busy={reader.creating === volume.volume_id}
                    disabled={readOnly}
                    onclick={() =>
                      void reader.createChapter(
                        volume.volume_id,
                        volume.volume_id,
                      )}
                  >
                    {t("library.story.volume_new_chapter", { number })}
                  </button>
                </div>
                {#if reader.createError?.spot === volume.volume_id}
                  <ErrorState error={reader.createError.error} />
                {/if}
                <ChapterList
                  {chapters}
                  empty={t("library.volume.chapters_empty")}
                  docHref={chapterHref}
                  {readOnly}
                  onrename={renameChapter}
                />
              </details>
            </div>
          </div>
        {/each}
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
  </div>
{/snippet}

<style>
  .story,
  .chapters {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
  }

  /* Cùng cỡ với dải tab của Thư viện (`LibraryGroups`; B2 `.sh-tab`): cao 44 px (32 + 12), đệm 14 px (12 + 2), cách
     nhau 2 px. Chỉ dải ngoài cùng, vì màn trong tab có thể có hàng tab riêng. */
  .page-tabs > :global(.tabs > [role="tablist"]) {
    gap: calc(var(--space-1) / 2);
  }

  .page-tabs > :global(.tabs > [role="tablist"] > [role="tab"]) {
    min-block-size: calc(var(--control-height) + var(--space-3));
    padding-inline: calc(var(--space-3) + var(--space-1) / 2);
  }

  /* Trong suốt chứ không gỡ: chỗ, focus và cuộn chạy như thường trong lúc đợi (phiếu P-E79). */
  .story.waiting > :not(.back) {
    opacity: 0;
  }

  .story {
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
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

  .menu svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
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

  h2:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  /* Cạnh tên khối; bộ chọn kiểu xem vẫn ở cuối hàng. */
  .new-volume {
    margin-inline-end: auto;
  }

  /* Bộ chọn hai lựa chọn như `.seg` của canvas A0: radio gốc nên Tab vào lựa chọn đang chọn, mũi tên đổi. */
  .segmented {
    display: inline-flex;
    border: var(--border-width) solid var(--color-control-line);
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

  /* Đệm bù bằng lề âm: nền khi rê rộng hơn chữ mà chữ và bút giữ nguyên chỗ. */
  summary {
    display: flex;
    gap: var(--space-3);
    align-items: baseline;
    margin: calc(var(--space-1) * -1) calc(var(--space-2) * -1);
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-control);
    cursor: pointer;
  }

  /* Bút nằm trên dòng nhưng ngoài `<summary>`; rê lên bút vẫn là rê trên dòng. */
  summary:hover,
  .volume-main:has(> .volume-rename:hover) > details > summary {
    background: var(--color-bg-side);
  }

  /* Mũi tên chỉ để nhìn (chữ thay thế rỗng): `<details>` đã báo trạng thái gập cho trình đọc màn hình. */
  summary::before {
    content: "▸" / "";
    flex: none;
    inline-size: var(--space-4);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
  }

  details[open] > summary::before {
    content: "▾" / "";
  }

  summary .muted {
    font-size: var(--font-size-label);
  }

  summary[hidden] {
    display: none;
  }

  /* Chỗ của bút ở cuối dòng; tên dài không chạy xuống dưới bút. */
  summary.renamable {
    padding-inline-end: calc(var(--space-5) + var(--space-2) * 2);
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
    padding-inline-start: calc(var(--space-4) + var(--space-3));
    font-size: var(--font-size-heading);
    font-weight: var(--font-weight-strong);
  }

  .volume-rename.editing.open {
    margin-block-end: var(--space-2);
  }

  .volume-rename.editing span {
    flex: none;
  }

  .volume-rename .muted {
    margin-inline-start: var(--space-2);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-regular);
  }

  .volume-title {
    font-size: var(--font-size-heading);
    font-weight: var(--font-weight-strong);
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

  .add-chapter.outside {
    margin-block-start: var(--space-2);
  }

  .add-chapter[aria-busy="true"] {
    cursor: progress;
  }

  .add-chapter:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .add-chapter:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  /* Thẳng hàng với tên Quyển, sau mũi tên; hai lệnh cách nhau 18 px như `.sh-bact` của canvas A0. */
  .volume-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) calc(var(--space-3) * 1.5);
    margin-block-end: var(--space-2);
    padding-inline-start: calc(var(--space-4) + var(--space-3));
  }

  .volume-actions > * {
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
    text-decoration: none;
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
    box-shadow: var(--shadow-thumb);
  }

  .volume-thumb:hover,
  .volume-cover:hover {
    box-shadow: var(--shadow-cover-hover);
    filter: brightness(1.06);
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
    box-shadow: var(--shadow-cover);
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
    font-size: var(--font-size-secondary);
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
