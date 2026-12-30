<!-- Thanh điều hướng của vỏ (phiếu P-B03, A1.1 §2, P-B92): Thư viện (icon là logo) · Tìm kiếm · Trở lại vùng viết ·
     (khoảng trống) · Cài đặt. Đích đang ở mang aria-current="page". Vùng viết tắt khi chưa có tài liệu (A1.1 §2).
     Dưới 840 px thanh chuyển Gọn, chỉ biểu tượng, nút 40 px (L3 §1–2); tên truy cập giữ bằng aria-label,
     chú giải bằng title. -->
<script lang="ts">
  import { t } from "../lib/i18n/translate";
  import LogoMark from "./LogoMark.svelte";

  interface Props {
    // Đang ở Thư viện hoặc một trang con của Thư viện (Truyện, Quyển).
    inLibrary: boolean;
    libraryHref: string;
    searchHref?: string;
    writeHref?: string;
    // Tên tài liệu mà «Trở lại vùng viết» dẫn về; `null` khi chưa đọc được.
    writeName?: string | null;
    // Đang ở Soạn thảo: bấm là đưa focus về vùng viết, không đổi địa chỉ (phiếu P-E81).
    onwrite?: () => void;
    inSearch?: boolean;
    inStudio?: boolean;
    settingsHref?: string;
    inSettings?: boolean;
    vaultClosed?: boolean;
    position?: "left" | "right" | "top" | "bottom";
  }

  let {
    inLibrary,
    libraryHref,
    searchHref,
    writeHref,
    writeName = null,
    onwrite,
    inSearch = false,
    inStudio = false,
    settingsHref,
    inSettings = false,
    vaultClosed = false,
    position = "left",
  }: Props = $props();

  // Bấm chuột không lấy focus khỏi vùng viết, nên từ đang ghép và con trỏ còn nguyên.
  const inPlace = $derived(
    onwrite && {
      onmousedown: (event: MouseEvent) => event.preventDefault(),
      onclick: (event: MouseEvent) => {
        event.preventDefault();
        onwrite();
      },
    },
  );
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

{#snippet navItem(
  href: string | undefined,
  active: boolean,
  label: string,
  unavailable: string,
  path: string,
  hint: string = label,
  handlers: typeof inPlace = undefined,
)}
  {#if href}
    <a
      class="item"
      {href}
      aria-current={active ? "page" : undefined}
      aria-label={label}
      title={hint}
      {...handlers}
    >
      {@render icon(path)}
      <span data-nav-label>{label}</span>
    </a>
  {:else}
    <button
      type="button"
      class="item"
      aria-disabled="true"
      aria-label={label}
      title={unavailable}
    >
      {@render icon(path)}
      <span data-nav-label>{label}</span>
    </button>
  {/if}
{/snippet}

<nav
  class="rail"
  class:vault-closed={vaultClosed}
  data-position={position}
  aria-label={t("shell.nav.label")}
>
  {#if !vaultClosed}
    <a
      class="item library-item"
      href={libraryHref}
      aria-current={inLibrary ? "page" : undefined}
      aria-label={t("shell.nav.library")}
      title={t("shell.nav.library")}
    >
      <span class="library-logo"><LogoMark size={28} /></span>
      <span data-nav-label>{t("shell.nav.library")}</span>
    </a>
    {@render navItem(
      searchHref,
      inSearch,
      t("shell.nav.search"),
      t("shell.nav.search"),
      "M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13ZM15.5 15.5 20 20",
    )}
    {@render navItem(
      writeHref,
      inStudio,
      t("shell.nav.write"),
      t("shell.nav.write_unavailable"),
      "M4 20h4L19 9l-4-4L4 16ZM13.5 6.5l4 4",
      writeName === null
        ? t("shell.nav.write")
        : t("shell.nav.write_doc", { doc: writeName }),
      inPlace,
    )}
    <span class="spacer"></span>
  {/if}
  {@render navItem(
    vaultClosed ? undefined : settingsHref,
    inSettings,
    t("shell.nav.settings"),
    t("shell.nav.settings"),
    "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6ZM12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M5.3 18.7l2.1-2.1M16.6 7.4l2.1-2.1",
  )}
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
    --rail-line-x: calc(-1 * var(--border-width));
    --rail-line-y: 0px;

    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: var(--space-1);
    block-size: 100%;
    padding: var(--space-3) var(--space-2);
    background: var(--color-rail);
    /* Nét kẻ nằm trong thanh, giữ nguyên vùng bấm và sát vùng trang (A0). */
    box-shadow: inset var(--rail-line-x) var(--rail-line-y) 0
      var(--color-rail-line);
    color: var(--color-rail-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .rail[data-position="right"] {
    --rail-line-x: var(--border-width);
  }

  .rail:is([data-position="top"], [data-position="bottom"]) {
    --rail-line-x: 0px;

    flex-direction: row;
    align-items: center;
    block-size: auto;
    padding: var(--space-2);
  }

  .rail[data-position="top"] {
    --rail-line-y: calc(-1 * var(--border-width));
  }

  .rail[data-position="bottom"] {
    --rail-line-y: var(--border-width);
  }

  .library-item {
    --logo-dot: var(--color-rail-logo-dot);
  }

  .library-item[aria-current="page"] {
    --logo-dot: var(--color-logo-dot);
  }

  /* Hộp giữ chỗ bằng icon các mục khác (1.25em) để nút không cao thêm và nhãn thẳng cột;
     logo 28 px nằm giữa hộp và tràn đều sang các phía. */
  .library-logo {
    flex: none;
    display: flex;
    align-items: center;
    justify-content: center;
    inline-size: 1.25em;
    block-size: 1.25em;
  }

  .item {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-inline-size: var(--rail-target);
    min-block-size: var(--rail-target);
    padding: 0 var(--space-3);
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: start;
    text-decoration: none;
    cursor: pointer;
  }

  .item:not([aria-disabled="true"]):is(:hover, :focus-visible) {
    border-radius: var(--space-3);
  }

  .item:not([aria-disabled="true"]):hover {
    background: var(--color-rail-hover);
    color: var(--color-rail-hover-text);
  }

  .item[aria-current="page"],
  .item[aria-current="page"]:hover {
    border-radius: var(--space-3);
    background: var(--color-rail-active);
    color: var(--color-rail-active-text);
    font-weight: var(--font-weight-strong);
  }

  .item[aria-disabled="true"] {
    opacity: 0.45;
    cursor: default;
  }

  .item:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(var(--focus-ring-width) * -1);
  }

  .item[aria-current="page"]:focus-visible {
    outline-color: var(--color-rail-active-text);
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
     (= 40 + 2 × 8), mỗi mục vuông 40 × 40 px. Vỏ chưa mở kho giữ thanh 52 px (A19). */
  @media (width < 840px) {
    .rail:where([data-position="left"], [data-position="right"]) {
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
    background: var(--color-rail-hover);
  }

  .vault-closed [data-nav-label] {
    display: none;
  }

  @media (forced-colors: active) {
    /* Giữ cặp Highlight/HighlightText cho cả liên kết, thay vì để trình duyệt dùng LinkText. */
    .rail {
      forced-color-adjust: none;
    }
  }
</style>
