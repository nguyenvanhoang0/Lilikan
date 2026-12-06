<!-- Ví dụ catalog của Button: hai vai trò, có biểu tượng, chỉ biểu tượng, đang chạy, tắt. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "./Button.svelte";

  let count = $state(0);
</script>

{#snippet search()}
  <svg width="19" height="19" viewBox="0 0 24 24">
    <circle
      cx="10.8"
      cy="10.8"
      r="6.8"
      fill="none"
      stroke="currentColor"
      stroke-width="1.7"
    />
    <path
      d="m16 16 5 5"
      stroke="currentColor"
      stroke-width="1.7"
      stroke-linecap="round"
    />
  </svg>
{/snippet}

<div class="row">
  <Button
    variant="primary"
    label={t("ui.basic.button.sample_resume")}
    onclick={() => (count += 1)}
  />
  <Button
    label={t("ui.basic.button.sample_create_draft")}
    onclick={() => (count += 1)}
  />
  <Button
    label={t("ui.basic.button.sample_search")}
    icon={search}
    onclick={() => (count += 1)}
  />
  <Button
    label={t("ui.basic.button.sample_search")}
    icon={search}
    iconOnly
    onclick={() => (count += 1)}
  />
  <Button
    variant="primary"
    label={t("ui.basic.button.sample_busy")}
    busy
    onclick={() => (count += 1)}
  />
  <Button label={t("ui.basic.button.sample_import")} disabled />
</div>
<p class="count" data-testid="button-count">
  {t("ui.basic.button.sample_count", { count })}
</p>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    align-items: center;
  }

  .count {
    margin: var(--space-2) 0 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }
</style>
