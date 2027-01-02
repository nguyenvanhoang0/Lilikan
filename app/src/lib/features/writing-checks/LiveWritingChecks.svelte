<!-- Cột Kiểm tra của Soạn thảo trên bản văn thật (phiếu P-E27): đọc bài của khung đang sửa sau khi ngừng gõ, so với
     tên Wiki và điều đã bỏ qua trong kho. -->
<script lang="ts">
  import { flushSync, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import { checksHost, toolHost } from "../tool-rail/context";
  import { checkText, rangesOf } from "./checks";
  import { checkLanguage, limitsFor } from "./limits";
  import { docKeyOf, liveChecks } from "./live-checks";
  import { CheckMarker, watchText, type TextWatch } from "./live-text";
  import type { CheckParagraph } from "./tokens";
  import { namedTexts, type WikiEntry } from "./wiki";
  import WritingChecks from "./WritingChecks.svelte";

  // eslint-disable-next-line no-empty-pattern -- Cột không dùng tham số của tuyến.
  let {}: FeatureViewProps = $props();

  const app = appCommands();
  const host = checksHost();
  const tools = toolHost();
  const live = liveChecks(app);
  const { book } = live;

  let paragraphs = $state.raw<readonly CheckParagraph[] | null>(null);
  let marker = $state.raw<CheckMarker>();
  let watch: TextWatch | undefined;
  // Tăng khi trở lại cửa sổ: hồ sơ có thể đã đổi ở nơi khác.
  let visit = $state(0);

  const editor = $derived(host.editor);
  const docKey = $derived(docKeyOf(host.target));
  // Null là bài ngoài Truyện; chưa biết chỗ của bài thì chưa đọc tên.
  const story = $derived(host.place ? host.place.story_id : undefined);
  const language = $derived(checkLanguage(host.lang));
  const stored = $derived(story === undefined ? null : live.namesOf(story));
  // Đọc tên lỗi thì vẫn kiểm được phần còn lại.
  const namesReady = $derived(
    story !== undefined &&
      (stored !== null || live.errorOf("names") !== undefined),
  );
  // Chưa đọc được điều đã bỏ qua của bài này: vẫn đếm chữ được, chưa báo từ và câu được.
  const unread = $derived(
    book.doc === docKey ? undefined : live.errorOf("dismissals"),
  );
  const ready = $derived(
    namesReady &&
      live.itemsRead &&
      (book.doc === docKey || unread !== undefined)
      ? paragraphs
      : null,
  );
  const names = $derived(stored ? namedTexts(stored.names) : []);
  const report = $derived(
    ready &&
      checkText({
        paragraphs: ready,
        language,
        limits: language && limitsFor(language),
        names,
        dismissals: unread === undefined ? book.dismissed : [],
        off: book.off,
      }),
  );

  $effect(() => book.watch());

  const readDismissals = (doc: DocTarget, again = false) =>
    void live.loadDismissals(doc, again);
  const readNames = (again = false) => {
    if (story !== undefined) void live.loadNames(story, again);
  };
  $effect(() => {
    void docKey;
    untrack(() => readDismissals(host.target));
  });
  $effect(() => {
    void visit;
    void story;
    untrack(() => readNames());
  });
  $effect(() => {
    untrack(() => void live.loadItems());
  });

  $effect(() => {
    const current = editor;
    if (!current) return;
    const marks = new CheckMarker(current);
    marker = marks;
    watch = watchText(current, (next) => (paragraphs = next));
    return () => {
      marks.release();
      watch?.stop();
      watch = undefined;
      marker = undefined;
      paragraphs = null;
    };
  });

  // Điều vừa bỏ qua thì thôi tô. So bằng ID: đổi khác của sổ, như mở thêm dòng, không tính.
  const dismissedIds = $derived(book.dismissed.map(({ id }) => id).join());
  let seenIds: string | undefined;
  $effect(() => {
    const ids = dismissedIds;
    // Lượt đầu là bảng vừa mở, có khi trong cửa sổ lớn: cột có thể đang tô.
    if (seenIds !== undefined && seenIds !== ids)
      untrack(() => marker?.clear());
    seenIds = ids;
  });

  function goTo(key: string): void {
    const marks = marker;
    if (!marks) return;
    const again = marks.active?.key === key;
    // Nơi này vừa sửa xong thì lượt bấm là để tới nơi kế, không phải để thôi tô (phiếu P-G95).
    if (again && marks.active?.total !== 0) {
      marks.clear();
      return;
    }
    // Tính xong trước khi rời cửa sổ lớn: bảng ở đó bị gỡ cùng cửa sổ, còn chỗ tô là của editor.
    flushSync(() => watch?.flush());
    const ranges = report && rangesOf(report, key);
    if (!ranges) {
      if (again) marks.clear();
      return;
    }
    const go = () => marks.start(key, ranges);
    if (tools)
      tools.leaveWindow(go, `[data-check-row="${CSS.escape(key)}"] [data-go]`);
    else go();
  }

  function openProfile({ id }: WikiEntry): void {
    app.navigate({
      page: "feature",
      id: "wiki-profile",
      params: new URLSearchParams({ id }),
    });
  }
</script>

<svelte:window onfocus={() => (visit += 1)} />

<div class="live">
  {#if host.placeError}
    <ErrorState error={host.placeError} onretry={host.retryPlace} />
  {/if}
  {#if live.errorOf("items") !== undefined}
    <ErrorState
      error={live.errorOf("items")}
      onretry={() => void live.loadItems()}
    />
  {/if}
  {#if live.itemsError !== undefined}
    <ErrorState
      error={live.itemsError}
      message={t("writing_checks.failed.items")}
      onretry={() => live.retryItems()}
    />
  {/if}
  {#if report || (!host.placeError && live.errorOf("items") === undefined)}
    <WritingChecks
      {report}
      {language}
      place={host.place?.kind === "chapter" ? "chapter" : "draft"}
      situation={host.readOnly ? "read_only" : "normal"}
      {book}
      goal={host.place?.kind === "chapter" ? host.chapterLength : undefined}
      wiki={stored?.shown ? stored.names : null}
      showNotice={false}
      {unread}
      onreread={() => readDismissals(host.target, true)}
      wikiError={story === undefined ? undefined : live.errorOf("names")}
      onrereadwiki={() => readNames(true)}
      ongo={goTo}
      active={marker?.active}
      onstep={(by: -1 | 1) => marker?.step(by)}
      onclear={() => marker?.clear()}
      onopen={openProfile}
      onlink={() => undefined}
      onreview={() => undefined}
    />
  {/if}
</div>

<style>
  .live {
    display: grid;
    gap: var(--space-4);
  }

  .live > :global(*) {
    min-inline-size: 0;
  }
</style>
