<!-- Thanh điều hướng của vỏ (phiếu P-B03, A1.1 §2, P-B92): Thư viện (icon là logo) · Tìm kiếm · Trở lại vùng viết ·
     (khoảng trống) · Cài đặt. Đích đang ở mang aria-current="page". Vùng viết tắt khi chưa có tài liệu (A1.1 §2).
     Dưới 840 px thanh chuyển Gọn, chỉ biểu tượng, nút 40 px (L3 §1–2). Tên truy cập giữ bằng aria-label.
     Chú giải (P-F22): chỗ có nhãn thì bằng title; chỗ chỉ có biểu tượng (Gọn, chưa mở kho) thì bằng nhãn nổi, hiện
     khi rê và khi focus bằng phím. -->
<script lang="ts">
  import { MediaQuery } from "svelte/reactivity";
  import { t } from "../lib/i18n/translate";
  import LogoMark from "./LogoMark.svelte";

  interface Props {
    // Đang ở Thư viện, một trang con (Truyện, Quyển) hoặc màn mô-đun mở từ đó.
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
    // Mở hay đóng Trợ giúp ngay trên màn chưa mở kho (phiếu P-F70).
    onhelp?: () => void;
    inHelp?: boolean;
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
    onhelp,
    inHelp = false,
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

  const writeHint = $derived(
    writeName === null
      ? t("shell.nav.write")
      : t("shell.nav.write_doc", { doc: writeName }),
  );

  // Cùng ngưỡng với @media ở phần kiểu dáng.
  const compact = new MediaQuery("width < 840px");
  const iconOnly = $derived(vaultClosed || compact.current);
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

{#snippet tip(text: string)}
  {#if iconOnly}
    <span class="tip" data-nav-tip aria-hidden="true">{text}</span>
  {/if}
{/snippet}

<!-- `hint` là câu của chú giải; `reason` nói vì sao mục chưa dùng được, cho trình đọc màn hình. Kiểu của Svelte chưa
     có `aria-description` nên thuộc tính đi qua phép trải. -->
{#snippet navItem(
  href: string | undefined,
  active: boolean,
  label: string,
  hint: string,
  reason: string | undefined,
  path: string,
  handlers: typeof inPlace = undefined,
)}
  {#if href}
    <a
      class="item"
      {href}
      aria-current={active ? "page" : undefined}
      aria-label={label}
      title={iconOnly ? undefined : hint}
      {...iconOnly && hint !== label ? { "aria-description": hint } : {}}
      {...handlers}
    >
      {@render icon(path)}
      <span data-nav-label={label}>{label}</span>
      {@render tip(hint)}
    </a>
  {:else}
    <button
      type="button"
      class="item"
      aria-disabled="true"
      aria-label={label}
      {...{ "aria-description": reason }}
      title={iconOnly ? undefined : hint}
    >
      {@render icon(path)}
      <span data-nav-label={label}>{label}</span>
      {@render tip(hint)}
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
      title={iconOnly ? undefined : t("shell.nav.library")}
    >
      <span class="library-logo"><LogoMark size={28} /></span>
      <span data-nav-label={t("shell.nav.library")}>
        {t("shell.nav.library")}
      </span>
      {@render tip(t("shell.nav.library"))}
    </a>
    {@render navItem(
      searchHref,
      inSearch,
      t("shell.nav.search"),
      t("shell.nav.search"),
      undefined,
      "M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13ZM15.5 15.5 20 20",
    )}
    {@render navItem(
      writeHref,
      inStudio,
      t("shell.nav.write"),
      writeHref ? writeHint : t("shell.nav.write_unavailable"),
      t("shell.nav.write_unavailable"),
      "M4 20h4L19 9l-4-4L4 16ZM13.5 6.5l4 4",
      inPlace,
    )}
    <span class="spacer"></span>
  {/if}
  <!-- Ctrl+, chỉ chạy khi kho đã mở, nên chú giải lúc chưa mở kho không ghi phím. -->
  {@render navItem(
    vaultClosed ? undefined : settingsHref,
    inSettings,
    t("shell.nav.settings"),
    vaultClosed
      ? t("shell.nav.vault_closed_hint", { name: t("shell.nav.settings") })
      : t("shell.nav.settings_hint"),
    vaultClosed ? t("shell.nav.vault_closed_reason") : undefined,
    "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6ZM12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M5.3 18.7l2.1-2.1M16.6 7.4l2.1-2.1",
  )}
  {#if vaultClosed}
    <button
      type="button"
      class="item"
      aria-label={t("shell.nav.help")}
      aria-pressed={inHelp}
      onclick={onhelp}
    >
      {@render icon(
        "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20ZM9 9a3 3 0 1 1 4.6 2.5c-1 .6-1.6 1.2-1.6 2.5M12 17h.01",
      )}
      <span data-nav-label>{t("shell.nav.help")}</span>
      {@render tip(t("shell.nav.help"))}
    </button>
  {/if}
</nav>

<style>
  .rail {
    /* Vùng bấm tối thiểu 40 px ở mọi cỡ thanh (L3 §2; bất biến vỏ 2 ở Tổng hợp quyết định XII), dựng từ
       thang khoảng cách: 40 = 32 + 8. */
    --rail-target: calc(var(--space-6) + var(--space-2));
    /* 20 px cho cả logo và biểu tượng, nên các nhãn thẳng cột. */
    --rail-icon: calc(var(--space-4) + var(--space-1));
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

  .library-logo {
    flex: none;
    display: flex;
    inline-size: var(--rail-icon);
    block-size: var(--rail-icon);
  }

  /* Thu bản vẽ đủ xuống bằng biểu tượng; bản nhỏ của LogoMark luôn là 16 px. */
  .library-logo :global(.logo-mark) {
    inline-size: 100%;
    block-size: 100%;
  }

  .item {
    position: relative;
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
    cursor: default;
  }

  /* Không làm mờ cả nút: vòng focus và nhãn nổi sẽ mờ theo. */
  .item[aria-disabled="true"] :is(.icon, [data-nav-label]) {
    opacity: 0.45;
  }

  .item:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-rail-text);
    outline-offset: calc(var(--focus-ring-width) * -1);
  }

  .item[aria-current="page"]:focus-visible {
    outline-color: var(--color-rail-active-text);
  }

  /* Mục đang ở chữ đậm hơn: giữ sẵn bề rộng của chữ đậm để thanh rộng như nhau ở mọi trang (HD-336). */
  [data-nav-label] {
    display: inline-grid;
  }

  [data-nav-label]::after {
    content: attr(data-nav-label);
    block-size: 0;
    overflow: hidden;
    visibility: hidden;
    font-weight: var(--font-weight-strong);
  }

  .spacer {
    flex: 1;
  }

  .icon {
    flex: none;
    inline-size: var(--rail-icon);
    block-size: var(--rail-icon);
  }

  /* Nhãn nổi nằm ở phía vùng trang (L3 §1), trên mọi lớp của trang và dưới Toast. Không nhận chuột để không che nút
     của trang. */
  .tip {
    position: absolute;
    z-index: 10;
    inset-block-start: 50%;
    inset-inline-start: calc(100% + var(--space-3));
    translate: 0 -50%;
    /* Ẩn thì không chiếm chỗ; hiện thì không rộng hơn phần cửa sổ bên cạnh thanh, tên dài cắt bằng «…» (HD-335). */
    display: none;
    box-sizing: border-box;
    max-inline-size: calc(100vw - 2 * var(--rail-target));
    overflow: hidden;
    text-overflow: ellipsis;
    padding: var(--space-1) var(--space-2);
    /* Tương phản cao bỏ bóng và nền: viền trong suốt khi đó hiện thành đường bao. */
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-control);
    background: var(--color-toast);
    color: var(--color-on-toast);
    font-weight: var(--font-weight-regular);
    white-space: nowrap;
    pointer-events: none;
    forced-color-adjust: auto;
  }

  .rail[data-position="right"] .tip {
    inset-inline: auto calc(100% + var(--space-3));
  }

  .rail:is([data-position="top"], [data-position="bottom"]) .tip {
    inset-inline-start: 0;
    translate: none;
  }

  .rail[data-position="top"] .tip {
    inset-block-start: calc(100% + var(--space-3));
  }

  .rail[data-position="bottom"] .tip {
    inset-block: auto calc(100% + var(--space-3));
  }

  .item:is(:hover, :focus-visible) .tip {
    display: block;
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
    justify-content: center;
    inline-size: var(--rail-target);
    block-size: var(--rail-target);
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

    /* Nền rê chuột không còn thấy: viền trong ô, như ba nút khung (HD-338). */
    .item:not([aria-disabled="true"], :focus-visible):hover {
      outline: var(--border-width) solid Highlight;
      outline-offset: calc(var(--border-width) * -1);
    }
  }
</style>
