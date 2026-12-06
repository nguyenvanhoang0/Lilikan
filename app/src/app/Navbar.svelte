<!-- Thanh điều hướng của vỏ (phiếu P-B03, A1.1 §2): Logo · Thư viện · Tìm kiếm · Trở lại vùng viết ·
     (khoảng trống) · Cài đặt. Đích đang ở mang aria-current="page". Tìm kiếm, vùng viết và Cài đặt chưa có
     trang ở phiếu này nên ở trạng thái Tắt (aria-disabled); vùng viết tắt vì chưa mở tài liệu (A1.1 §2). -->
<script lang="ts">
  import { t } from "../lib/i18n/translate";

  interface Props {
    // Đang ở Thư viện hoặc một trang con của Thư viện (Truyện, Quyển).
    inLibrary: boolean;
    libraryHref: string;
  }

  let { inLibrary, libraryHref }: Props = $props();
</script>

<nav class="rail" aria-label={t("shell.nav.label")}>
  <span class="logo" role="img" aria-label={t("shell.nav.logo")}>L</span>
  <a
    class="item"
    href={libraryHref}
    aria-current={inLibrary ? "page" : undefined}
  >
    {t("shell.nav.library")}
  </a>
  <button type="button" class="item" aria-disabled="true">
    {t("shell.nav.search")}
  </button>
  <button
    type="button"
    class="item"
    aria-disabled="true"
    title={t("shell.nav.write_unavailable")}
  >
    {t("shell.nav.write")}
  </button>
  <span class="spacer"></span>
  <button type="button" class="item" aria-disabled="true">
    {t("shell.nav.settings")}
  </button>
</nav>

<style>
  .rail {
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: var(--space-1);
    block-size: 100%;
    padding: var(--space-3) var(--space-2);
    background: var(--color-rail);
    color: var(--color-rail-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .logo {
    align-self: center;
    margin-block-end: var(--space-3);
    font-size: var(--font-size-heading);
    font-weight: var(--font-weight-strong);
  }

  .item {
    display: flex;
    align-items: center;
    min-block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: 0;
    border-radius: var(--radius-control);
    background: none;
    color: inherit;
    font: inherit;
    text-align: start;
    text-decoration: none;
    cursor: pointer;
  }

  .item:hover {
    background: var(--color-rail-active);
  }

  .item[aria-current="page"] {
    background: var(--color-rail-active);
    font-weight: var(--font-weight-strong);
  }

  .item[aria-disabled="true"] {
    opacity: 0.45;
    cursor: default;
  }

  .item[aria-disabled="true"]:hover {
    background: none;
  }

  .item:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(var(--focus-ring-width) * -1);
  }

  .spacer {
    flex: 1;
  }
</style>
