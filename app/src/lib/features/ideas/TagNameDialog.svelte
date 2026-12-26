<!-- Hộp đặt tên tag (phiếu P-B68), dùng cho tạo mới và đổi tên. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";

  interface Props {
    open: boolean;
    title: string;
    submitLabel: string;
    // Tên phạm vi, để nói rõ tag trùng ở đâu.
    scope: string;
    initial?: string;
    // Trả `false` khi tên đã có trong phạm vi: hộp ở lại.
    onsubmit: (name: string) => boolean;
  }

  let {
    open = $bindable(),
    title,
    submitLabel,
    scope,
    initial = "",
    onsubmit,
  }: Props = $props();

  let name = $state("");
  let error = $state<string>();

  $effect(() => {
    if (!open) return;
    name = untrack(() => initial);
    error = undefined;
  });

  function submit(): void {
    const value = name.trim();
    if (!value) error = t("ideas.tag_name.blank");
    else if (onsubmit(value)) open = false;
    else error = t("ideas.tag_name.taken", { scope });
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    submit();
  }
</script>

<Dialog bind:open {title}>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div onkeydown={onKeydown}>
    <TextField
      label={t("ideas.tag_name.label")}
      bind:value={name}
      {error}
      oninput={() => (error = undefined)}
    />
  </div>
  {#snippet footer()}
    <Button label={t("ideas.tag_name.cancel")} onclick={() => (open = false)} />
    <Button variant="primary" label={submitLabel} onclick={submit} />
  {/snippet}
</Dialog>
