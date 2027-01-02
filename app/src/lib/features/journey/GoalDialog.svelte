<!-- Hộp «Mục tiêu viết» (phiếu P-B72; A26 `.dlg2`, A1.2 #118): một ô số cho cả Truyện, chọn sẵn tiếng mỗi ngày, đổi được
     sang phút, sang tuần; tạm dừng và tiếp tục ngay trong hộp (P-F51, ca 7).
     Nơi dùng gắn hộp khi mở, gỡ ở `onclosed`. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import { dialogClosed } from "./dialog-closed";
  import {
    parseTarget,
    scheduleTarget,
    simpleGoals,
    SIMPLE_MEASURES,
    SIMPLE_PERIODS,
    type GoalChange,
    type GoalDraft,
    type JourneyGoal,
    type SimpleGoal,
    type SimpleMeasure,
    type SimplePeriod,
  } from "./goals";
  import { applyText, firstApplyDay, type GoalDays } from "./goal-target";
  import { localDay, nextPeriodStart } from "./journey";
  import {
    activeTimeText,
    dayLabel,
    firstWeekText,
    formatNumber,
    targetText,
  } from "./labels";

  interface Props {
    // Mọi mục tiêu đọc được; hộp tự chọn mục tiêu của Truyện.
    goals: readonly JourneyGoal[];
    story_id: string;
    story_title: string;
    today: string;
    // Kỳ đang chạy của mục tiêu, để nói trước kết quả khi đổi ngay trong kỳ.
    days?: GoalDays;
    // Số tiếng mỗi ngày điền sẵn khi chưa có mục tiêu.
    suggested: number;
    readonly?: boolean;
    // «Mở Hành trình viết › Mục tiêu».
    onlist?: () => void;
    // Hộp đã đóng hẳn; `null` khi không có gì phải ghi.
    retry?: boolean;
    // Điều đã nhập ở lượt ghi lỗi trước.
    initial?: GoalDraft;
    error?: string;
    onclosed: (
      change: GoalChange | null,
      draft: GoalDraft,
      resending: boolean,
    ) => void;
  }

  let {
    goals,
    story_id,
    story_title,
    today,
    days = [],
    suggested,
    readonly = false,
    initial,
    error,
    retry,
    onlist,
    onclosed,
  }: Props = $props();

  // Hộp gắn lại mỗi lần mở, nên chỉ đọc mục tiêu một lần.
  const daily = untrack(() => simpleGoals(goals, story_id));
  const goal = daily.length === 1 ? daily[0] : undefined;
  const scheduled = goal?.scheduled ?? null;

  let open = $state(true);
  // Số đang có, hoặc số gợi ý. Hộp mở lại sau lượt ghi lỗi thì `initial` là chữ chưa lưu.
  const saved = scheduled?.target ?? goal?.target;
  const START = {
    measure: goal?.measure ?? "words",
    period: goal?.period_kind ?? "day",
  } as const;
  let measure = $state<SimpleMeasure>(
    untrack(() => initial?.measure ?? START.measure),
  );
  let period = $state<SimplePeriod>(
    untrack(() => initial?.period ?? START.period),
  );
  // Đặt trong chính hôm nay thì thường là sửa số vừa gõ nhầm (MD-425). Đang có lần hẹn thì ô số là số đã hẹn cho kỳ sau.
  const START_NOW = untrack(
    () =>
      goal !== undefined &&
      !scheduled &&
      localDay(goal.created_utc_ms) === today,
  );
  let now = $state(untrack(() => initial?.now ?? START_NOW));
  const same = $derived(
    goal !== undefined &&
      measure === goal.measure &&
      period === goal.period_kind,
  );
  // Số điền sẵn theo lựa chọn đang có. Chỉ tiếng mỗi ngày có số gợi ý; cách khác để trống cho tác giả gõ.
  const current = $derived(
    same && saved !== undefined
      ? formatNumber(saved)
      : measure === "words" && period === "day"
        ? formatNumber(suggested)
        : "",
  );
  let value = $state(untrack(() => initial?.text ?? current));
  let failure = $state(untrack(() => error));
  let invalid = $state(false);
  let field = $state<HTMLDivElement>();
  let change: GoalChange | null = null;
  let toList = false;
  let resending = false;

  askAboutForm({
    open: () => open && !readonly,
    dirty: () =>
      measure !== START.measure ||
      period !== START.period ||
      update !== null ||
      retyped(value, current),
    discard: () => (open = false),
  });

  const hint = $derived(
    goal && same && scheduled
      ? t(
          period === "week"
            ? "journey.goal.scheduled_week"
            : "journey.goal.scheduled",
          {
            current: formatNumber(goal.target),
            next: formatNumber(scheduled.target),
            day: dayLabel(scheduled.start_day, today),
          },
        )
      : undefined,
  );

  // Mục tiêu tuần mới đặt giữa tuần: nói trước chỉ tiêu của tuần này (MD-347). Số chưa hợp lệ thì chưa nói.
  const firstWeek = $derived.by(() => {
    const target = parseTarget(value);
    return period === "week" && !same && target !== null
      ? firstWeekText(measure, target, today)
      : null;
  });

  // Điều «Lưu» sẽ đổi ở mục tiêu đang có; `null` khi không đổi gì.
  const update = $derived.by(
    (): Extract<GoalChange, { kind: "update" }> | null => {
      const target = parseTarget(value);
      if (!goal || !same || target === null) return null;
      // Đúng số đang áp mà còn lần hẹn thì chỉ là bỏ lần hẹn.
      const keeps = target === goal.target;
      if (now ? keeps && !scheduled : target === saved) return null;
      if (!now || keeps)
        return {
          kind: "update",
          goal: scheduleTarget(goal, target, nextPeriodStart(period, today)),
          applied_day: null,
        };
      return {
        kind: "update",
        // Đang tạm dừng thì số mới chờ tới lúc tiếp tục.
        goal:
          goal.state === "paused"
            ? scheduleTarget(goal, target, today)
            : { ...goal, target, scheduled: null },
        applied_day: firstApplyDay(period, days, today),
      };
    },
  );
  const applied = $derived.by(() => {
    const target = parseTarget(value);
    return update && goal && target !== null
      ? applyText(goal, target, now, days, today)
      : null;
  });

  // Số điền sẵn được bôi chọn khi mở, để gõ là thay chứ không nối vào (HD-417). Mở lại sau lỗi thì giữ con trỏ.
  onMount(() => {
    if (initial !== undefined) return;
    void tick().then(() => field?.querySelector("input")?.select());
  });

  // Chưa gõ gì thì số điền sẵn đi theo lựa chọn; đã gõ thì giữ.
  function choose(next: { measure?: SimpleMeasure; period?: SimplePeriod }) {
    const untouched = value === current;
    measure = next.measure ?? measure;
    period = next.period ?? period;
    if (untouched) value = current;
    invalid = false;
    failure = undefined;
  }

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
    if (!goal || !same) {
      const created: SimpleGoal = {
        goal_id: globalThis.crypto.randomUUID(),
        measure,
        scope_kind: "story",
        scope_id: story_id,
        period_kind: period,
        state: "active",
        target,
        scheduled: null,
        pinned: goal?.pinned ?? true,
        created_utc_ms: Date.now(),
      };
      change = goal
        ? { kind: "replace", goal: created, previous: goal }
        : { kind: "create", goal: created };
    } else change = update;
    open = false;
  }

  function remove(): void {
    if (!goal || readonly) return;
    change = { kind: "archive", goal: { ...goal, state: "archived" } };
    open = false;
  }

  function setPaused(paused: boolean): void {
    if (!goal || readonly) return;
    change = {
      kind: paused ? "pause" : "resume",
      goal: { ...goal, state: paused ? "paused" : "active" },
    };
    open = false;
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    submit();
  }

  function closed(): void {
    onclosed(change, { text: value, measure, period, now }, resending);
    if (toList) onlist?.();
  }
</script>

<div use:dialogClosed={closed}>
  <Dialog bind:open title={t("journey.goal.title")} size="medium">
    <p class="story">{story_title || t("library.story.untitled")}</p>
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
      {#if goal?.state === "paused"}
        <p role="status">{t("journey.goal.paused")}</p>
      {/if}
      <fieldset class="choices" disabled={readonly || !!retry}>
        <SegmentedControl
          label={t("journey.goal.measure")}
          options={SIMPLE_MEASURES.map((id) => ({
            value: id,
            label: t(`journey.goal.measure.${id}`),
          }))}
          value={measure}
          onchange={(next: SimpleMeasure) => choose({ measure: next })}
        />
        <SegmentedControl
          label={t("journey.goal.period")}
          options={SIMPLE_PERIODS.map((id) => ({
            value: id,
            label: t(`journey.goal.period.${id}`),
          }))}
          value={period}
          onchange={(next: SimplePeriod) => choose({ period: next })}
        />
      </fieldset>
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="field" bind:this={field} {onkeydown}>
        <TextField
          label={t("journey.goal.label", {
            unit: t(`journey.goal.unit.${measure}`),
            period: t(`journey.goal.each.${period}`),
          })}
          bind:value
          {hint}
          error={invalid
            ? t("journey.goal.invalid", {
                unit: t(`journey.goal.unit.${measure}`),
              })
            : failure}
          disabled={readonly || !!retry}
          oninput={() => {
            invalid = false;
            failure = undefined;
          }}
        />
      </div>
      {#if goal && same}
        <fieldset class="choices" disabled={readonly || !!retry}>
          <div class="apply">
            <span aria-hidden="true">{t("journey.goal.apply")}</span>
            <SegmentedControl
              label={t("journey.goal.apply")}
              options={[
                { value: "now", label: t(`journey.goal.this.${period}`) },
                {
                  value: "next",
                  label: t(`journey.goal.apply_from.${period}`),
                },
              ]}
              value={now ? "now" : "next"}
              onchange={(next: "now" | "next") => (now = next === "now")}
            />
          </div>
        </fieldset>
        {#if applied}<p role="status">{applied}</p>{/if}
      {/if}
      {#if firstWeek}<p role="status">{firstWeek}</p>{/if}
      {#if measure === "minutes"}<p>{activeTimeText()}</p>{/if}
      <p>{t("journey.goal.typed_only")}</p>
      <p>{t(onlist ? "journey.goal.note" : "journey.goal.live_note")}</p>
      {#if goal && !same}
        <p role="status">
          {t("journey.goal.replace", { old: targetText(goal, goal.target) })}
        </p>
      {/if}
      {#if measure === "minutes"}<p>{t("journey.goal.open_session")}</p>{/if}
      <div class="actions">
        {#if goal}
          <Button
            label={t("journey.goal.remove")}
            disabled={readonly || !!retry}
            onclick={remove}
          />
          <Button
            label={t(
              goal.state === "paused"
                ? "journey.goal.resume"
                : "journey.goal.pause",
            )}
            disabled={readonly || !!retry}
            onclick={() => setPaused(goal.state !== "paused")}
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

  .story {
    color: var(--color-text);
    font-size: var(--font-size-body);
    overflow-wrap: anywhere;
  }

  .apply {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    min-inline-size: 0;
    margin: 0 0 var(--space-3);
    padding: 0;
    border: 0;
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
