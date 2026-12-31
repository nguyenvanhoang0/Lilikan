<!-- Nút tạo bản thảo ở Thư viện, trang Truyện và trang Quyển (phiếu P-B59). Kho chỉ đọc thì khóa kèm câu giải thích
     luôn hiện cạnh nút, vì nút khóa không nhận focus nên chú giải khi rê chuột không đủ. Trang đã có dải báo chỉ
     đọc thì nút trỏ tới dải đó thay cho câu riêng (phiếu P-E73). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";

  interface Props {
    label: string;
    variant?: "primary" | "secondary";
    busy: boolean;
    locked: boolean;
    // Hiện phím tắt cạnh nút: chỉ ở Thư viện, vì Ctrl+N luôn tạo bản thảo độc lập.
    shortcut?: boolean;
    // `id` của câu trên trang đã giải thích vì sao khóa.
    explainedBy?: string;
    onclick: () => void;
  }

  let {
    label,
    variant = "secondary",
    busy,
    locked,
    shortcut = false,
    explainedBy,
    onclick,
  }: Props = $props();

  const uid = $props.id();
  const noteId = `${uid}-locked`;
</script>

<div
  class="new-draft"
  role="group"
  aria-label={label}
  aria-describedby={locked ? (explainedBy ?? noteId) : undefined}
>
  <Button {label} {variant} {busy} disabled={locked} {onclick} />
  {#if locked && explainedBy === undefined}
    <p id={noteId}>{t("library.draft.locked")}</p>
  {:else if shortcut && !locked}
    <kbd aria-hidden="true">{t("library.draft.shortcut")}</kbd>
  {/if}
</div>

<style>
  .new-draft {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  p,
  kbd {
    margin: 0;
    font-family: var(--font-ui);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    color: var(--color-text-muted);
  }
</style>
