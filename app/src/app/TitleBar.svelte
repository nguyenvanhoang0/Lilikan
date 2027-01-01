<!-- Dải khung riêng thay khung Windows (phiếu P-B23, A19 mục 1, P-B92): logo, tiêu đề chỗ đang ở, vùng kéo, ba nút
     Ẩn · Phóng to / Thu gọn · Đóng. Cao 36 px; vùng bấm mỗi nút 44 × 36 px, ô hiện 32 × 26 px bo 8 px, hình 10 px
     vẽ theo điểm ảnh màn hình (`LineGlyph`). Ba nút không nằm trong vòng Tab của trang (tabindex -1); bàn phím dùng Alt+F4, Win+mũi tên của
     Windows. Vùng kéo do Tauri xử lý qua `data-tauri-drag-region`: kéo, kéo lên mép trên, nhấp đúp phóng to. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "../lib/i18n/translate";
  import LineGlyph from "../lib/ui/basic/LineGlyph.svelte";
  import LogoMark from "./LogoMark.svelte";
  import { watchSavingBeforeClose } from "./window-close";
  import type { WindowFrame } from "./window-frame";

  interface Props {
    frame: WindowFrame;
    // Chỗ đang ở, từ ngoài vào trong; dài thì phần đầu co trước, hết rồi mới cắt cuối đoạn cuối (phiếu P-F63).
    place: string[];
    // Thanh điều hướng nằm ngay dưới ở bên trái: bỏ logo, tiêu đề thẳng mép vùng trang (dải là hàng đầu của
    // lưới vỏ, cột con theo cột của vỏ).
    railOnLeft: boolean;
    // Tập trung (P-E87, A19 mục 1): dải trượt khỏi mép trên, đưa chuột lên mép hoặc nhấn Alt thì trượt xuống, đè lên
    // giấy chứ không đẩy bài.
    tucked?: boolean;
  }

  let { frame, place, railOnLeft, tucked = false }: Props = $props();

  // A19 mục 1, Tập trung.
  const EDGE = 4;
  const LINGER = 1200;

  let maximized = $state(false);
  let focused = $state(true);
  let saving = $state(false);
  let header = $state<HTMLElement>();
  let summoned = $state(false);
  let hovered = false;
  let altAlone = false;
  let hiding: ReturnType<typeof globalThis.setTimeout> | undefined;
  // Câu «đang lưu trước khi đóng» chỉ có ở dải này.
  const out = $derived(tucked && !summoned && !saving);

  const lead = $derived(place.slice(0, -1).join(" · "));
  const tail = $derived(place.at(-1) ?? "");

  $effect(() => {
    frame.setTitle(place.join(" · "));
  });

  $effect(() => {
    if (!tucked) return;
    return () => {
      dismiss();
      hovered = false;
      altAlone = false;
    };
  });

  function dismiss(): void {
    globalThis.clearTimeout(hiding);
    hiding = undefined;
    summoned = false;
  }

  function hideSoon(): void {
    globalThis.clearTimeout(hiding);
    hiding = globalThis.setTimeout(dismiss, LINGER);
  }

  function pointerMoved({ clientY }: PointerEvent): void {
    if (!tucked) return;
    if (!summoned && clientY >= EDGE) return;
    const over = clientY < (header?.offsetHeight ?? 0);
    if (over) {
      summoned = true;
      globalThis.clearTimeout(hiding);
      hiding = undefined;
    } else if (hovered || hiding === undefined) hideSoon();
    hovered = over;
  }

  function pointerLeft(): void {
    if (!tucked || !summoned) return;
    hovered = false;
    hideSoon();
  }

  // Chỉ tính khi nhấn rồi thả Alt một mình: Alt+Z của bộ gõ, Alt+Tab, Alt+F4 cũng bắt đầu bằng Alt.
  function keyPressed(event: KeyboardEvent): void {
    altAlone =
      event.key === "Alt" &&
      !event.ctrlKey &&
      !event.shiftKey &&
      !event.metaKey &&
      !event.isComposing &&
      (altAlone || !event.repeat);
  }

  function keyReleased(event: KeyboardEvent): void {
    if (event.key !== "Alt") return;
    const alone = altAlone;
    altAlone = false;
    if (!tucked || !alone) return;
    event.preventDefault();
    if (summoned) dismiss();
    else {
      summoned = true;
      if (!hovered) hideSoon();
    }
  }

  onMount(() => {
    const stops = [
      frame.watchMaximized((value) => (maximized = value)),
      frame.watchFocus((value) => (focused = value)),
      watchSavingBeforeClose((value) => (saving = value)),
    ];
    return () => {
      globalThis.clearTimeout(hiding);
      for (const stop of stops) stop();
    };
  });
</script>

<svelte:window
  onpointermove={pointerMoved}
  onkeydowncapture={keyPressed}
  onkeyupcapture={keyReleased}
  onpointerdowncapture={() => (altAlone = false)}
  onblur={() => (altAlone = false)}
/>
<svelte:document onpointerleave={pointerLeft} />

<header
  class="frame"
  class:aligned={railOnLeft}
  class:tucked
  class:out
  inert={out}
  bind:this={header}
  data-focused={focused}
  data-maximized={maximized}
  data-tauri-drag-region
>
  {#if railOnLeft}
    <span class="rail-cell" data-tauri-drag-region></span>
  {:else}
    <span class="mark" aria-hidden="true"><LogoMark size={16} /></span>
  {/if}
  <div class="bar" data-tauri-drag-region>
    <span class="title" data-tauri-drag-region>
      {#if lead}<span class="lead" data-tauri-drag-region>{lead}</span><span
          class="separator"
          data-tauri-drag-region
        >
          &nbsp;·&nbsp;
        </span>{/if}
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
        <LineGlyph shape="minimize" />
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
        <LineGlyph shape={maximized ? "restore" : "maximize"} />
      </button>
      <button
        type="button"
        class="close"
        tabindex="-1"
        aria-label={t("shell.frame.close")}
        title={t("shell.frame.close_hint")}
        onclick={() => frame.close()}
      >
        <LineGlyph shape="close" />
      </button>
    </div>
  </div>
</header>

<style>
  .frame {
    /* Cao dải `--frame-height` (36 px) do vỏ đặt, vì thanh điều hướng nằm ngay dưới dải. */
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

  .frame.tucked {
    position: absolute;
    z-index: 3;
    inset-block-start: 0;
    inset-inline: 0;
    transition:
      transform 0.15s,
      visibility 0.15s;
  }

  .frame.out {
    transform: translateY(-100%);
    visibility: hidden;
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
    border: var(--border-width) solid var(--color-logo-line);
    border-radius: 7px;
    background: var(--color-logo-bg);
    color: var(--color-logo-text);
  }

  .bar {
    display: flex;
    align-items: center;
    gap: 10px;
    min-inline-size: 0;
  }

  /* Khung không lưới (chưa vào vỏ): thanh chiếm phần còn lại sau logo, để vùng kéo giãn và ba nút nằm ở mép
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

  /* Còn chỗ cho dấu «…», để đoạn cuối dài không che mất là còn phần đầu. */
  .lead {
    min-inline-size: 1.5em;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* Tách khỏi phần đầu và không co: phần đầu bị cắt thì dấu « · » vẫn đủ hai dấu cách. */
  .separator {
    flex: none;
  }

  /* Không co cùng phần đầu, chỉ bị chặn ở bề rộng còn lại sau dấu «…» và dấu « · ». */
  .tail {
    flex: none;
    max-inline-size: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .separator + .tail {
    max-inline-size: calc(100% - 3em);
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
    flex: none;
    display: flex;
    align-self: stretch;
  }

  /* Phóng to: vùng bấm chạm mép trên và Đóng chạm góc phải, không chừa lề (luật Fitts). */
  button {
    position: relative;
    display: grid;
    place-items: center;
    inline-size: var(--frame-button-width);
    block-size: 100%;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-frame-icon);
    cursor: pointer;
  }

  /* Rê hay nhấn thì cả ô đổi nền, không bo, như nút khung của Windows 11 (A19 mục 1, Trạng thái nút). */
  button::before {
    content: "";
    position: absolute;
    inset: 0;
    transition: background-color 0.12s;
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

    .frame.tucked {
      transition: none;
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
      /* Viền nằm trong ô: vẽ ra ngoài thì mép cửa sổ cắt mất. */
      outline-offset: calc(-1 * var(--border-width));
    }

    button:active,
    .close:is(:hover, :active) {
      color: ButtonText;
    }
  }
</style>
