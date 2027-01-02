<!-- Hộp «Đổi tên cột mốc» (phiếu P-B72; A26 `.dlg2`). Nơi dùng gắn hộp khi mở, gỡ ở `onclosed`. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import { dialogClosed } from "./dialog-closed";
  import type { WriteProblem } from "./write-problem";

  interface Props {
    name: string;
    // Ghi tên mới; hộp chỉ đóng khi ghi xong (phiếu P-F49, ca 14).
    onsave: (name: string) => Promise<WriteProblem | null>;
    // Tên đã ghi, `null` khi tác giả hủy hoặc không đổi gì. `unsure`: bỏ khi chưa biết lượt vừa gửi đã ghi hay chưa.
    onclosed: (name: string | null, unsure: boolean) => void;
  }

  let { name, onsave, onclosed }: Props = $props();

  let open = $state(true);
  let value = $state(untrack(() => name));
  let result: string | null = null;
  let busy = $state(false);
  let problem = $state.raw<WriteProblem | null>(null);
  const trimmed = $derived(value.trim());
  const unsure = $derived(problem?.pending === true);

  askAboutForm({
    open: () => open,
    dirty: () => retyped(value, name),
    sending: () => busy,
    discard: () => (open = false),
  });

  async function submit(): Promise<void> {
    if (!open || busy || !trimmed) return;
    if (trimmed !== name) {
      busy = true;
      problem = await onsave(trimmed);
      busy = false;
      if (problem !== null) return;
      result = trimmed;
    }
    open = false;
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    void submit();
  }
</script>

<div use:dialogClosed={() => onclosed(result, unsure)}>
  <Dialog bind:open title={t("journey.rename.title")} selectOnOpen>
    <p>{t("journey.rename.crumb")}</p>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div {onkeydown}>
      <TextField
        label={t("journey.rename.label")}
        bind:value
        disabled={unsure}
        readonly={busy}
      />
    </div>
    {#if problem}<p class="problem" role="alert">{problem.message}</p>{/if}
    {#snippet footer()}
      <Button
        label={t(unsure ? "journey.drop" : "journey.cancel")}
        onclick={() => (open = false)}
      />
      <Button
        label={t(unsure ? "journey.retry" : "journey.rename.save")}
        variant="primary"
        {busy}
        disabled={!trimmed}
        onclick={() => void submit()}
      />
    {/snippet}
  </Dialog>
</div>

<style>
  p {
    margin: 0 0 var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .problem {
    margin: var(--space-2) 0 0;
    color: var(--color-error);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
