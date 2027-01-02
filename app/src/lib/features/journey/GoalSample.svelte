<!-- Màn mẫu của hộp Mục tiêu viết (phiếu P-B72). Trong app hộp mở từ ⋯ tài liệu và thanh trạng thái; `?goals=0|1|2` chọn
     số mục tiêu ngày. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import GoalDialog from "./GoalDialog.svelte";
  import { simpleGoals, SUGGESTED_TARGET, type GoalChange } from "./goals";
  import { goalMessage, targetText } from "./labels";
  import { goalStore, TODAY } from "./sample";

  let { params }: FeatureViewProps = $props();

  let open = $state(false);
  const situation = $derived(viewState(params));
  const store = $derived(goalStore(params.get("goals") ?? "0"));
  const daily = $derived(simpleGoals(store.goals, store.story_id));
  const summary = $derived.by(() => {
    const story = store.story_title;
    if (daily.length === 0) return t("journey.sample.goal_none", { story });
    if (daily.length > 1)
      return t("journey.sample.goal_many", { story, count: daily.length });
    return t("journey.sample.goal", {
      story,
      target: daily[0] ? targetText(daily[0], daily[0].target) : "",
    });
  });

  let change: GoalChange | null = null;

  function closed(): void {
    open = false;
    if (change)
      showToast({
        message: goalMessage(change, TODAY),
        onundo: store.apply(change),
      });
    change = null;
  }
</script>

<div class="page">
  <ViewStateNotice state={situation} />
  <p>{summary}</p>
  <Button label={t("journey.goal.open")} onclick={() => (open = true)} />
</div>
{#if open}
  <GoalDialog
    goals={store.goals}
    story_id={store.story_id}
    story_title={store.story_title}
    today={TODAY}
    suggested={SUGGESTED_TARGET}
    readonly={situation === "read_only"}
    onlist={() => showToast({ message: t("journey.sample.opened") })}
    onsubmit={(next: GoalChange) => {
      change = next;
      return Promise.resolve(null);
    }}
    onclosed={closed}
  />
{/if}

<style>
  .page {
    padding: var(--space-6);
  }
</style>
