<!--
  Thanh «Tìm trong tài liệu» của một Doc (phiếu P-B74; A0, khối cùng tên). Nơi dùng gọi `show()` khi bấm Ctrl+F
  hoặc Ctrl+H. Enter, Shift+Enter ở ô tìm đi tới, lùi; Esc trong thanh đóng; Alt+C đổi phân biệt hoa thường.
-->
<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import { t } from "../i18n/translate";
  import Button from "../ui/basic/Button.svelte";
  import Dialog from "../ui/overlay/Dialog.svelte";
  import { isComposing } from "../ui/overlay/keyboard";
  import type { MenuItem } from "../ui/overlay/menu";
  import MenuButton from "../ui/overlay/MenuButton.svelte";
  import type { DocEditor } from "./create-editor";
  import { isReplacementText, type FindSnapshot } from "./find-replace";
  import LineGlyph from "../ui/basic/LineGlyph.svelte";

  interface Props {
    docEditor: () => DocEditor | null;
    // Tên tài liệu đang tìm, hiện ở ô đếm.
    target: string;
    // Thanh đang mở.
    open?: boolean;
    // Phần mép trên vùng viết bị các thanh che, để biết chỗ đang viết còn thấy không.
    covered?: () => number;
    // Tìm câu này trong cả Truyện; không có thì thanh không có lối đó.
    onsearchstory?: (query: string) => void;
  }

  let {
    docEditor,
    target,
    open = $bindable(false),
    covered = () => 0,
    onsearchstory,
  }: Props = $props();

  let replacing = $state(false);
  let query = $state("");
  let replacement = $state("");
  let matchCase = $state(false);
  let found = $state.raw<FindSnapshot>({
    current: 0,
    total: 0,
    editable: false,
  });
  let confirming = $state(false);
  let preview = $state.raw({ total: 0, caseDiffers: 0 });
  let queryInput = $state<HTMLInputElement>();
  let bar = $state<HTMLElement>();
  let unsubscribe: (() => void) | undefined;

  const finder = () => docEditor()?.find;
  const canReplace = $derived(replacing && found.editable);
  const validReplacement = $derived(isReplacementText(replacement));
  const options = $derived<MenuItem[]>([
    {
      id: "case",
      label: t("studio.find.case"),
      shortcut: t("studio.find.case_key"),
      checked: matchCase,
    },
  ]);
  const count = $derived(
    query.length === 0
      ? t("studio.find.empty")
      : found.total === 0
        ? t("studio.find.none", { target })
        : t("studio.find.count", {
            current: found.current,
            total: found.total,
            target,
          }),
  );

  onDestroy(() => unsubscribe?.());

  let height = $state(0);
  $effect(() => {
    if (open)
      docEditor()?.editor.view.dom.parentElement?.style.setProperty(
        "--find-bar-height",
        `${height}px`,
      );
  });

  // Mở thanh, kèm hàng thay khi `withReplace`; đang mở thì giữ chữ tìm nếu không có vùng chọn mới.
  export async function show(withReplace: boolean): Promise<void> {
    const instance = docEditor();
    if (instance === null) return;
    const { find, editor } = instance;
    // Tìm và thay là lệnh ghi: khung chỉ xem thì không mở (phiếu P-B96).
    if (withReplace && !editor.isEditable) return;
    // Đang đứng ở thanh thì vùng chọn cũ của vùng viết không phải ý định mới.
    const seed = open && !editor.isFocused ? "" : find.start();
    if (!open) {
      instance.spot.remember();
      open = true;
      replacing = false;
      query = "";
      unsubscribe = find.subscribe(() => void refresh(find.snapshot()));
    }
    if (withReplace) replacing = true;
    if (seed.length > 0) query = seed;
    // Dựng thanh trước để lần cuộn đầu biết chiều cao của nó.
    await tick();
    find.setQuery(query, matchCase);
    queryInput?.focus();
    queryInput?.select();
  }

  // Nút đang giữ tiêu điểm mà mờ đi thì trình duyệt bỏ tiêu điểm, Ctrl+Z không còn tới đâu: đưa về vùng viết.
  async function refresh(next: FindSnapshot): Promise<void> {
    const focused = globalThis.document.activeElement;
    const held =
      focused instanceof HTMLButtonElement && bar?.contains(focused)
        ? focused
        : null;
    found = next;
    if (held === null) return;
    await tick();
    if (held.disabled) returnToText();
  }

  // Enter bấm nút ngay lúc nhấn, nên khi nút mờ đi phím vẫn còn giữ: về bài lúc đó thì lượt lặp chèn đoạn trống. Chờ
  // nhả phím, và bỏ mọi lượt lặp trong lúc chờ (phiếu P-E70).
  let enterHeld = false;
  let returning = false;

  function returnToText(): void {
    returning = enterHeld;
    if (!returning) docEditor()?.editor.view.focus();
  }

  function enterDown(event: KeyboardEvent): void {
    if (event.key !== "Enter") return;
    enterHeld = true;
    if (!returning || !event.repeat) return;
    event.preventDefault();
    event.stopPropagation();
  }

  function enterUp(): void {
    enterHeld = false;
    if (returning) returnToText();
  }

  function keyUp(event: KeyboardEvent): void {
    if (event.key === "Enter") enterUp();
  }

  // Chữ đang tìm khi thanh đang mở, để mang sang Tìm kiếm (phiếu P-F39, ca 16).
  export function text(): string {
    return open ? query.trim() : "";
  }

  // Esc khi focus không ở thanh (P-E87).
  export function dismiss(): void {
    close();
  }

  function close(): void {
    unsubscribe?.();
    unsubscribe = undefined;
    open = false;
    finder()?.close();
    docEditor()?.spot.offer(covered());
  }

  function toggleCase(): void {
    matchCase = !matchCase;
    finder()?.setQuery(query, matchCase);
  }

  function search(event: Event & { currentTarget: HTMLInputElement }): void {
    // Chữ đang ghép chưa phải chữ cần tìm; chốt xong mới tìm (bất biến 6).
    if (event instanceof InputEvent && event.isComposing) return;
    query = event.currentTarget.value;
    finder()?.setQuery(query, matchCase);
  }

  function composed(
    event: CompositionEvent & { currentTarget: HTMLInputElement },
  ): void {
    finder()?.setInputComposing(false);
    if (event.currentTarget === queryInput) search(event);
  }

  function queryKeys(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    if (event.shiftKey) finder()?.previous();
    else finder()?.next();
  }

  function barKeys(event: KeyboardEvent): void {
    if (isComposing(event)) return;
    if (event.key === "Escape") {
      event.preventDefault();
      close();
    } else if (event.altKey && !event.ctrlKey && event.code === "KeyC") {
      event.preventDefault();
      toggleCase();
    } else if (event.ctrlKey && !(event.target instanceof HTMLInputElement)) {
      // Focus ở lại nút sau khi thay từng chỗ: Ctrl+Z, Ctrl+Y, Ctrl+Shift+Z ở đó là của vùng viết, còn trong ô chữ
      // là của ô.
      const key = event.key.toLowerCase();
      const redo = event.shiftKey ? key === "z" : key === "y";
      if (!redo && (event.shiftKey || key !== "z")) return;
      event.preventDefault();
      if (!found.editable) return;
      const commands = docEditor()?.editor.commands;
      if (redo) commands?.redo();
      else commands?.undo();
    }
  }

  function askReplaceAll(): void {
    const next = finder()?.preview();
    if (next === undefined || next.total === 0 || !validReplacement) return;
    preview = next;
    confirming = true;
  }

  let replaced = false;
  function confirmReplaceAll(): void {
    replaced = (finder()?.replaceAll(replacement) ?? 0) > 0;
    confirming = false;
  }

  // Hộp trả focus về nút đã mở nó ngay trong sự kiện đóng; sau đó mới về vùng viết để Ctrl+Z trả lại lượt thay.
  function dialogClosed(): void {
    if (!replaced) return;
    replaced = false;
    globalThis.setTimeout(returnToText, 0);
  }
</script>

<!-- Đổi cửa sổ khi đang giữ phím thì không có lượt nhả nào tới đây. -->
<svelte:window
  onkeydowncapture={enterDown}
  onkeyupcapture={keyUp}
  onblur={enterUp}
/>

{#if open}
  <!-- Phím của cả thanh nổi lên từ các ô và nút bên trong. -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    bind:this={bar}
    class="find-bar"
    role="search"
    bind:offsetHeight={height}
    aria-label={t("studio.find.input")}
    onkeydown={barKeys}
  >
    <label class="box query">
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path
          d="M15.6 15.6 21 21M17.6 10.8a6.8 6.8 0 1 1-13.6 0 6.8 6.8 0 0 1 13.6 0Z"
        />
      </svg>
      <input
        bind:this={queryInput}
        type="text"
        aria-label={t("studio.find.input")}
        placeholder={t("studio.find.input")}
        value={query}
        oninput={search}
        oncompositionstart={() => finder()?.setInputComposing(true)}
        oncompositionend={composed}
        onkeydown={queryKeys}
      />
    </label>
    <span class="count" role="status">{count}</span>
    {#if onsearchstory && query.trim() !== "" && found.total === 0}
      <Button
        label={t("studio.find.whole_story")}
        onclick={() => onsearchstory(query.trim())}
      />
    {/if}
    <Button
      iconOnly
      label={t("studio.find.previous")}
      disabled={found.total < 2}
      onclick={() => finder()?.previous()}
    >
      {#snippet icon()}‹{/snippet}
    </Button>
    <Button
      iconOnly
      label={t("studio.find.next")}
      disabled={found.total < 2}
      onclick={() => finder()?.next()}
    >
      {#snippet icon()}›{/snippet}
    </Button>
    <span class="options" class:on={matchCase}>
      <MenuButton
        items={options}
        label={matchCase
          ? t("studio.find.options_case")
          : t("studio.find.options")}
        onselect={toggleCase}
      >
        ⋯
      </MenuButton>
    </span>
    {#if found.editable}
      <span class="divider" aria-hidden="true"></span>
      {#if canReplace}
        <label class="box replacement">
          <input
            type="text"
            aria-label={t("studio.find.replace_input")}
            aria-invalid={validReplacement ? undefined : true}
            placeholder={t("studio.find.replace_input")}
            bind:value={replacement}
            oncompositionstart={() => finder()?.setInputComposing(true)}
            oncompositionend={composed}
          />
        </label>
        <Button
          label={t("studio.find.replace")}
          disabled={found.total === 0}
          onclick={() => finder()?.replaceCurrent(replacement)}
        />
        <Button
          label={t("studio.find.replace_all")}
          disabled={found.total === 0}
          onclick={askReplaceAll}
        />
      {:else}
        <Button
          label={t("studio.find.replace_open")}
          onclick={() => (replacing = true)}
        />
      {/if}
    {/if}
    <span class="close">
      <Button iconOnly label={t("studio.find.close")} onclick={close}>
        {#snippet icon()}<LineGlyph shape="close" size={9} />{/snippet}
      </Button>
    </span>
  </div>
{/if}

<!-- Ngoài thanh, để Esc trong hộp không đóng luôn thanh. -->
<div class="dialog" onclosecapture={dialogClosed}>
  <Dialog bind:open={confirming} title={t("studio.find.replace_all_title")}>
    <p>
      {replacement.length === 0
        ? t("studio.find.replace_all_empty", {
            count: preview.total,
            query,
            target,
          })
        : t("studio.find.replace_all_description", {
            count: preview.total,
            query,
            target,
            text: replacement,
          })}
    </p>
    {#if preview.caseDiffers > 0}
      <p>
        {t("studio.find.replace_all_case", { count: preview.caseDiffers })}
      </p>
    {/if}
    {#snippet footer()}
      <!-- Hủy đứng trước để focus đầu tiên không rơi vào nút thay. -->
      <Button
        label={t("studio.find.replace_all_cancel")}
        onclick={() => (confirming = false)}
      />
      <Button
        variant="primary"
        label={t("studio.find.replace_all_confirm")}
        onclick={confirmReplaceAll}
      />
    {/snippet}
  </Dialog>
</div>

<style>
  /* Dính ở mép trên khi cuộn tới kết quả xa, để ô đếm và nút luôn trong tầm mắt. */
  .find-bar {
    position: sticky;
    z-index: 1;
    inset-block-start: 0;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-4);
    border-block-end: var(--border-width) solid var(--color-line);
    background: var(--color-paper);
    font-size: var(--font-size-secondary);
  }

  .box {
    position: relative;
    display: block;
    max-inline-size: 100%;
  }

  .query {
    inline-size: calc(3 * var(--space-8) + var(--space-5));
  }

  .replacement {
    inline-size: calc(4 * var(--space-7));
  }

  .box svg {
    position: absolute;
    inset-inline-start: var(--space-2);
    inset-block-start: calc((var(--control-height) - var(--space-4)) / 2);
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: var(--color-text-muted);
    stroke-width: 1.7;
    stroke-linecap: round;
  }

  input {
    box-sizing: border-box;
    inline-size: 100%;
    block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-bg);
    color: var(--color-text);
    font: inherit;
  }

  .query input {
    padding-inline-start: calc(var(--space-2) + var(--space-5));
  }

  input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: 0;
  }

  input[aria-invalid="true"] {
    border-color: var(--color-error);
  }

  .count {
    min-inline-size: calc(4 * var(--space-7));
    color: var(--color-text-muted);
    overflow-wrap: anywhere;
  }

  .options.on :global(.trigger) {
    color: var(--color-accent);
    background: var(--color-selected);
  }

  .divider {
    inline-size: var(--border-width);
    block-size: var(--space-5);
    background: var(--color-line);
  }

  .close {
    margin-inline-start: auto;
  }

  .dialog {
    display: contents;
  }

  .dialog p {
    overflow-wrap: anywhere;
  }
</style>
