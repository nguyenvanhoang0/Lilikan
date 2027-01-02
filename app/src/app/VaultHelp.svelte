<!-- Trợ giúp khi kho chưa mở được (phiếu P-F70, ca 7): cùng nội dung với Cài đặt › Trợ giúp, thay chỗ màn mở kho cho tới
     khi tác giả quay lại. Không gọi lệnh nào cần kho. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import FeatureLibrary from "../lib/features/settings-general/FeatureLibrary.svelte";
  import HelpGroup from "../lib/features/settings-general/HelpGroup.svelte";
  import type { HelpPage } from "../lib/features/settings-general/settings";
  import type { AppVersion } from "../lib/features/settings-general/version";
  import { t } from "../lib/i18n/translate";
  import type { CfgDiagReportGetRes } from "../lib/types/gen/CfgDiagReportGetRes";
  import Button from "../lib/ui/basic/Button.svelte";

  interface Props {
    readVersion: () => Promise<AppVersion>;
    readFailures: () => Promise<CfgDiagReportGetRes>;
    onback: () => void;
  }

  let { readVersion, readFailures, onback }: Props = $props();

  let root = $state<HTMLElement>();
  let features = $state(false);

  async function focusHeading(): Promise<void> {
    await tick();
    root?.querySelector<HTMLElement>("h1")?.focus();
  }
  onMount(() => void focusHeading());

  function show(next: boolean): void {
    features = next;
    void focusHeading();
  }
</script>

<main class="help" bind:this={root} data-vault-help>
  {#if features}
    <FeatureLibrary closed onback={() => show(false)} />
  {:else}
    <div>
      <Button label={t("settings_general.help.back")} onclick={onback} />
    </div>
    <h1 tabindex="-1">{t("shell.nav.help")}</h1>
    <p class="lead">{t("settings_general.help.lead")}</p>
    <HelpGroup
      live
      closed
      licenses={[]}
      {readVersion}
      {readFailures}
      onopen={(page: HelpPage) => {
        if (page === "features") show(true);
      }}
    />
  {/if}
</main>

<style>
  .help {
    box-sizing: border-box;
    min-inline-size: 0;
    padding: var(--space-5) var(--space-6) var(--space-8);
    background: var(--color-bg);
    color: var(--color-text);
    font: var(--font-size-body) / var(--line-height-body) var(--font-ui);
    overflow-wrap: anywhere;
  }

  h1 {
    margin: var(--space-3) 0 0;
    font-size: var(--font-size-page-title);
    line-height: var(--line-height-page-title);
    outline: 0;
  }

  .lead {
    margin: var(--space-2) 0 0;
    color: var(--color-text-muted);
  }

  /* Như nhóm Trợ giúp ở Cài đặt. */
  .help :global(.block) {
    max-inline-size: calc(13 * var(--space-8) + 2 * var(--space-6));
    margin-block-start: var(--space-5);
  }

  .help :global(.block > h3) {
    margin: 0 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
  }
</style>
