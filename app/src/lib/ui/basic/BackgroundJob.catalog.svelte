<script lang="ts">
  import { t } from "../../i18n/translate";
  import BackgroundJob from "./BackgroundJob.svelte";
  import Button from "./Button.svelte";

  let visible = $state(true);
  let running = $state(true);
</script>

{#if visible}
  <BackgroundJob
    title={t("settings.restore.title")}
    status={t(running ? "settings.job.verifying" : "settings.job.cancelled")}
    message={t("settings.job.keeps_vault")}
    {running}
    onminimize={() => {
      visible = false;
    }}
  >
    {#snippet actions()}
      <Button
        label={t(running ? "settings.common.cancel" : "settings.job.restart")}
        onclick={() => {
          running = !running;
        }}
      />
    {/snippet}
  </BackgroundJob>
{:else}
  <Button
    label={t("settings.job.label")}
    onclick={() => {
      visible = true;
    }}
  />
{/if}
