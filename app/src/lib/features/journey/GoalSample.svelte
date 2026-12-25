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
  import { dailyGoals, type GoalChange } from "./goals";
  import { dayLabel, formatNumber } from "./labels";
  import { goalStore, SUGGESTED_TARGET, TODAY } from "./sample";

  let { params }: FeatureViewProps = $props();

  let open = $state(false);
  const situation = $derived(viewState(params));
  const store = $derived(goalStore(params.get("goals") ?? "0"));
  const daily = $derived(dailyGoals(store.goals, store.story_id));
  const summary = $derived.by(() => {
    const story = store.story_title;
    if (daily.length === 0) return t("journey.sample.goal_none", { story });
    if (daily.length > 1)
      return t("journey.sample.goal_many", { story, count: daily.length });
    return t("journey.sample.goal", {
      story,
      count: formatNumber(daily[0]?.target ?? 0),
    });
  });

  function message({ kind, goal }: GoalChange): string {
    if (kind === "archive") return t("journey.goal.archived_done");
    if (kind === "create")
      return t("journey.goal.set_done", { count: formatNumber(goal.target) });
    return goal.scheduled
      ? t("journey.goal.scheduled_done", {
          count: formatNumber(goal.scheduled.target),
          day: dayLabel(goal.scheduled.start_day, TODAY),
        })
      : t("journey.goal.kept_done", { count: formatNumber(goal.target) });
  }

  function closed(change: GoalChange | null): void {
    open = false;
    if (change)
      showToast({ message: message(change), onundo: store.apply(change) });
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
    today={TODAY}
    suggested={SUGGESTED_TARGET}
    readonly={situation === "read_only"}
    onlist={() => showToast({ message: t("journey.sample.opened") })}
    onclosed={closed}
  />
{/if}

<style>
  .page {
    padding: var(--space-6);
  }
</style>
