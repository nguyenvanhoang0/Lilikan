<!-- Ví dụ catalog của Switch: đang tắt, đang bật, không đổi được. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Switch from "./Switch.svelte";

  let off = $state(false);
  let on = $state(true);
</script>

<div class="row">
  <Switch label={t("ui.basic.switch.sample_label")} bind:checked={off} />
  <Switch label={t("ui.basic.switch.sample_label")} bind:checked={on} />
  <Switch label={t("ui.basic.switch.sample_label")} checked disabled />
</div>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-5);
  }
</style>
