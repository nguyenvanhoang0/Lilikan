<!-- Hỏi trước khi dựng lại lịch từ mẫu: nói rõ phần giữ, phần thay (phiếu P-E22). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import type { TemplateCode } from "./calendar";
  import { templateName } from "./labels";

  interface Props {
    // Mẫu đang hỏi; `null` là hộp đóng.
    code: TemplateCode | null;
    calendar: string;
    onclose: () => void;
    onconfirm: (code: TemplateCode) => void;
  }

  let { code, calendar, onclose, onconfirm }: Props = $props();
</script>

<Dialog
  open={code !== null}
  title={code ? t("calendar.rebuild.title", { name: templateName(code) }) : ""}
  oncancel={onclose}
>
  <ul>
    <li>{t("calendar.rebuild.keep", { name: calendar })}</li>
    <li>{t("calendar.rebuild.replace")}</li>
    <li>{t("calendar.rebuild.scenes")}</li>
  </ul>
  {#snippet footer()}
    <Button label={t("calendar.rebuild.cancel")} onclick={onclose} />
    <Button
      label={t("calendar.rebuild.confirm")}
      variant="primary"
      onclick={() => {
        if (code) onconfirm(code);
      }}
    />
  {/snippet}
</Dialog>

<style>
  ul {
    margin: 0;
    padding-inline-start: var(--space-5);
    overflow-wrap: anywhere;
  }
</style>
