<!-- Khung chung của bốn hộp Đổi tên, Tên khác, Nhãn, Lưu trữ (phiếu P-E05), rút từ `wiki-usage/UsageDialog.svelte`.
     Lỗi ghi hiện trong hộp kèm Thử lại, chữ đang gõ còn nguyên. Nơi dùng gắn hộp khi mở và gỡ ở `onclosed`. -->
<script lang="ts">
  import { onMount, tick, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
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
    busy?: boolean;
    // Nút đóng là lựa chọn nên theo, ví dụ «Giữ bản cũ», nên mang màu của nút chính.
    closeFirst?: boolean;
    // Câu cho lỗi ghi; bỏ trống thì theo mã lỗi.
    explain?: (error: unknown) => string;
    // Trả việc cần làm khi hộp đã đóng hẳn, ví dụ hiện thông báo.
    onsubmit?: () => Promise<Announce | void>;
    // Hộp đã đóng hẳn và focus đã về nơi mở. `unsure`: lượt ghi cuối lỗi nên màn cần đọc lại.
    onclosed: (unsure: boolean) => void;
    children: Snippet;
  }

  let {
    title,
    primary,
    close,
    disabled = false,
    busy = false,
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

  export async function submit(): Promise<void> {
    if (disabled || pending || !onsubmit) return;
    pending = true;
    try {
      after = await onsubmit();
      error = undefined;
      open = false;
    } catch (reason) {
      error = reason;
    } finally {
      pending = false;
    }
  }

  onMount(() => {
    // `Dialog` đưa focus vào nút × trước; hộp có ô nhập thì bắt đầu ở ô đó, không thì ở nút an toàn.
    void tick().then(() => {
      const field = root.querySelector<HTMLInputElement>(".content input");
      const target = field ?? root.querySelector<HTMLElement>("footer button");
      target?.focus();
      if (field?.type === "text") field.select();
    });
    // Chờ `Dialog` trả focus xong rồi mới gỡ hộp.
    const onClose = () =>
      void globalThis.setTimeout(() => {
        onclosed(error !== undefined);
        after?.();
      });
    root.addEventListener("close", onClose, true);
    return () => root.removeEventListener("close", onClose, true);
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
  <Dialog bind:open {title} size="medium" busy={pending || busy}>
    <div class="content">
      {@render children()}
      {#if error}
        <NoticeBand tone="error" message={explain(error)} actions={retry} />
      {/if}
    </div>
    {#snippet footer()}
      <Button
        label={close}
        variant={closeFirst ? "primary" : "secondary"}
        disabled={pending || busy}
        onclick={() => (open = false)}
      />
      {#if primary}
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
