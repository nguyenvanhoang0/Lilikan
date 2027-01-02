<!-- Khung hộp có một việc ghi của trang soạn (phiếu P-E31): lỗi hiện trong hộp, chữ đang gõ còn nguyên, bấm lại thì
     gửi lại đúng lượt cũ. Nơi dùng gắn hộp khi mở và gỡ ở `onclosed`. -->
<script lang="ts">
  import { onMount, tick, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm } from "../../workspace/pending-form.svelte";
  import { errorText, hasCode } from "./live-profile";

  interface Props {
    // Chữ đã qua t().
    title: string;
    confirm: string;
    disabled?: boolean;
    // Còn chữ đã gõ mà chưa ghi: rời màn, đóng cửa sổ thì được hỏi (phiếu P-F95, ca 4b).
    dirty: boolean;
    // Câu thay cho lỗi `conflict.state`, thường là trùng tên.
    conflict: string;
    onsubmit: () => Promise<unknown>;
    // Hộp đã đóng hẳn và focus đã về nơi mở.
    onclosed: (saved: boolean) => void;
    children: Snippet;
  }

  let {
    title,
    confirm,
    disabled = false,
    dirty,
    conflict,
    onsubmit,
    onclosed,
    children,
  }: Props = $props();

  let open = $state(true);
  let pending = $state(false);
  let error = $state<string>();
  let saved = false;
  let root: HTMLDivElement;

  askAboutForm({
    open: () => open,
    dirty: () => dirty,
    sending: () => pending,
    discard: () => (open = false),
  });

  async function submit(): Promise<void> {
    if (disabled || pending) return;
    pending = true;
    try {
      await onsubmit();
      saved = true;
      open = false;
    } catch (reason) {
      error = hasCode(reason, "conflict.state") ? conflict : errorText(reason);
    } finally {
      pending = false;
    }
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    if (!(event.target instanceof HTMLInputElement)) return;
    event.preventDefault();
    void submit();
  }

  onMount(() => {
    // `Dialog` đưa focus vào nút × trước; ở đây bắt đầu từ ô nhập.
    void tick().then(() => {
      const field = root.querySelector<HTMLInputElement>(".content input");
      field?.focus();
      field?.select();
    });
    // Chờ `Dialog` trả focus xong rồi mới gỡ hộp.
    const onClose = () => void globalThis.setTimeout(() => onclosed(saved));
    root.addEventListener("close", onClose, true);
    return () => root.removeEventListener("close", onClose, true);
  });
</script>

<div bind:this={root}>
  <Dialog bind:open {title} size="medium" busy={pending}>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="content" {onkeydown}>
      {@render children()}
      {#if error}<p class="error" role="alert">{error}</p>{/if}
    </div>
    {#snippet footer()}
      <Button
        label={t("wiki_edit.cancel")}
        disabled={pending}
        onclick={() => (open = false)}
      />
      <Button
        label={confirm}
        variant="primary"
        busy={pending}
        {disabled}
        onclick={() => void submit()}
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

  .error {
    margin: 0;
    color: var(--color-error);
    font-size: var(--font-size-secondary);
  }
</style>
