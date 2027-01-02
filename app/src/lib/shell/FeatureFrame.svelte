<!-- Khung xem một màn đã đăng ký theo `place` (phiếu P-B62): màn bảng công cụ và màn tab xem được trước khi
     khung thật (P-B63, P-B64) gộp. Ở bản dev có thêm thanh chọn tình huống. -->
<script lang="ts">
  import { t } from "../i18n/translate";
  import Dropdown from "../ui/overlay/Dropdown.svelte";
  import {
    previewsAvailable,
    type FeatureView,
    type FeatureViewProps,
  } from "./registry";
  import { VIEW_STATES, viewState, withViewState } from "./view-state";

  interface Props {
    view: FeatureView;
    params: URLSearchParams;
    listHref: string;
    onback: () => void;
    backTo?: string | undefined;
    onopendoc?: FeatureViewProps["onopendoc"];
    // Đổi tham số của màn đang xem, không thêm mục lịch sử.
    onparams: (params: URLSearchParams) => void;
  }

  let { view, params, listHref, onback, backTo, onopendoc, onparams }: Props =
    $props();

  const stateOptions = VIEW_STATES.map((value) => ({
    value,
    label: t(`shell.preview.state.${value}`),
  }));
</script>

<div class="feature">
  {#if previewsAvailable()}
    <div class="toolbar">
      <a href={listHref}>{t("shell.preview.title")}</a>
      <span class="title">{t(view.titleKey)}</span>
      <Dropdown
        label={t("shell.preview.state_label")}
        options={stateOptions}
        value={viewState(params)}
        onchange={(value: string) => onparams(withViewState(params, value))}
      />
    </div>
  {/if}
  {#if view.place === "tab" && !view.needsStory}
    <!-- Dải giả, chỉ để thấy màn dưới một dải tab; dải thật ở P-B63. Màn theo Truyện mở bằng địa chỉ riêng vẫn có đầu
         trang của nó. -->
    <div class="tab-strip" aria-hidden="true" data-feature-tabs>
      <span>{t(view.titleKey)}</span>
    </div>
  {/if}
  <div class="view {view.place}" data-feature-frame={view.place}>
    <view.component {params} {onback} {backTo} {onopendoc} />
  </div>
</div>

<style>
  .feature {
    display: flex;
    flex-direction: column;
    min-block-size: calc(100vh - var(--frame-height));
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
    color: var(--color-text);
  }

  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-4);
    padding: var(--space-2) var(--space-4);
    border-block-end: var(--border-width) solid var(--color-line);
    background: var(--color-chrome);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .toolbar a {
    color: var(--color-accent);
  }

  .title {
    flex: 1;
    font-weight: var(--font-weight-strong);
  }

  .tab-strip {
    display: flex;
    block-size: calc(var(--control-height) + var(--space-3));
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .tab-strip span {
    display: flex;
    align-items: center;
    padding-inline: var(--space-4);
    border-block-end: var(--focus-ring-width) solid var(--color-accent);
    font-size: var(--font-size-body);
  }

  .view {
    box-sizing: border-box;
    flex: 1;
    inline-size: 100%;
  }

  /* Cùng bề rộng và lề với các trang có sẵn trong vùng giữa (`.content` của App.svelte). */
  .library,
  .story,
  .settings {
    max-inline-size: var(--content-max-width);
    padding: var(--space-6);
  }

  /* Cột công cụ 320 px (32 × 10) sát mép phải. */
  .tool {
    align-self: flex-end;
    inline-size: calc(var(--space-6) * 10);
    max-inline-size: 100%;
    border-inline-start: var(--border-width) solid var(--color-line);
    background: var(--color-paper);
  }

  @media (width < 840px) {
    .library,
    .story,
    .settings {
      padding: var(--space-4);
    }
  }
</style>
