<!--
  Vùng viết mẫu cạnh mục Kiểm tra (phiếu P-B98), xem ở `#/p/writing-checks-page`. `?doc=draft` là bản thảo độc lập,
  `?doc=english` là bài tiếng Anh; `?width=` đổi bề rộng cột từ 240 px, tới 640 px để xem bố cục hai cột của khung.
-->
<script lang="ts">
  import { flushSync } from "svelte";
  import type { DocEditor as DocEditorApi } from "../../editor/create-editor";
  import DocEditor from "../../editor/DocEditor.svelte";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { openCount } from "./check-book";
  import { rangesOf, type CheckReport } from "./checks";
  import { CheckMarker, watchText, type TextWatch } from "./live-text";
  import { checkSample, sampleContent, type SampleDoc } from "./sample";
  import SampleChecks from "./SampleChecks.svelte";
  import type { CheckParagraph } from "./tokens";

  let { params }: FeatureViewProps = $props();

  const PANEL_WIDTH = { min: 240, max: 640, start: 280 };
  const DOCS: readonly SampleDoc[] = ["chapter", "draft", "english"];

  const situation = $derived(viewState(params));
  const doc = $derived(
    DOCS.find((item) => item === params.get("doc")) ?? "chapter",
  );
  const lang = $derived(doc === "english" ? "en" : "vi");
  // Đổi bài hay đổi giữa bài trống, bài dài và bài thường thì dựng lại editor.
  const textKey = $derived(
    `${doc}-${situation === "first" || situation === "many" ? situation : "normal"}`,
  );
  const sample = $derived(checkSample(doc));
  const width = $derived(
    Math.min(
      PANEL_WIDTH.max,
      Math.max(
        PANEL_WIDTH.min,
        Number(params.get("width")) || PANEL_WIDTH.start,
      ),
    ),
  );
  const writable = $derived(
    situation !== "read_only" && situation !== "busy" && situation !== "locked",
  );

  let root = $state<HTMLElement>();
  let host = $state<{ docEditor(): DocEditorApi | null }>();
  let windowWidth = $state(0);
  let top = $state(0);
  let paragraphs = $state.raw<readonly CheckParagraph[] | null>(null);
  let report = $state.raw<CheckReport | null>(null);
  let marker = $state.raw<CheckMarker>();
  let watch: TextWatch | undefined;

  const editor = () => host?.docEditor()?.editor;
  const count = $derived(openCount(report, sample.book.hidden));

  $effect(() => {
    void windowWidth;
    void situation;
    const view = root?.ownerDocument.defaultView;
    if (root && view) top = root.getBoundingClientRect().top + view.scrollY;
  });

  $effect(() => {
    const current = editor();
    if (!current) return;
    marker = new CheckMarker(current);
    watch = watchText(current, (next) => (paragraphs = next));
    return () => {
      watch?.stop();
      watch = undefined;
      marker = undefined;
      paragraphs = null;
    };
  });

  $effect(() => {
    editor()?.setEditable(writable, false);
  });

  // Điều vừa bỏ qua thì thôi tô; kho chỉ đọc không gõ được nên không tự hết.
  const dismissedIds = $derived(
    sample.book.dismissed.map(({ id }) => id).join(),
  );
  $effect(() => {
    void dismissedIds;
    marker?.clear();
  });

  function goTo(key: string): void {
    if (marker?.active?.key === key) {
      marker.clear();
      return;
    }
    flushSync(() => watch?.flush());
    const ranges = report && rangesOf(report, key);
    if (ranges) marker?.start(key, ranges);
  }
</script>

<svelte:window bind:innerWidth={windowWidth} />

<div class="sample" bind:this={root} style:--top={`${top}px`}>
  <div class="notices"><ViewStateNotice state={situation} /></div>
  <div class="split" style:--panel={`${width}px`}>
    <div class="writing" data-writing>
      <p class="crumb">{t(`writing_checks.page.${doc}`)}</p>
      {#if situation === "loading"}
        <LoadingState />
      {:else}
        {#key textKey}
          <DocEditor
            bind:this={host}
            content={sampleContent(situation, doc)}
            label={t("writing_checks.page.editor")}
            {lang}
          />
        {/key}
      {/if}
    </div>
    <aside aria-labelledby="writing-checks-title">
      <h2 id="writing-checks-title">
        {t("writing_checks.title")}
        <!-- Số này sẽ nằm trên nút của ray khi ray nhận được số. -->
        {#if count > 0}<span data-open-count>{count}</span>{/if}
      </h2>
      <SampleChecks
        {paragraphs}
        {sample}
        {doc}
        {lang}
        {situation}
        showNotice={false}
        ongo={goTo}
        active={marker?.active}
        onstep={(by: -1 | 1) => marker?.step(by)}
        onclear={() => marker?.clear()}
        bind:report
      />
    </aside>
  </div>
</div>

<style>
  .sample {
    display: flex;
    flex-direction: column;
    block-size: calc(100vh - var(--top));
    overflow: hidden;
  }

  .notices :global(> *) {
    margin: var(--space-3) var(--space-6);
  }

  .split {
    display: grid;
    flex: 1;
    grid-template-columns: minmax(0, 1fr) var(--panel);
    min-block-size: 0;
  }

  .writing {
    overflow: auto;
    padding: var(--space-5) var(--space-6);
    background: var(--color-paper);
  }

  .writing :global(.check-hit) {
    border-radius: var(--border-width);
    background: var(--color-find);
  }

  /* Chế độ tương phản của Windows bỏ màu nền tự đặt. */
  @media (forced-colors: active) {
    .writing :global(.check-hit) {
      forced-color-adjust: none;
      background: Mark;
      color: MarkText;
    }
  }

  aside {
    box-sizing: border-box;
    overflow: auto;
    padding: var(--space-3);
    border-inline-start: var(--border-width) solid var(--color-line);
    background: var(--color-bg);
    font-family: var(--font-ui);
  }

  h2 {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: 0 0 var(--space-3);
    font-size: var(--font-size-heading);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-heading);
  }

  h2 span,
  .crumb {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .crumb {
    margin: 0 0 var(--space-4);
  }
</style>
