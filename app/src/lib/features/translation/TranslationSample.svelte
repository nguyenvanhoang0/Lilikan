<!-- Đối chiếu bản dịch trên dữ liệu mẫu (phiếu P-B86), xem ở `#/p/translation`. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import { TRANSLATION_LANGUAGES } from "../../text/languages";
  import { currentPoint, shortVersionName, versionName } from "./model";
  import {
    createTranslation,
    editOriginal,
    linkDraft,
    markReviewed,
    ORIGINAL_CONTENT,
    readComparison,
    sampleState,
    type Opened,
  } from "./sample";
  import TranslationView from "./TranslationView.svelte";

  let { params }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  // «Thử lại» đưa về bình thường, cho tới khi đổi tình huống.
  let current = $derived(situation);

  // Đổi tình huống thì về dữ liệu đầu, như tải lại trang.
  let sample = $derived(sampleState(situation !== "first"));
  const comparison = $derived(readComparison(sample));

  function mark(versionId: string): void {
    const item = comparison.translations.find(
      ({ version_id }) => version_id === versionId,
    );
    const { state, undo } = markReviewed(sample, versionId);
    const point = currentPoint(state.original);
    if (!item || !point) return;
    sample = state;
    const name = versionName(item.languageTag, item);
    showToast({
      message: t("translation.review.marked", {
        name,
        version: shortVersionName(state.original.languageTag, point.version),
      }),
      ...(undo && {
        onundo: () => {
          sample = undo(sample);
          showToast({ message: t("translation.review.undone", { name }) });
        },
      }),
    });
  }

  function add(opened: Opened | null): string | null {
    if (!opened) return null;
    sample = opened.state;
    return opened.versionId;
  }

  let host = $state<HTMLElement>();
  let windowWidth = $state(0);
  let top = $state(0);

  // Khung xem của vỏ chỉ có chiều cao tối thiểu; hai khung cần chiều cao cố định để tự cuộn. Thanh chọn tình
  // huống phía trên có thể xuống dòng khi cửa sổ đổi bề rộng.
  $effect(() => {
    void windowWidth;
    const view = host?.ownerDocument.defaultView;
    if (host && view) top = host.getBoundingClientRect().top + view.scrollY;
  });
</script>

<svelte:window bind:innerWidth={windowWidth} />

<div class="sample" bind:this={host} style:--top={`${top}px`}>
  {#key situation}
    <TranslationView
      {comparison}
      originalContent={ORIGINAL_CONTENT}
      languages={TRANSLATION_LANGUAGES}
      situation={current}
      onedit={() => (sample = editOriginal(sample, Date.now()))}
      onmark={mark}
      oncreate={(tag: string, revisionId: string) =>
        add(createTranslation(sample, tag, revisionId))}
      onlink={(docId: string, revisionId: string) =>
        add(linkDraft(sample, docId, revisionId))}
      onretry={() => (current = "normal")}
    />
  {/key}
</div>

<style>
  .sample {
    block-size: calc(100vh - var(--top));
  }
</style>
