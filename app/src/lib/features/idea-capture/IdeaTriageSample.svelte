<!--
  Duyệt nhanh trên dữ liệu mẫu (phiếu P-B69), xem ở `#/p/idea-triage`. Bộ lọc của trang Ý tưởng đi qua địa chỉ:
  `scope` = story | library | all, `lifecycle` = new | keep | later | all, `use` có giá trị khi đang lọc Nơi dùng.
-->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import { LIFECYCLES, type Lifecycle } from "./ideas";
  import IdeaTriage from "./IdeaTriage.svelte";
  import OffNotice from "./OffNotice.svelte";
  import { LIBRARY_ID, SAMPLE_SCOPES, sampleStore, STORY_ID } from "./sample";
  import { currentCard, type ReviewAction } from "./triage";
  import TriageAction from "./TriageAction.svelte";
  import TriageStart from "./TriageStart.svelte";

  let { params, onback }: FeatureViewProps = $props();

  const query = $derived(params.toString());
  const store = $derived(sampleStore(viewState(params), params.get("case")));
  const situation = $derived(store.situation);
  const readOnly = $derived(
    situation === "read_only" || situation === "locked",
  );

  type Phase = "choose" | "resume" | "cards";
  let phase = $state<Phase>("choose");
  let scopeId = $state(STORY_ID);

  const run = $derived(store.run(scopeId));
  const card = $derived(run && currentCard(store.ideas, run));
  const scopeLabel = $derived(
    SAMPLE_SCOPES.find((scope) => scope.id === scopeId)?.label ?? "",
  );
  const lastStep = $derived(run?.steps.at(-1));

  function start(lifecycle: Lifecycle): void {
    store.startRun(scopeId, lifecycle);
    phase = "cards";
  }

  let wanted: Lifecycle = "new";

  function choose(scope: string, lifecycle: Lifecycle): void {
    scopeId = scope;
    wanted = lifecycle;
    if (store.unfinishedRun(scope)) phase = "resume";
    else start(lifecycle);
  }

  // Lượt phải gồm đúng một phạm vi và một vòng đời: bộ lọc rộng hơn thì hỏi.
  function enter(filters: URLSearchParams): void {
    const lifecycle = filters.get("lifecycle") ?? "new";
    const known = LIFECYCLES.find((code) => code === lifecycle);
    scopeId = filters.get("scope") === "library" ? LIBRARY_ID : STORY_ID;
    if (filters.get("scope") === "all" || filters.has("use") || !known)
      phase = "choose";
    else choose(scopeId, known);
  }

  $effect.pre(() => {
    const filters = new URLSearchParams(query);
    untrack(() => enter(filters));
  });

  function stop(): void {
    showToast({ message: t("idea_capture.triage.stopped") });
    onback();
  }
</script>

<div class="page">
  <header>
    <div>
      <p class="crumb">{t("idea_capture.triage.crumb")}</p>
      <h1>{t("idea_capture.triage.title")}</h1>
    </div>
    {#if situation !== "off" && phase === "cards" && card}
      <TriageAction
        label={t("idea_capture.triage.stop")}
        quiet
        onclick={stop}
      />
    {/if}
  </header>
  <ViewStateNotice state={situation} onretry={() => store.retry()} />
  {#if situation === "off"}
    <OffNotice />
  {:else if store.ideas.length === 0 || (phase === "cards" && run?.queue.length === 0)}
    <EmptyState
      title={store.ideas.length === 0
        ? t("idea_capture.empty")
        : t("idea_capture.triage.none")}
    >
      {#snippet actions()}
        <Button label={t("idea_capture.triage.back")} onclick={onback} />
      {/snippet}
    </EmptyState>
  {:else if phase === "cards" && run}
    <!-- «Mở ý đầy đủ» mở trang Ý tưởng của P-B68, chưa nối ở đây. -->
    <IdeaTriage
      {card}
      total={run.queue.length}
      {scopeLabel}
      {readOnly}
      canUndo={lastStep !== undefined &&
        (!readOnly || lastStep.action === "skip")}
      ongrade={(action: ReviewAction) => store.grade(scopeId, action)}
      onundo={(force: boolean) => store.undo(scopeId, force)}
      onfull={() => {}}
      onfinish={onback}
    />
  {:else}
    {#key phase}
      <TriageStart
        scopes={SAMPLE_SCOPES}
        {scopeId}
        resume={phase === "resume" && run && card
          ? {
              scopeLabel,
              lifecycle: run.lifecycle,
              number: card.number,
              total: run.queue.length,
            }
          : undefined}
        onchoose={choose}
        onresume={() => (phase = "cards")}
        onrestart={() => start(wanted)}
        {onback}
      />
    {/key}
  {/if}
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-5) var(--space-6);
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--space-3);
  }

  .crumb {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  h1 {
    margin: 0;
    font-family: var(--font-writing);
    font-size: var(--font-size-page-title);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-page-title);
  }
</style>
