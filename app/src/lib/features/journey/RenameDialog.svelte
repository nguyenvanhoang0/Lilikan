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

  interface Props {
    name: string;
    // `null` khi tác giả hủy hoặc không đổi gì.
    onclosed: (name: string | null) => void;
  }

  let { name, onclosed }: Props = $props();

  let open = $state(true);
  let value = $state(untrack(() => name));
  let result: string | null = null;
  const trimmed = $derived(value.trim());

  askAboutForm({
    open: () => open,
    dirty: () => retyped(value, name),
    discard: () => (open = false),
  });

  function submit(): void {
    if (!open || !trimmed) return;
    result = trimmed === name ? null : trimmed;
    open = false;
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    submit();
  }
</script>

<div use:dialogClosed={() => onclosed(result)}>
  <Dialog bind:open title={t("journey.rename.title")} selectOnOpen>
    <p>{t("journey.rename.crumb")}</p>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div {onkeydown}>
      <TextField label={t("journey.rename.label")} bind:value />
    </div>
    {#snippet footer()}
      <Button label={t("journey.cancel")} onclick={() => (open = false)} />
      <Button
        label={t("journey.rename.save")}
        variant="primary"
        disabled={!trimmed}
        onclick={submit}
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
</style>
