<!-- Khung chung của ba hộp Đổi tên, Gộp, Lưu trữ (phiếu P-B67): mở vào nút Hủy; chỗ dùng đổi giữa chừng thì khóa
     nút chính tới khi xem lại; kho bận thì giữ nguyên hộp. Nơi dùng gắn hộp khi mở và gỡ ở `onclosed`. -->
<script lang="ts">
  import { onMount, tick, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { askAboutForm } from "../../workspace/pending-form.svelte";
  import Band from "./Band.svelte";
  import type { CommandOutcome, DoneOutcome, UsagePreview } from "./usage";

  interface Props {
    // Chữ dưới đây đều đã qua t().
    title: string;
    // Hộp đổi tên: bôi sẵn tên cũ (phiếu P-F42).
    selectOnOpen?: boolean;
    crumb: string;
    primary: string;
    staleMessage: string;
    disabled: boolean;
    // Còn chữ đã gõ mà chưa ghi: rời màn, đóng cửa sổ thì được hỏi.
    dirty?: boolean;
    // Bản chỗ dùng tác giả đang xem trong hộp, và bản mới nhất.
    seen: UsagePreview;
    preview: UsagePreview;
    // Chạy lệnh trên bản đang xem; `null` khi hộp cần hỏi thêm.
    onsubmit: () => Promise<CommandOutcome> | null;
    onrefresh?: () => void;
    onretry: () => void;
    // Hộp đã đóng hẳn và focus đã về nơi mở.
    onclosed: () => void;
    ondone: (outcome: DoneOutcome) => void;
    children: Snippet;
  }

  let {
    title,
    selectOnOpen = false,
    crumb,
    primary,
    staleMessage,
    disabled,
    dirty = false,
    seen = $bindable(),
    preview,
    onsubmit,
    onrefresh,
    onretry,
    onclosed,
    ondone,
    children,
  }: Props = $props();

  let open = $state(true);
  let pending = $state(false);
  let busy = $state(false);
  let root: HTMLDivElement;
  let cancelSlot = $state<HTMLSpanElement>();
  let closed = false;
  let outcome: DoneOutcome | undefined;

  const stale = $derived(seen.rev !== preview.rev);

  askAboutForm({
    open: () => open,
    dirty: () => dirty,
    sending: () => dirty && pending,
    discard: () => (open = false),
  });

  export function focusCancel(): void {
    void tick().then(() => cancelSlot?.querySelector("button")?.focus());
  }

  export async function submit(): Promise<void> {
    if (disabled || stale || pending) return;
    const running = onsubmit();
    if (!running) return;
    pending = true;
    const result = await running;
    pending = false;
    busy = result.kind === "busy";
    if (result.kind !== "done") return;
    if (closed) {
      ondone(result);
      return;
    }
    outcome = result;
    open = false;
  }

  function refresh(): void {
    seen = preview;
    onrefresh?.();
    focusCancel();
  }

  function retry(): void {
    onretry();
    void submit();
  }

  onMount(() => {
    focusCancel();
    // `Dialog` trả focus về nơi mở trong lượt xử lý `close`. Chờ hết lượt đó rồi mới gỡ hộp và báo, để thông báo
    // và chỗ focus kế tiếp không bị ghi đè.
    const onClose = () => {
      closed = true;
      globalThis.setTimeout(() => {
        onclosed();
        if (outcome) ondone(outcome);
      });
    };
    root.addEventListener("close", onClose, true);
    return () => root.removeEventListener("close", onClose, true);
  });
</script>

<div bind:this={root}>
  <Dialog bind:open {title} size="preview" {selectOnOpen}>
    <div class="content">
      <p class="crumb">{crumb}</p>
      {@render children()}
      {#if stale}
        <Band
          tone="error"
          message={staleMessage}
          action={t("wiki_usage.dialog.review_again")}
          onaction={refresh}
        />
      {:else if busy}
        <ViewStateNotice state="busy" onretry={retry} />
      {/if}
    </div>
    {#snippet footer()}
      <span bind:this={cancelSlot}>
        <Button
          label={t("wiki_usage.dialog.cancel")}
          onclick={() => (open = false)}
        />
      </span>
      <Button
        label={primary}
        variant="primary"
        disabled={disabled || stale}
        busy={pending}
        onclick={(event: MouseEvent) => {
          // Lần bấm thứ hai của một cú bấm đúp không phải là ý định mới.
          if (event.detail <= 1) void submit();
        }}
      />
    {/snippet}
  </Dialog>
</div>

<style>
  .content {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .crumb {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .content :global(.note) {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .content :global(.lead) {
    margin: 0;
  }
</style>
