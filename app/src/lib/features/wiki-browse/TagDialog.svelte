<!-- Hộp «Tạo tag» của hồ sơ (phiếu P-F17), làm theo hộp đặt tên tag của Ý tưởng. -->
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
    // Tên hồ sơ sẽ mang tag.
    profile: string;
    // Trả câu lỗi thì hộp ở lại cùng chữ đang gõ; không trả gì là đã xong.
    onsubmit: (name: string) => Promise<string | undefined>;
  }

  let { open = $bindable(), profile, onsubmit }: Props = $props();

  let name = $state("");
  let error = $state<string>();
  let sending = $state(false);

  $effect(() => {
    if (!open) return;
    untrack(() => (name = ""));
    error = undefined;
  });

  askAboutForm({
    open: () => open,
    dirty: () => retyped(name),
    sending: () => sending,
    discard: () => (open = false),
  });

  async function submit(): Promise<void> {
    if (sending) return;
    if (/\p{Cc}/u.test(name)) {
      error = t("wiki_browse.tag.control");
      return;
    }
    const value = name.trim();
    if (!value) {
      error = t("wiki_browse.tag.blank");
      return;
    }
    sending = true;
    error = await onsubmit(value);
    sending = false;
    if (error === undefined) open = false;
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    void submit();
  }
</script>

<Dialog
  bind:open
  title={t("wiki_browse.tag.create_title", { name: profile })}
  busy={sending}
>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div {onkeydown}>
    <TextField
      label={t("wiki_browse.tag.name")}
      bind:value={name}
      {error}
      oninput={() => (error = undefined)}
    />
  </div>
  {#snippet footer()}
    <Button
      label={t("wiki_browse.dialog.cancel")}
      disabled={sending}
      onclick={() => (open = false)}
    />
    <Button
      variant="primary"
      label={t("wiki_browse.tag.create")}
      busy={sending}
      onclick={() => void submit()}
    />
  {/snippet}
</Dialog>
