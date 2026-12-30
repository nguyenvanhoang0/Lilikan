<!-- Khung chung của bốn hộp Lưu trữ, xóa, khôi phục (phiếu P-B80; A20 `.dlg2.wide`). Mở vào nút Hủy và không có
     biểu mẫu, nên Enter không bao giờ chạy nút chính. Tác động đổi giữa chừng thì phải xem lại trước khi chạy. -->
<script lang="ts">
  import { onMount, tick, untrack, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import type { CommandOutcome } from "./archive";

  interface Props {
    // Chữ dưới đây đều đã qua t().
    title: string;
    crumb: string;
    primary: string;
    danger?: boolean;
    disabled?: boolean;
    // Có thì tác động đã đổi từ lúc xem: hiện câu này kèm «Xem trước lại».
    staleMessage?: string | null;
    onrefresh?: () => void;
    // Lượt ghi trước khi mở hộp đã lỗi: hiện sẵn lý do kèm Thử lại (phiếu P-E33).
    initialFailure?: string | null;
    // Lệnh phụ ở đầu chân hộp; bấm thì hộp đóng rồi mới chạy.
    secondary?: { readonly label: string; readonly run: () => void };
    onopened: () => void;
    onsubmit: () => Promise<CommandOutcome>;
    // Hộp đã đóng hẳn và focus đã về nơi mở, chạy trước `ondone` và lệnh phụ.
    onclosed: () => void;
    ondone: (outcome: CommandOutcome & { kind: "done" }) => void;
    children: Snippet;
  }

  let {
    title,
    crumb,
    primary,
    danger = false,
    disabled = false,
    staleMessage = null,
    onrefresh,
    initialFailure = null,
    secondary,
    onopened,
    onsubmit,
    onclosed,
    ondone,
    children,
  }: Props = $props();

  let open = $state(true);
  let pending = $state(false);
  let busy = $state(false);
  let failure = $state<string | null>(untrack(() => initialFailure));
  let root: HTMLDivElement;
  let cancelSlot = $state<HTMLSpanElement>();
  // Việc chạy sau khi hộp đóng: báo kết quả, hoặc lệnh phụ.
  let after: (() => void) | undefined;
  let mounted = true;

  function focusCancel(): void {
    void tick().then(() => cancelSlot?.querySelector("button")?.focus());
  }

  // Lấy ra trước khi chạy, để mỗi việc chỉ chạy một lần dù hộp đóng xong hay bị gỡ trước.
  function takeAfter(): (() => void) | undefined {
    const next = after;
    after = undefined;
    return next;
  }

  async function submit(): Promise<void> {
    if (disabled || staleMessage !== null || pending) return;
    pending = true;
    const outcome = await onsubmit();
    pending = false;
    busy = outcome.kind === "busy";
    failure = outcome.kind === "busy" ? (outcome.message ?? null) : null;
    if (outcome.kind !== "done") return;
    after = () => ondone(outcome);
    // Rời màn trong lúc đang ghi: không còn sự kiện `close` nào để chờ.
    if (mounted) open = false;
    else takeAfter()?.();
  }

  function refresh(): void {
    onrefresh?.();
    focusCancel();
  }

  onMount(() => {
    focusCancel();
    onopened();
    // `Dialog` trả focus về nơi mở trong lượt xử lý `close`. Chờ hết lượt đó rồi mới gỡ hộp và báo, để thông báo
    // và chỗ focus kế tiếp không bị ghi đè.
    const onClose = () => {
      globalThis.setTimeout(() => {
        const next = takeAfter();
        onclosed();
        next?.();
      });
    };
    root.addEventListener("close", onClose, true);
    // Lệnh đã ghi xong mà màn bị gỡ trước khi hộp kịp đóng thì vẫn phải báo, nếu không sẽ mất Hoàn tác.
    return () => {
      mounted = false;
      root.removeEventListener("close", onClose, true);
      takeAfter()?.();
    };
  });
</script>

<div bind:this={root}>
  <Dialog bind:open {title} size="preview" busy={pending}>
    <div class="content">
      <p class="crumb">{crumb}</p>
      {@render children()}
      {#if staleMessage !== null}
        <div class="stale" role="alert">
          <span>{staleMessage}</span>
          <Button label={t("archive.dialog.review_again")} onclick={refresh} />
        </div>
      {:else if failure !== null}
        <div class="stale" role="alert">
          <span>{failure}</span>
          <Button
            label={t("shell.vault.retry")}
            onclick={() => void submit()}
          />
        </div>
      {:else if busy}
        <ViewStateNotice state="busy" onretry={() => void submit()} />
      {/if}
    </div>
    {#snippet footer()}
      {#if secondary}
        {@const { label, run } = secondary}
        <span class="secondary">
          <Button
            {label}
            disabled={pending}
            onclick={() => {
              after = run;
              open = false;
            }}
          />
        </span>
      {/if}
      <span bind:this={cancelSlot}>
        <Button
          label={t("archive.dialog.cancel")}
          disabled={pending}
          onclick={() => (open = false)}
        />
      </span>
      <span class:danger>
        <Button
          label={primary}
          variant="primary"
          disabled={disabled || staleMessage !== null}
          busy={pending}
          onclick={(event: MouseEvent) => {
            // Lần bấm thứ hai của một cú bấm đúp không phải là ý định mới.
            if (event.detail <= 1) void submit();
          }}
        />
      </span>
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

  .crumb,
  .content :global(.note) {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .stale {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid
      color-mix(in srgb, var(--color-error) 30%, transparent);
    border-radius: var(--radius-control);
    background: var(--color-error-bg);
    color: var(--color-error);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .stale span {
    flex: 1;
  }

  .secondary {
    margin-inline-end: auto;
  }

  .danger :global(button) {
    border-color: var(--color-error);
    background: var(--color-error);
    color: var(--color-paper);
  }
</style>
