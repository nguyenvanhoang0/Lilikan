<!-- Ví dụ catalog của TextField: bắt buộc có giải thích, đang lỗi, không bắt buộc. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import TextField from "./TextField.svelte";

  let title = $state("Mùa gió chướng");
  let empty = $state("");
  let alias = $state("");
</script>

<div class="fields">
  <TextField
    label={t("ui.basic.text_field.sample_label")}
    hint={t("ui.basic.text_field.sample_hint")}
    required
    bind:value={title}
  />
  <TextField
    label={t("ui.basic.text_field.sample_label")}
    error={t("ui.basic.text_field.sample_error")}
    required
    bind:value={empty}
  />
  <TextField
    label={t("ui.basic.text_field.sample_optional")}
    bind:value={alias}
  />
</div>

<style>
  .fields {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
    gap: var(--space-5);
  }
</style>
