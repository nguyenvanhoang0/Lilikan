<!-- Hộp «Mục tiêu viết» ở mức Cơ bản (phiếu P-B72; A26 `.dlg2`, A1.2 #118): một ô «Số tiếng mỗi ngày» cho cả Truyện.
     Nơi dùng gắn hộp khi mở, gỡ ở `onclosed`. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import { dialogClosed } from "./dialog-closed";
  import {
    dailyGoals,
    parseTarget,
    scheduleTarget,
    type GoalChange,
    type JourneyGoal,
  } from "./goals";
  import { addDays } from "./journey";
  import { dayLabel, formatNumber } from "./labels";

  interface Props {
    // Mọi mục tiêu đọc được; hộp tự chọn mục tiêu ngày của Truyện.
    goals: readonly JourneyGoal[];
    story_id: string;
    today: string;
    // Số điền sẵn khi chưa có mục tiêu ngày.
    suggested: number;
    readonly?: boolean;
    // «Mở Hành trình viết › Mục tiêu».
    onlist?: () => void;
    // Hộp đã đóng hẳn; `null` khi không có gì phải ghi.
    retry?: boolean;
    initial?: string;
    error?: string;
    onclosed: (
      change: GoalChange | null,
      text: string,
      resending: boolean,
    ) => void;
  }

  let {
    goals,
    story_id,
    today,
    suggested,
    readonly = false,
    initial,
    error,
    retry,
    onlist,
    onclosed,
  }: Props = $props();

  // Hộp gắn lại mỗi lần mở, nên chỉ đọc mục tiêu một lần.
  const daily = untrack(() => dailyGoals(goals, story_id));
  const goal = daily.length === 1 ? daily[0] : undefined;
  const scheduled = goal?.scheduled ?? null;

  let open = $state(true);
  // Số đang có, hoặc số gợi ý. Hộp mở lại sau lượt ghi lỗi thì `initial` là chữ chưa lưu.
  const current = untrack(() =>
    formatNumber(scheduled?.target ?? goal?.target ?? suggested),
  );
  let value = $state(untrack(() => initial ?? current));
  let failure = $state(untrack(() => error));
  let invalid = $state(false);
  let field = $state<HTMLDivElement>();
  let change: GoalChange | null = null;
  let toList = false;
  let resending = false;

  askAboutForm({
    open: () => open && !readonly,
    dirty: () => retyped(value, current),
    discard: () => (open = false),
  });

  const hint = $derived(
    goal && scheduled
      ? t("journey.goal.scheduled", {
          current: formatNumber(goal.target),
          next: formatNumber(scheduled.target),
          day: dayLabel(scheduled.start_day, today),
        })
      : undefined,
  );

  // Số điền sẵn được bôi chọn khi mở, để gõ là thay chứ không nối vào (HD-417). Mở lại sau lỗi thì giữ con trỏ.
  onMount(() => {
    if (initial !== undefined) return;
    void tick().then(() => field?.querySelector("input")?.select());
  });

  function submit(): void {
    if (!open || readonly) return;
    if (retry) {
      resending = true;
      open = false;
      return;
    }
    const target = parseTarget(value);
    if (target === null) {
      invalid = true;
      void tick().then(() => field?.querySelector("input")?.focus());
      return;
    }
    if (!goal)
      change = {
        kind: "create",
        goal: {
          goal_id: globalThis.crypto.randomUUID(),
          measure: "words",
          scope_kind: "story",
          scope_id: story_id,
          period_kind: "day",
          state: "active",
          target,
          scheduled: null,
          pinned: true,
        },
      };
    else if (target !== (scheduled?.target ?? goal.target))
      change = {
        kind: "update",
        goal: scheduleTarget(goal, target, addDays(today, 1)),
      };
    open = false;
  }

  function remove(): void {
    if (!goal || readonly) return;
    change = { kind: "archive", goal: { ...goal, state: "archived" } };
    open = false;
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    submit();
  }

  function closed(): void {
    onclosed(change, value, resending);
    if (toList) onlist?.();
  }
</script>

<div use:dialogClosed={closed}>
  <Dialog bind:open title={t("journey.goal.title")} size="medium">
    <p>{t("journey.goal.crumb")}</p>
    {#if daily.length > 1 && !onlist}
      <p>{t("journey.goal.many", { count: daily.length })}</p>
    {:else if daily.length > 1}
      <Button
        label={t("journey.goal.open_list")}
        variant="primary"
        onclick={() => {
          toList = true;
          open = false;
        }}
      />
    {:else}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="field" bind:this={field} {onkeydown}>
        <TextField
          label={t("journey.goal.label")}
          bind:value
          {hint}
          error={invalid ? t("journey.goal.invalid") : failure}
          disabled={readonly || !!retry}
          oninput={() => {
            invalid = false;
            failure = undefined;
          }}
        />
      </div>
      <p>{t(onlist ? "journey.goal.note" : "journey.goal.live_note")}</p>
      <div class="actions">
        {#if goal}
          <Button
            label={t("journey.goal.remove")}
            disabled={readonly || !!retry}
            onclick={remove}
          />
        {/if}
        <span class="space"></span>
        <Button label={t("journey.cancel")} onclick={() => (open = false)} />
        <Button
          label={t(retry ? "journey.retry" : "journey.goal.save")}
          variant="primary"
          disabled={readonly}
          onclick={submit}
        />
      </div>
    {/if}
  </Dialog>
</div>

<style>
  p {
    margin: 0 0 var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .field {
    margin-block-end: var(--space-3);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .space {
    flex: 1;
  }
</style>
