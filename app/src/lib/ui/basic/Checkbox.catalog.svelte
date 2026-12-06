<!-- Ví dụ catalog của Checkbox: bật được bằng chuột, Space và Enter; một ô tắt. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Checkbox from "./Checkbox.svelte";

  let checked = $state(false);
</script>

<div class="row">
  <Checkbox label={t("ui.basic.checkbox.sample_label")} bind:checked />
  <Checkbox label={t("ui.basic.checkbox.sample_label")} checked disabled />
</div>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-5);
  }
</style>
