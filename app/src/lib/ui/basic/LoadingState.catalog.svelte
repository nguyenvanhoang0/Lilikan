<!-- Ví dụ catalog của LoadingState: câu chung và câu theo ngữ cảnh. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import LoadingState from "./LoadingState.svelte";
</script>

<div class="row">
  <LoadingState />
  <LoadingState label={t("ui.basic.loading_state.sample_index")} />
</div>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-5);
  }
</style>
