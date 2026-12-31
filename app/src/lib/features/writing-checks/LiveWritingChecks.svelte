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
  const story = $derived(host.place?.story_id ?? null);
  const language = $derived(checkLanguage(host.lang));
  const stored = $derived(live.namesOf(story));
  // Đọc tên lỗi thì vẫn kiểm được phần còn lại.
  const namesReady = $derived(
    host.place !== null &&
      (story === null ||
        stored !== null ||
        live.errorOf("names") !== undefined),
  );
  const ready = $derived(
    namesReady && live.itemsRead && book.doc === docKey ? paragraphs : null,
  );
  const names = $derived(stored ? namedTexts(stored.names) : []);
  const report = $derived(
    ready &&
      checkText({
        paragraphs: ready,
        language,
        limits: language && limitsFor(language),
        names,
        dismissals: book.dismissed,
        off: book.off,
      }),
  );

  $effect(() => book.watch());

  const readDismissals = (doc: DocTarget) => void live.loadDismissals(doc);
  const readNames = () => {
    if (story !== null) void live.loadNames(story);
  };
  $effect(() => {
    void docKey;
    untrack(() => readDismissals(host.target));
  });
  $effect(() => {
    void visit;
    void story;
    untrack(readNames);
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
      marks.clear();
      watch?.stop();
      watch = undefined;
      marker = undefined;
      paragraphs = null;
    };
  });

  // Điều vừa bỏ qua thì thôi tô. So bằng ID: đổi khác của sổ, như mở thêm dòng, không tính.
  const dismissedIds = $derived(book.dismissed.map(({ id }) => id).join());
  $effect(() => {
    void dismissedIds;
    untrack(() => marker?.clear());
  });

  function goTo(key: string): void {
    const go = () => {
      if (marker?.active?.key === key) {
        marker.clear();
        return;
      }
      flushSync(() => watch?.flush());
      const ranges = report && rangesOf(report, key);
      if (ranges) marker?.start(key, ranges);
    };
    if (tools) tools.leaveWindow(go);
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

{#if host.placeError}
  <ErrorState error={host.placeError} onretry={host.retryPlace} />
{/if}
{#if live.errorOf("dismissals") !== undefined}
  <ErrorState
    error={live.errorOf("dismissals")}
    onretry={() => readDismissals(host.target)}
  />
{/if}
{#if story !== null && live.errorOf("names") !== undefined}
  <ErrorState error={live.errorOf("names")} onretry={readNames} />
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
{#if report || (!host.placeError && live.errorOf("dismissals") === undefined && live.errorOf("items") === undefined)}
  <WritingChecks
    {report}
    {language}
    place={host.place?.kind === "chapter" ? "chapter" : "draft"}
    situation={host.readOnly ? "read_only" : "normal"}
    {book}
    goal={host.place?.kind === "chapter" ? host.chapterLength : undefined}
    wiki={stored?.shown ? stored.names : null}
    showNotice={false}
    ongo={goTo}
    active={marker?.active}
    onstep={(by: -1 | 1) => marker?.step(by)}
    onclear={() => marker?.clear()}
    onopen={openProfile}
    onlink={() => undefined}
    onreview={() => undefined}
  />
{/if}

<style>
  /* Trang viết nằm ngoài cột nên lớp tô phải là lớp chung. */
  :global(.ProseMirror .check-hit) {
    border-radius: var(--border-width);
    background: var(--color-find);
  }

  :global(.ProseMirror .check-here) {
    background: var(--color-find-current);
  }

  /* Chế độ tương phản của Windows bỏ màu nền tự đặt. */
  @media (forced-colors: active) {
    :global(.ProseMirror .check-hit) {
      forced-color-adjust: none;
      background: Mark;
      color: MarkText;
    }

    :global(.ProseMirror .check-here) {
      forced-color-adjust: none;
      background: Highlight;
      color: HighlightText;
    }
  }
</style>
