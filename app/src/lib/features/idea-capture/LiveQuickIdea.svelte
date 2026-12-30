<!--
  Ghi ý nhanh ở con trỏ của khung đang sửa (phiếu P-E29; A26 `.qpop2`). Ctrl+Shift+I, ⋯ tài liệu hoặc Bảng lệnh mở ô.
  Bấm ra ngoài thì đóng và nhớ chữ, Esc thì bỏ; đang ghi hay ghi lỗi thì ô ở lại.
-->
<script lang="ts">
  import { tick } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import Floating from "../../ui/overlay/Floating.svelte";
  import { studioContext } from "../../workspace/studio-context";
  import { ideaBook, PlaceWatch } from "./book.svelte";
  import type { Captured } from "../../workspace/idea-capture.svelte";
  import CaptureField from "./CaptureField.svelte";
  import { caretLine } from "./caret-line";
  import { isQuickIdeaKey } from "./ideas";

  interface Props {
    // Ghi được ở khung đang sửa: ⋯ tài liệu và Bảng lệnh có lệnh này.
    available: boolean;
  }

  let { available = $bindable() }: Props = $props();

  const api = appCommands();
  const studio = studioContext();
  const book = ideaBook(api);
  const { caret } = book;
  const watch = new PlaceWatch(
    api,
    studio,
    () => studio.writing?.target,
    () => book.version,
  );

  const ready = $derived(
    studio.writing !== null &&
      !api.readOnly() &&
      watch.enabled === true &&
      watch.place !== undefined,
  );
  $effect(() => {
    available = ready;
  });

  let line = $state<HTMLElement>();
  let box = $state<HTMLElement>();
  let field = $state<{ focus: () => void }>();
  let open = $state(false);
  let opening = false;

  // Khung đang sửa không còn trên màn: đóng ô, chữ vẫn nhớ.
  $effect(() => {
    if (!ready && !caret.sending) open = false;
  });

  // Đặt thẳng vào phần tử neo: `Floating` đọc lại khung của nó ngay trong cùng sự kiện cuộn, đổi cỡ.
  function placeLine(): void {
    const view = studio.writing?.editor.view;
    if (!view || !line) return;
    const { top, left, height } = caretLine(view);
    line.style.top = `${top}px`;
    line.style.left = `${left}px`;
    line.style.height = `${height}px`;
  }

  export async function show(): Promise<void> {
    const editor = studio.writing?.editor;
    if (!ready || !editor || opening) return;
    opening = true;
    try {
      if (!open) {
        if (editor.view.composing) {
          // Bỏ focus để bộ gõ chốt chữ vào bài trước khi mở ô.
          editor.view.dom.blur();
          await new Promise((resolve) => globalThis.setTimeout(resolve, 0));
        }
        editor.commands.scrollIntoView();
        placeLine();
        open = true;
        await tick();
      }
      field?.focus();
    } finally {
      opening = false;
    }
  }

  async function close(): Promise<void> {
    const { activeElement, body } = globalThis.document;
    const inside = activeElement === body || box?.contains(activeElement);
    open = false;
    await tick();
    // `view.focus` dựng lại đúng vùng chọn ProseMirror đang giữ. Tác giả đã sang chỗ khác thì không kéo về.
    if (inside) studio.writing?.editor.view.focus();
  }

  function saved({ target, place }: Captured): void {
    if (caret.unlinked.length > 0) return;
    void close();
    showToast({
      message: target
        ? t("idea_capture.live.saved", { target })
        : t("idea_capture.panel.saved", {
            scope: place?.scope_label ?? t("idea_capture.live.library"),
          }),
    });
  }

  function onShortcut(event: KeyboardEvent): void {
    if (!isQuickIdeaKey(event)) return;
    // Nhận ở lượt đi xuống và chặn cả khi không ghi được: trình soạn hiểu Ctrl+Shift+I là In nghiêng.
    event.preventDefault();
    event.stopPropagation();
    if (event.repeat || globalThis.document.querySelector("dialog[open]"))
      return;
    void show();
  }

  function dismiss(): void {
    if (!caret.sending) open = false;
  }

  function onfocusout(event: FocusEvent): void {
    const next = event.relatedTarget;
    if (!(next instanceof Node) || !(event.currentTarget instanceof Node))
      return;
    if (!event.currentTarget.contains(next)) dismiss();
  }

  // Ô chữ tự nhận Esc; ở dòng gắn và nút Thử lại thì nhận ở đây.
  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Escape" || event.defaultPrevented) return;
    event.preventDefault();
    event.stopPropagation();
    if (caret.cancel()) void close();
  }
</script>

<svelte:window
  onresize={() => open && placeLine()}
  onscrollcapture={() => open && placeLine()}
  onkeydowncapture={onShortcut}
/>

<span class="line" aria-hidden="true" bind:this={line} data-caret-line></span>
<Floating
  {open}
  anchor={line}
  returnFocus={undefined}
  onDismiss={dismiss}
  trackSize
  data-quick-idea
  {onfocusout}
  {onkeydown}
>
  {#if open}
    <div class="box" bind:this={box}>
      <CaptureField
        bind:this={field}
        capture={caret}
        place={watch.place}
        onsaved={saved}
        onlinked={() => {
          void close();
          showToast({
            message: t("idea_capture.live.linked", {
              target: watch.place?.target.label ?? "",
            }),
          });
        }}
        oncancel={() => void close()}
      />
    </div>
  {/if}
</Floating>

<style>
  /* Dòng có con trỏ: chỗ neo của ô ghi ý, không vẽ gì. */
  .line {
    position: fixed;
    inline-size: 0;
    pointer-events: none;
  }

  /* 320 px của `.qpop2`, trừ đệm của lớp nổi. */
  .box {
    box-sizing: border-box;
    inline-size: calc(var(--space-6) * 10 - 2 * var(--space-1));
    max-inline-size: 100%;
    padding: var(--space-1);
  }
</style>
