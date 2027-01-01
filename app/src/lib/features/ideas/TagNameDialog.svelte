<!-- Hộp đặt tên tag (phiếu P-B68), dùng cho tạo mới và đổi tên. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";

  interface Props {
    open: boolean;
    title: string;
    submitLabel: string;
    initial?: string;
    // Trả câu lỗi (tên trùng, tính năng tắt…) thì hộp ở lại; không trả gì là đã xong.
    onsubmit: (
      name: string,
    ) => Promise<string | undefined> | string | undefined;
  }

  let {
    open = $bindable(),
    title,
    submitLabel,
    initial = "",
    onsubmit,
  }: Props = $props();

  let name = $state("");
  let error = $state<string>();
  let sending = $state(false);

  $effect(() => {
    if (!open) return;
    name = untrack(() => initial);
    error = undefined;
  });

  askAboutForm({
    open: () => open,
    dirty: () => retyped(name, initial),
    sending: () => sending,
    discard: () => (open = false),
  });

  async function submit(): Promise<void> {
    if (sending) return;
    const value = name.trim();
    if (!value) {
      error = t("ideas.tag_name.blank");
      return;
    }
    sending = true;
    error = await onsubmit(value);
    sending = false;
    if (error === undefined) open = false;
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    void submit();
  }
</script>

<Dialog bind:open {title} busy={sending}>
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
    <Button
      label={t("ideas.tag_name.cancel")}
      disabled={sending}
      onclick={() => (open = false)}
    />
    <Button
      variant="primary"
      label={submitLabel}
      busy={sending}
      onclick={() => void submit()}
    />
  {/snippet}
</Dialog>
