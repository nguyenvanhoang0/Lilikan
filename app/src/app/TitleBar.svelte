<!-- Dải khung riêng thay khung Windows (phiếu P-B23, A19 mục 1): dấu L, tiêu đề chỗ đang ở, vùng kéo, ba nút
     Ẩn · Phóng to / Thu gọn · Đóng. Cao 36 px; vùng bấm mỗi nút 44 × 36 px, ô hiện 32 × 26 px bo 8 px, nét 12 px
     dày 1,5 px. Ba nút không nằm trong vòng Tab của trang (tabindex -1); bàn phím dùng Alt+F4, Win+mũi tên của
     Windows. Vùng kéo do Tauri xử lý qua `data-tauri-drag-region`: kéo, kéo lên mép trên, nhấp đúp phóng to. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "../lib/i18n/translate";
  import { watchSavingBeforeClose } from "./window-close";
  import type { WindowFrame } from "./window-frame";

  interface Props {
    frame: WindowFrame;
    // Chỗ đang ở, từ ngoài vào trong; dài thì cắt ở giữa, giữ đoạn cuối (A19 mục 1, số 2).
    place: string[];
    // Thanh điều hướng nằm ngay dưới ở bên trái: bỏ dấu L, tiêu đề thẳng mép vùng trang (dải là hàng đầu của
    // lưới vỏ, cột con theo cột của vỏ).
    railOnLeft: boolean;
  }

  let { frame, place, railOnLeft }: Props = $props();

  let maximized = $state(false);
  let focused = $state(true);
  let saving = $state(false);

  const lead = $derived(
    place
      .slice(0, -1)
      .map((part) => `${part} · `)
      .join(""),
  );
  const tail = $derived(place.at(-1) ?? "");

  $effect(() => {
    frame.setTitle(place.join(" · "));
  });

  onMount(() => {
    const stops = [
      frame.watchMaximized((value) => (maximized = value)),
      frame.watchFocus((value) => (focused = value)),
      watchSavingBeforeClose((value) => (saving = value)),
    ];
    return () => {
      for (const stop of stops) stop();
    };
  });
</script>

{#snippet glyph(path: string)}
  <svg viewBox="0 0 12 12" aria-hidden="true"><path d={path} /></svg>
{/snippet}

<header
  class="frame"
  class:aligned={railOnLeft}
  data-focused={focused}
  data-maximized={maximized}
  data-tauri-drag-region
>
  {#if railOnLeft}
    <span class="rail-cell" data-tauri-drag-region></span>
  {:else}
    <span class="mark" aria-hidden="true">L</span>
  {/if}
  <div class="bar" data-tauri-drag-region>
    <span class="title" data-tauri-drag-region>
      {#if lead}<span class="lead" data-tauri-drag-region>{lead}</span>{/if}
      <span class="tail" data-tauri-drag-region>{tail}</span>
    </span>
    {#if saving}
      <span class="saving" role="status">
        <i class="spin" aria-hidden="true"></i>{t(
          "shell.frame.saving_before_close",
        )}
      </span>
    {/if}
    <span class="spacer" data-tauri-drag-region></span>
    <div class="controls" role="group" aria-label={t("shell.frame.controls")}>
      <button
        type="button"
        tabindex="-1"
        aria-label={t("shell.frame.minimize")}
        title={t("shell.frame.minimize_hint")}
        onclick={() => frame.minimize()}
      >
        {@render glyph("M2.6 8.4h6.8")}
      </button>
      <button
        type="button"
        tabindex="-1"
        aria-label={t(
          maximized ? "shell.frame.restore" : "shell.frame.maximize",
        )}
        title={t(
          maximized ? "shell.frame.restore_hint" : "shell.frame.maximize_hint",
        )}
        onclick={() => frame.toggleMaximize()}
      >
        {#if maximized}
          <svg viewBox="0 0 12 12" aria-hidden="true">
            <path
              d="M4.4 4.2V3.7a1.1 1.1 0 0 1 1.1-1.1h2.8a1.1 1.1 0 0 1 1.1 1.1v2.8a1.1 1.1 0 0 1-1.1 1.1h-.5"
            />
            <rect x="2.6" y="4.4" width="5" height="5" rx="1.3" />
          </svg>
        {:else}
          <svg viewBox="0 0 12 12" aria-hidden="true">
            <rect x="2.6" y="2.6" width="6.8" height="6.8" rx="1.8" />
          </svg>
        {/if}
      </button>
      <button
        type="button"
        class="close"
        tabindex="-1"
        aria-label={t("shell.frame.close")}
        title={t("shell.frame.close_hint")}
        onclick={() => frame.close()}
      >
        {@render glyph("m3.2 3.2 5.6 5.6M8.8 3.2 3.2 8.8")}
      </button>
    </div>
  </div>
</header>

<style>
  .frame {
    /* Cao dải `--frame-height` (36 px) do vỏ đặt, vì thanh điều hướng nằm ngay dưới dải. Vùng bấm theo A19
       mục 1, Quy tắc · Kích thước: 44 = 32 + 12. */
    --frame-target: calc(var(--space-6) + var(--space-3));

    display: flex;
    align-items: stretch;
    block-size: var(--frame-height);
    background: var(--color-rail);
    box-shadow: inset 0 calc(-1 * var(--border-width)) 0 var(--color-rail-line);
    color: var(--color-rail-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    user-select: none;
  }

  /* Hàng đầu của lưới vỏ: cột đầu nằm trên thanh điều hướng, tiêu đề lùi vào mép vùng trang + 16 px. */
  .frame.aligned {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
  }

  .mark {
    flex: none;
    align-self: center;
    display: grid;
    place-items: center;
    box-sizing: border-box;
    inline-size: 22px;
    block-size: 22px;
    margin-inline: var(--space-3) 10px;
    position: relative;
    border: var(--border-width) solid var(--color-logo-line);
    border-radius: 7px;
    background: var(--color-logo-bg);
    color: var(--color-logo-text);
    font: var(--font-weight-medium) var(--font-size-heading) / 1
      var(--font-writing);
  }

  .mark::after {
    content: "";
    position: absolute;
    inset-inline-end: var(--space-1);
    inset-block-end: var(--space-1);
    inline-size: calc(var(--space-1) - var(--border-width));
    aspect-ratio: 1;
    border-radius: var(--radius-pill);
    background: var(--color-logo-dot);
  }

  .bar {
    display: flex;
    align-items: center;
    gap: 10px;
    min-inline-size: 0;
  }

  /* Khung không lưới (chưa vào vỏ): thanh chiếm phần còn lại sau dấu L, để vùng kéo giãn và ba nút nằm ở mép
     phải (A19 mục 4, hình 4a–4c). Trong lưới vỏ, cột thứ hai đã cho thanh đủ bề rộng. */
  .frame:not(.aligned) .bar {
    flex: 1;
  }

  .aligned .bar {
    padding-inline-start: var(--space-4);
  }

  .title {
    display: flex;
    min-inline-size: 0;
    white-space: nowrap;
  }

  .lead {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .tail {
    flex: none;
  }

  .saving {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 7px;
    block-size: 22px;
    padding-inline: 10px;
    border-radius: 999px;
    background: var(--color-rail-active);
    color: var(--color-rail-active-text);
    font-size: var(--font-size-label);
  }

  .spin {
    inline-size: 10px;
    block-size: 10px;
    box-sizing: border-box;
    border: 1.5px solid currentColor;
    border-inline-end-color: transparent;
    border-radius: 50%;
    animation: frame-spin 1s linear infinite;
  }

  @keyframes frame-spin {
    to {
      transform: rotate(1turn);
    }
  }

  .spacer {
    flex: 1;
    align-self: stretch;
  }

  .controls {
    display: flex;
    align-self: stretch;
  }

  /* Phóng to: vùng bấm chạm mép trên và Đóng chạm góc phải, không chừa lề (luật Fitts). */
  button {
    position: relative;
    display: grid;
    place-items: center;
    inline-size: var(--frame-target);
    block-size: 100%;
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    cursor: pointer;
  }

  /* Ô hiện 32 × 26 px trong vùng bấm 44 × 36 px. */
  button::before {
    content: "";
    position: absolute;
    inset: 5px 6px;
    border-radius: var(--radius-control);
    transition: background-color 0.12s;
  }

  svg {
    position: relative;
    inline-size: 12px;
    block-size: 12px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  button:hover::before {
    background: var(--color-rail-hover);
  }

  button:active {
    color: var(--color-rail-active-text);
  }

  button:active::before {
    background: var(--color-rail-active);
  }

  .close:is(:hover, :active) {
    color: var(--color-on-frame-close);
  }

  .close:hover::before {
    background: var(--frame-close);
  }

  .close:active::before {
    background: var(--frame-close-pressed);
  }

  /* Cửa sổ không có focus: tiêu đề và nét còn 55 %, vẫn bấm được. */
  .frame[data-focused="false"] .title,
  .frame[data-focused="false"] button {
    opacity: 0.55;
  }

  @media (prefers-reduced-motion: reduce) {
    .spin {
      animation: none;
    }
  }

  /* Tương phản cao: màu hệ thống, bỏ đỏ đất, viền 1 px quanh ô khi trỏ. */
  @media (forced-colors: active) {
    .frame {
      forced-color-adjust: none;
    }

    button {
      color: ButtonText;
    }

    button:hover::before,
    .close:hover::before,
    button:active::before,
    .close:active::before {
      background: transparent;
      outline: var(--border-width) solid Highlight;
    }

    button:active,
    .close:is(:hover, :active) {
      color: ButtonText;
    }
  }
</style>
