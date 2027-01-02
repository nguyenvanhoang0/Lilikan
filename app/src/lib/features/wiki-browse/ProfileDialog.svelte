<!-- Khung chung của bốn hộp Đổi tên, Tên khác, Nhãn, Lưu trữ (phiếu P-E05), rút từ `wiki-usage/UsageDialog.svelte`.
     Lỗi ghi hiện trong hộp kèm Thử lại, chữ đang gõ còn nguyên. Nơi dùng gắn hộp khi mở và gỡ ở `onclosed`. -->
<script lang="ts">
  import { onMount, tick, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { showToast } from "../../shell/toast";
  import { errorText } from "./live";
  import NoticeBand from "./NoticeBand.svelte";
  import type { Announce } from "./profile-writer";

  interface Props {
    // Chữ đã qua t().
    title: string;
    // Nút chính; không có thì hộp chỉ có nút đóng.
    primary?: string;
    close: string;
    disabled?: boolean;
    // Còn thiếu điều phải chọn: nút chính mờ và mang câu này, bấm thì gọi `onwaiting` thay vì ghi (phiếu P-K22).
    waiting?: string;
    onwaiting?: () => void;
    busy?: boolean;
    size?: "medium" | "preview";
    // Câu báo khi lượt ghi lỗi mà hộp đã bị gỡ cùng màn, vì lúc đó không còn chỗ hiện lỗi. Đã qua t().
    leftMessage?: string;
    // Nút đóng là lựa chọn nên theo, ví dụ «Giữ bản cũ», nên mang màu của nút chính.
    closeFirst?: boolean;
    // Câu cho lỗi ghi; bỏ trống thì theo mã lỗi.
    explain?: (error: unknown) => string;
    // Trả việc cần làm khi hộp đã đóng hẳn, ví dụ hiện thông báo; `false` là chưa xong, hộp ở lại.
    onsubmit?: () => Promise<Announce | void | false>;
    // Hộp đã đóng hẳn và focus đã về nơi mở. `unsure`: lượt ghi cuối lỗi nên màn cần đọc lại.
    onclosed: (unsure: boolean) => void;
    children: Snippet;
  }

  let {
    title,
    primary,
    close,
    disabled = false,
    waiting,
    onwaiting,
    busy = false,
    size = "medium",
    leftMessage,
    closeFirst = false,
    explain = errorText,
    onsubmit,
    onclosed,
    children,
  }: Props = $props();

  let open = $state(true);
  let pending = $state(false);
  let error = $state.raw<unknown>();
  let after: Announce | void;
  let root: HTMLDivElement;
  let left = false;

  // Rời trang giữa lúc ghi thì hộp mất trước khi có kết quả; vẫn báo, đúng một lần (phiếu P-E30).
  function announce(): void {
    const run = after;
    after = undefined;
    run?.();
  }

  // Nơi dùng đổi việc sẽ gửi thì lỗi của lượt cũ không còn đúng.
  export function clearError(): void {
    error = undefined;
  }

  // Nút đóng luôn đứng đầu, kể cả khi mang màu nút chính.
  export function focusCancel(): void {
    root.querySelector<HTMLElement>("footer button")?.focus();
  }

  const intoView = (node: HTMLElement) =>
    node.scrollIntoView({ block: "nearest" });

  export async function submit(): Promise<void> {
    if (disabled || waiting || pending || !onsubmit) return;
    pending = true;
    try {
      const result = await onsubmit();
      error = undefined;
      if (result === false) return;
      after = result;
      open = false;
      if (left) announce();
    } catch (reason) {
      error = reason;
      if (left && leftMessage)
        showToast({
          message: t("wiki_browse.dialog.left_error", {
            message: leftMessage,
            reason: explain(reason),
          }),
        });
    } finally {
      pending = false;
    }
  }

  onMount(() => {
    // `Dialog` đưa focus vào nút × trước; hộp có ô nhập thì bắt đầu ở ô đó, không thì ở nút an toàn.
    void tick().then(() => {
      const field = root.querySelector<HTMLInputElement>(".content input");
      if (field) field.focus();
      else focusCancel();
      if (field?.type === "text") field.select();
    });
    // Chờ `Dialog` trả focus xong rồi mới gỡ hộp.
    const onClose = () =>
      void globalThis.setTimeout(() => {
        onclosed(error !== undefined);
        announce();
      });
    root.addEventListener("close", onClose, true);
    return () => {
      left = true;
      root.removeEventListener("close", onClose, true);
    };
  });
</script>

{#snippet retry()}
  <Button
    label={t("wiki_browse.retry")}
    busy={pending}
    onclick={() => void submit()}
  />
{/snippet}

<div bind:this={root}>
  <Dialog bind:open {title} {size} busy={pending || busy}>
    <div class="content">
      {@render children()}
      {#if error}
        <div {@attach intoView}>
          <NoticeBand tone="error" message={explain(error)} actions={retry} />
        </div>
      {/if}
    </div>
    {#snippet footer()}
      <Button
        label={close}
        variant={closeFirst ? "primary" : "secondary"}
        disabled={pending || busy}
        onclick={() => (open = false)}
      />
      {#if primary && waiting && !disabled}
        <span class="waiting">
          <Button label={waiting} onclick={() => onwaiting?.()} />
        </span>
      {:else if primary}
        <Button
          label={primary}
          variant={closeFirst ? "secondary" : "primary"}
          {disabled}
          busy={pending}
          onclick={(event: MouseEvent) => {
            // Lần bấm thứ hai của một cú bấm đúp không phải là ý định mới.
            if (event.detail <= 1) void submit();
          }}
        />
      {/if}
    {/snippet}
  </Dialog>
</div>

<style>
  .waiting {
    opacity: 0.7;
  }

  .content {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .content :global(p) {
    margin: 0;
  }

  .content :global(.note) {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
