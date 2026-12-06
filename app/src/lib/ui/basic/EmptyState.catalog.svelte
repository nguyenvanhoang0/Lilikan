<!-- Ví dụ catalog của EmptyState: Thư viện trống (Trang-thai §1), tạo nháp đi thẳng vào vùng gõ. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "./Button.svelte";
  import EmptyState from "./EmptyState.svelte";
</script>

<EmptyState
  title={t("ui.basic.empty_state.sample_title")}
  description={t("ui.basic.empty_state.sample_description")}
  level={3}
>
  {#snippet actions()}
    <Button
      variant="primary"
      label={t("ui.basic.button.sample_create_draft")}
    />
    <Button label={t("ui.basic.button.sample_import")} />
  {/snippet}
</EmptyState>
