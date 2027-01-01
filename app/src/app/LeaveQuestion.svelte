<!-- Hộp hỏi chung khi rời một nơi còn chữ chưa lưu (phiếu P-E60 bất biến 3, P-F25): đổi màn, đổi kho, đóng cửa sổ. Hộp
     của Soạn thảo là hộp riêng. Mỗi lúc chỉ một hộp. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../lib/i18n/translate";
  import Button from "../lib/ui/basic/Button.svelte";
  import Dialog from "../lib/ui/overlay/Dialog.svelte";
  import type { LeaveReason } from "../lib/workspace/pending-saves";

  interface Props {
    // Cửa sổ ở lại, hoặc bỏ phần chưa lưu rồi đóng tiếp.
    onstay: () => void;
    onclose: () => void;
  }

  let { onstay, onclose }: Props = $props();

  // Hộp chỉ dựng từ lần hỏi đầu; sau đó giữ lại để khi đóng còn trả focus về ô đang gõ.
  let needed = $state(false);
  let open = $state(false);
  let reason = $state<LeaveReason>("window");
  // Đã chọn bỏ, đang chờ rời đi.
  let leaving = $state(false);
  let stayButton = $state<HTMLSpanElement>();
  // Lượt đổi màn hay đổi kho đang chờ trả lời; đóng cửa sổ trả lời qua `onstay`, `onclose`.
  let answer: ((drop: boolean) => void) | null = null;
  // Ô chữ đang gõ lúc hộp mở, và con trỏ trong ô (ô số không có), để ở lại thì gõ tiếp được ngay.
  let typing: {
    field: HTMLInputElement | HTMLTextAreaElement;
    start: number | null;
    end: number | null;
  } | null = null;

  const text = $derived(
    reason === "window"
      ? {
          title: t("studio.close.title"),
          note: t("studio.close.description"),
          drop: t("studio.close.discard"),
        }
      : {
          title: t(`studio.leave.${reason}`),
          note: t(`studio.leave.${reason}_note`),
          drop: t("studio.leave.discard"),
        },
  );

  // `true` là bỏ phần chưa lưu mà đi tiếp. Hộp còn mở cho tới khi nơi gọi báo `finish()`: đóng sớm thì focus về lại ô
  // tên đang lỗi, và ô ấy tự lưu lần nữa lúc màn bị gỡ.
  export function ask(next: "screen" | "vault"): Promise<boolean> {
    return new Promise((resolve) => {
      settle(false);
      answer = resolve;
      show(next);
    });
  }

  // Yêu cầu đóng cửa sổ thay cho câu hỏi rời màn đang mở: lượt rời màn ấy ở lại.
  export function askToClose(): void {
    settle(false);
    show("window");
  }

  // Lượt đổi màn hay đổi kho đã xong, dù đi được hay không. Lượt khác còn chờ trả lời (Lùi khi đang hỏi đổi kho) thì
  // coi như ở lại: hộp đóng mà không trả lời thì lượt ấy treo mãi.
  export function finish(): void {
    if (reason === "window") return;
    settle(false);
    leaving = false;
    open = false;
  }

  function settle(drop: boolean): void {
    answer?.(drop);
    answer = null;
  }

  // Mở thì focus vào nút chính, để Enter là ở lại. Hộp đang mở thì chỉ đưa focus về hộp.
  function show(next: LeaveReason): void {
    const dialog = stayButton?.closest("dialog");
    reason = next;
    leaving = false;
    if (!open) {
      const field = globalThis.document.activeElement;
      typing =
        field instanceof HTMLInputElement ||
        field instanceof HTMLTextAreaElement
          ? { field, start: field.selectionStart, end: field.selectionEnd }
          : null;
      needed = open = true;
      void tick().then(focusStay);
    } else if (dialog && !dialog.contains(dialog.ownerDocument.activeElement))
      focusStay();
  }

  function focusStay(): void {
    if (open) stayButton?.querySelector("button")?.focus();
  }

  function stay(): void {
    open = false;
    if (reason === "window") onstay();
    else settle(false);
    // Vùng viết mở lại thì tự nhận focus ở khung hình kế, nên trả ô sau nó. Trình duyệt chỉ trả focus, không trả con
    // trỏ khi nút được bấm bằng chuột.
    globalThis.requestAnimationFrame(backToTyping);
  }

  function backToTyping(): void {
    if (open || !typing?.field.isConnected) return;
    const { field, start, end } = typing;
    typing = null;
    field.focus();
    if (start !== null) field.setSelectionRange(start, end);
  }

  function drop(): void {
    if (reason === "window") {
      open = false;
      onclose();
      return;
    }
    leaving = true;
    settle(true);
  }
</script>

{#if needed}
  <Dialog bind:open title={text.title} busy={leaving} oncancel={stay}>
    <p>{text.note}</p>
    {#snippet footer()}
      <span class="danger">
        <Button label={text.drop} disabled={leaving} onclick={drop} />
      </span>
      <span bind:this={stayButton}>
        <Button
          variant="primary"
          label={t("studio.close.stay")}
          disabled={leaving}
          onclick={stay}
        />
      </span>
    {/snippet}
  </Dialog>
{/if}

<style>
  /* Nút bỏ chữ: màu cảnh báo tô tại chỗ, như hộp xem trước của Lưu trữ (P-F28). */
  .danger :global(button) {
    border-color: var(--color-error);
    background: var(--color-error);
    color: var(--color-paper);
  }
</style>
