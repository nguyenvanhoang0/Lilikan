<!-- Dòng báo hộp đang mở lại với nháp cũ (phiếu P-U14, hàng 2). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";

  interface Props {
    onrestart: () => void;
  }

  let { onrestart }: Props = $props();
</script>

<p data-draft-notice>
  <span>{t("propositions.draft.left")}</span>
  <span aria-hidden="true">·</span>
  <Button label={t("propositions.draft.restart")} onclick={onrestart} />
</p>

<style>
  p {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
