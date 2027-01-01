<!--
  Thanh trạng thái trên dữ liệu mẫu (phiếu P-B76), xem ở `#/p/status-bar`. Tham số: `size=compact`, `hidden=1`,
  `writing=0`, `save=editing|saving|error`, `backup=error`, `items=all|none`, `frames`, `tabs` (mặc định 2),
  `name` thay tên bài và tên tab.
-->
<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import {
    SAMPLE_LINES,
    SAMPLE_PLACE,
    statusItems,
    statusValues,
  } from "./sample";
  import { STATUS_ITEMS, type SaveState, type StatusItemId } from "./status";
  import StatusBar from "./StatusBar.svelte";

  let { params }: FeatureViewProps = $props();

  const SAVE_STATES: readonly SaveState[] = ["editing", "saving", "error"];

  const situation = $derived(viewState(params));
  const readOnly = $derived(
    situation === "read_only" || situation === "busy" || situation === "locked",
  );
  const writing = $derived(
    situation !== "first" && params.get("writing") !== "0",
  );
  const choice = $derived(params.get("items"));
  const enabled = $derived(
    choice === "all"
      ? new SvelteSet<StatusItemId>(STATUS_ITEMS)
      : choice === "none"
        ? new SvelteSet<StatusItemId>()
        : statusItems,
  );
  const count = (name: string) => Number(params.get(name) ?? 2);
  const name = $derived(params.get("name"));
  const values = $derived({
    ...statusValues(writing ? SAMPLE_PLACE : null),
    frames: count("frames"),
    tabs: count("tabs"),
    ...(name === null ? {} : { editDoc: name, editTab: name, mainTab: name }),
  });
  // Bấm «Thử lại» là lưu được, cho tới khi đổi tham số.
  let retried = $state(false);
  const save = $derived(
    (!retried && SAVE_STATES.find((name) => name === params.get("save"))) ||
      "saved",
  );

  $effect(() => {
    void params;
    return () => (retried = false);
  });

  let heading = $state<HTMLElement>();

  const tell = (key: string) => showToast({ message: t(key) });
</script>

{#if situation === "loading"}
  <div class="text"><LoadingState /></div>
{:else}
  <div class="host" data-status-host>
    <div class="text">
      <h1 tabindex="-1" bind:this={heading}>{t("resume.status.label")}</h1>
      <ViewStateNotice state={situation} />
      {#if writing}
        {#each SAMPLE_LINES as line (line)}<p>{line}</p>{/each}
      {/if}
    </div>
    <StatusBar
      {save}
      savedAt="20:34"
      {values}
      {enabled}
      size={params.get("size") === "compact" ? "compact" : "medium"}
      hidden={params.get("hidden") === "1"}
      backupError={params.get("backup") === "error"}
      {readOnly}
      ontoggle={(id: StatusItemId) => {
        if (!enabled.delete(id)) enabled.add(id);
      }}
      onitem={(id) => tell(`resume.status.tip.${id}`)}
      onretry={() => (retried = true)}
      onbackup={() => tell("resume.status.tip.last_backup")}
      onleave={() => heading?.focus()}
    />
  </div>
{/if}

<style>
  .host {
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .text {
    padding: var(--space-5) var(--space-6);
  }

  h1 {
    margin: 0 0 var(--space-4);
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
  }

  h1:focus {
    outline: none;
  }

  p {
    max-inline-size: var(--writing-measure);
    font-family: var(--font-writing);
    font-size: var(--font-size-writing);
    line-height: var(--line-height-writing);
  }
</style>
