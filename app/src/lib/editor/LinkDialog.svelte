<!-- Hộp Liên kết của vùng viết (phiếu P-F07): thêm, sửa, gỡ. Chưa bôi chữ thì có thêm ô chữ hiện ra. -->
<script lang="ts">
  import { t } from "../i18n/translate";
  import Button from "../ui/basic/Button.svelte";
  import TextField from "../ui/basic/TextField.svelte";
  import Dialog from "../ui/overlay/Dialog.svelte";
  import type { LinkChoice, LinkTarget } from "./link";
  import { completeAddress, linkAddress } from "./link-address";

  interface Props {
    target: LinkTarget;
    // Hộp đã đóng, bằng đường nào cũng vậy; `null` là không đổi gì. Báo sau khi đóng, vì đổi bài lúc hộp còn giữ
    // focus thì con trỏ của trang không về chỗ viết và chữ gõ tiếp bị mất.
    onclose: (choice: LinkChoice | null) => void;
  }

  let { target, onclose }: Props = $props();

  const id = $props.id();
  // Nơi dùng dựng hộp mới cho mỗi lượt mở.
  // svelte-ignore state_referenced_locally
  let address = $state(target.href ?? "");
  let label = $state("");
  let refused = $state(false);
  let open = $state(true);
  let choice: LinkChoice | null = null;

  $effect(() => {
    if (!open) onclose(choice);
  });

  function save(event: SubmitEvent): void {
    event.preventDefault();
    // Địa chỉ còn bị từ chối thì ô vẫn hiện đúng chữ sẽ được dùng.
    address = completeAddress(address);
    const href = linkAddress(address);
    refused = href === null;
    if (href === null) return;
    choice = { href, label };
    open = false;
  }

  function remove(): void {
    choice = { href: null };
    open = false;
  }
</script>

<Dialog bind:open title={t("studio.link.title")}>
  <form id={`${id}-form`} onsubmit={save} novalidate>
    <TextField
      label={t("studio.link.address")}
      hint={t("studio.link.address_hint")}
      error={refused ? t("studio.link.address_invalid") : undefined}
      required
      bind:value={address}
      oninput={() => (refused = false)}
      onchange={() => (address = completeAddress(address))}
    />
    {#if target.from === target.to}
      <TextField
        label={t("studio.link.label")}
        hint={t("studio.link.label_hint")}
        bind:value={label}
      />
    {/if}
  </form>
  {#snippet footer()}
    {#if target.href !== null}
      <Button label={t("studio.link.remove")} onclick={remove} />
    {/if}
    <Button label={t("studio.link.cancel")} onclick={() => (open = false)} />
    <Button
      label={t("studio.link.save")}
      variant="primary"
      type="submit"
      form={`${id}-form`}
    />
  {/snippet}
</Dialog>

<style>
  form {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
</style>
