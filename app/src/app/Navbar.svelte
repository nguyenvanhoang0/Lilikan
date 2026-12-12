<!-- Thanh điều hướng của vỏ (phiếu P-B03, A1.1 §2): Logo · Thư viện · Tìm kiếm · Trở lại vùng viết ·
     (khoảng trống) · Cài đặt. Đích đang ở mang aria-current="page". Tìm kiếm, vùng viết và Cài đặt chưa có
     trang ở phiếu này nên ở trạng thái Tắt (aria-disabled); vùng viết tắt vì chưa mở tài liệu (A1.1 §2).
     Dưới 840 px thanh chuyển Gọn, chỉ biểu tượng, nút 40 px (L3 §1–2); tên truy cập giữ bằng aria-label,
     chú giải bằng title. -->
<script lang="ts">
  import { t } from "../lib/i18n/translate";

  interface Props {
    // Đang ở Thư viện hoặc một trang con của Thư viện (Truyện, Quyển).
    inLibrary: boolean;
    libraryHref: string;
    vaultClosed?: boolean;
  }

  let { inLibrary, libraryHref, vaultClosed = false }: Props = $props();
</script>

{#snippet icon(path: string)}
  <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
    <path
      d={path}
      fill="none"
      stroke="currentColor"
      stroke-width="1.8"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
  </svg>
{/snippet}

<nav
  class="rail"
  class:vault-closed={vaultClosed}
  aria-label={t("shell.nav.label")}
>
  {#if !vaultClosed}
    <span class="logo" role="img" aria-label={t("shell.nav.logo")}>L</span>
    <a
      class="item"
      href={libraryHref}
      aria-current={inLibrary ? "page" : undefined}
      aria-label={t("shell.nav.library")}
      title={t("shell.nav.library")}
    >
      {@render icon("M4 4h4v16H4ZM10 4h4v16h-4ZM16 5.5l3.4-.9 3.1 14.8-3.4.9Z")}
      <span data-nav-label>{t("shell.nav.library")}</span>
    </a>
    <button
      type="button"
      class="item"
      aria-disabled="true"
      aria-label={t("shell.nav.search")}
      title={t("shell.nav.search")}
    >
      {@render icon(
        "M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13ZM15.5 15.5 20 20",
      )}
      <span data-nav-label>{t("shell.nav.search")}</span>
    </button>
    <button
      type="button"
      class="item"
      aria-disabled="true"
      aria-label={t("shell.nav.write")}
      title={t("shell.nav.write_unavailable")}
    >
      {@render icon("M4 20h4L19 9l-4-4L4 16ZM13.5 6.5l4 4")}
      <span data-nav-label>{t("shell.nav.write")}</span>
    </button>
    <span class="spacer"></span>
  {/if}
  <button
    type="button"
    class="item"
    aria-disabled="true"
    aria-label={t("shell.nav.settings")}
    title={t("shell.nav.settings")}
  >
    {@render icon(
      "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6ZM12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M5.3 18.7l2.1-2.1M16.6 7.4l2.1-2.1",
    )}
    <span data-nav-label>{t("shell.nav.settings")}</span>
  </button>
  {#if vaultClosed}
    <button
      type="button"
      class="item"
      aria-disabled="true"
      aria-label={t("shell.nav.help")}
      title={t("shell.nav.help")}
    >
      {@render icon(
        "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20ZM9 9a3 3 0 1 1 4.6 2.5c-1 .6-1.6 1.2-1.6 2.5M12 17h.01",
      )}
    </button>
  {/if}
</nav>

<style>
  .rail {
    /* Vùng bấm tối thiểu 40 px ở mọi cỡ thanh (L3 §2; bất biến vỏ 2 ở Tổng hợp quyết định XII), dựng từ
       thang khoảng cách: 40 = 32 + 8. */
    --rail-target: calc(var(--space-6) + var(--space-2));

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
    gap: var(--space-2);
    min-inline-size: var(--rail-target);
    min-block-size: var(--rail-target);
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

  .icon {
    flex: none;
    inline-size: 1.25em;
    block-size: 1.25em;
  }

  /* Gọn dưới 840 px (L3 §1): chỉ biểu tượng. Cỡ Gọn theo L3 §2 và A1 quyết định 18: thanh 56 px
     (= 40 + 2 × 8), mỗi mục vuông 40 × 40 px. */
  @media (width < 840px) {
    .rail {
      inline-size: calc(var(--rail-target) + 2 * var(--space-2));
      padding-inline: var(--space-2);
    }

    .item {
      justify-content: center;
      inline-size: var(--rail-target);
      block-size: var(--rail-target);
      padding: 0;
    }

    [data-nav-label] {
      display: none;
    }
  }
  .vault-closed {
    inline-size: calc(var(--space-6) + var(--space-4) + var(--space-1));
    align-items: center;
    gap: var(--space-3);
    padding: calc(var(--space-3) + var(--space-1) / 2) 0 0;
  }

  .vault-closed .item {
    --vault-nav-icon: calc(var(--space-4) + var(--space-3) / 2);
    justify-content: center;
    min-inline-size: var(--vault-nav-icon);
    min-block-size: var(--vault-nav-icon);
    inline-size: var(--vault-nav-icon);
    block-size: var(--vault-nav-icon);
    border-radius: var(--radius-control);
    padding: 0;
    background: var(--color-rail-active);
  }

  .vault-closed [data-nav-label] {
    display: none;
  }
</style>
