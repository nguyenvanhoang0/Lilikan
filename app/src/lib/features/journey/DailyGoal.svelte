<script lang="ts">
  import { onMount, tick, untrack, type Snippet } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import { isAppError } from "../../bridge/gen/commands";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { OpId } from "../../types/gen/OpId";
  import type { ToastRequest } from "../../shell/toast";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import GoalDialog from "./GoalDialog.svelte";
  import { localDay, addDays } from "./journey";
  import { dayLabel, formatNumber, goalMessage, progressLabel } from "./labels";
  import {
    storyGoals,
    scheduleTarget,
    SUGGESTED_TARGET,
    type JourneyGoal,
    type GoalChange,
  } from "./goals";

  interface Props {
    story: StoryId;
    // Trang đã đọc xong Truyện; chưa thì nút đứng sẵn nhưng mờ (phiếu P-F78).
    ready: boolean;
    disabled: boolean;
    showUndo: (toast: ToastRequest) => void;
    onday: () => void;
    onoff: () => void;
    children: Snippet<[Snippet, Snippet]>;
  }
  let { story, ready, disabled, showUndo, onday, onoff, children }: Props =
    $props();
  const app = appCommands();
  let goals = $state.raw<readonly JourneyGoal[]>();
  let line = $state("");
  let failed = $state(false);
  let saving = $state(false);
  let opener = $state<HTMLSpanElement>();
  let alive = true;
  let today = $state(localDay(Date.now()));
  type Form = {
    goals: readonly JourneyGoal[];
    text?: string;
    error?: string;
    retry?: () => void;
  };
  let form = $state.raw<Form>();

  // Mỗi lượt đọc chụp một ngày duy nhất. Bỏ cả kết quả lẫn lỗi của lượt về trễ.
  let generation = 0;
  async function refresh() {
    if (!alive) return;
    const token = ++generation;
    const now = new Date();
    const day = localDay(now.getTime());
    today = day;
    try {
      const result = await app.jourGoalList({
        scope: story,
        today: day,
        include_archived: false,
      });
      if (token !== generation) return;
      const daily = storyGoals(result.goals, story);
      const progress =
        daily.length === 1
          ? await app.jourGoalProgressGet({
              goal_id: daily[0].goal_id,
              day,
              tz_offset_min: -now.getTimezoneOffset(),
            })
          : null;
      if (token !== generation) return;
      goals = daily;
      line = progress ? progressLabel(progress, day) : "";
      failed = false;
    } catch {
      if (token === generation) {
        failed = true;
        goals = undefined;
      }
    }
  }
  // Lượt đọc sau ghi có thể bị focus thay thế. Bỏ danh sách trước ghi ngay,
  // chỉ refresh đúng thế hệ mới được cấp lại dữ liệu cho nút mở hộp.
  async function reloadAfterWrite() {
    goals = undefined;
    await refresh();
    saving = false;
  }

  let timer: ReturnType<typeof globalThis.setTimeout>;
  function wake() {
    if (!ready) return;
    globalThis.clearTimeout(timer);
    const now = new Date();
    const next = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1);
    timer = globalThis.setTimeout(wake, next.getTime() - now.getTime());
    if (today !== localDay(now.getTime())) onday();
    void refresh();
  }
  // Trang đọc xong, kể cả đọc lại, thì mới đọc mục tiêu.
  $effect(() => {
    if (ready) untrack(wake);
  });
  onMount(() => {
    return () => {
      alive = false;
      generation++;
      globalThis.clearTimeout(timer);
    };
  });
  function closed(change: GoalChange | null, text: string, resending: boolean) {
    const snapshot = form;
    form = undefined;
    if (!snapshot) return;

    if (!change) {
      if (resending) snapshot.retry?.();
      else if (snapshot.retry) {
        // Đừng mở lượt tạo thứ hai trên danh sách trước lúc mất phản hồi.
        goals = undefined;
        void refresh();
      }
      return;
    }
    const { goal, kind } = change;
    const date = localDay(Date.now());
    const req = {
      op_id: kind === "create" ? (goal.goal_id as OpId) : newOpId(),
      today: date,
      goal_id: goal.goal_id,
    };
    const previous = snapshot.goals[0];
    const target = goal.scheduled?.target ?? goal.target;
    const send = async () => {
      if (saving || disabled || !alive) return;
      saving = true;
      try {
        if (kind === "create")
          await app.jourGoalCreate({
            op_id: req.op_id,
            start_day: date,
            scope: { story },
            measure: "words",
            period: "day",
            target,
            pin: true,
          });
        else if (kind === "archive") await app.jourGoalArchive(req);
        else
          await app.jourGoalTargetSet({ ...req, effective_day: null, target });
      } catch (e) {
        if (!alive) return;
        if (isAppError(e) && e.code === "module.off") onoff();
        // Gửi lại đúng cả ngày và số, kể cả sau nửa đêm. Lỗi dứt khoát kết thúc lượt này.
        const uncertain =
          !isAppError(e) || e.retry || e.code === "internal.bug";
        form = {
          goals: snapshot.goals,
          text,
          error: isAppError(e) ? t("loi." + e.code) : t("loi.internal.bug"),
          retry: uncertain ? () => void send() : undefined,
        };
        saving = false;
        return;
      }
      await reloadAfterWrite();
      // Hộp giữ số đã gõ nhưng chỉ tiêu hôm nay có thể đã đổi trong lúc mở.
      // Khi lượt đọc bị thay thế, dùng chỉ tiêu đã biết tại ngày gửi.
      const current = goals?.find((item) => item.goal_id === goal.goal_id);
      const confirmed: GoalChange =
        change.kind === "update"
          ? {
              kind: "update",
              goal:
                current && today === date
                  ? current
                  : scheduleTarget(
                      previous.scheduled &&
                        previous.scheduled.start_day <= date &&
                        previous.state === "active"
                        ? { ...previous, target: previous.scheduled.target }
                        : previous,
                      target,
                      addDays(date, 1),
                    ),
            }
          : change;
      if (alive)
        showUndo({
          message: goalMessage(confirmed, date),
          onundo: () => void undo(change, previous, date),
        });
    };
    void send();
  }
  // Nút «Hoàn tác» hay «Thử lại» vừa bấm đã biến mất, còn nút mở hộp vừa hết mờ (phiếu P-F49, ca 16).
  async function refocus() {
    await tick();
    if (globalThis.document.activeElement === globalThis.document.body)
      opener?.querySelector("button")?.focus();
  }
  async function undo(
    change: GoalChange,
    previous: JourneyGoal | undefined,
    date: string,
  ) {
    if (disabled || saving || !alive) return;
    saving = true;
    const req = {
      op_id: newOpId(),
      goal_id: change.goal.goal_id,
      today: localDay(Date.now()),
    };
    try {
      if (change.kind === "create") await app.jourGoalArchive(req);
      else if (change.kind === "archive") await app.jourGoalRestore(req);
      else if (previous) {
        const target = previous.scheduled?.target ?? previous.target;
        await app.jourGoalTargetSet({ ...req, target, effective_day: null });
        if (alive && req.today !== date)
          showUndo({
            message: t("journey.goal.undo_later", {
              count: formatNumber(target),
              day: dayLabel(addDays(req.today, 1), req.today),
            }),
          });
      }
    } catch (e) {
      if (isAppError(e) && e.code === "module.off") onoff();
      if (alive)
        showUndo({
          message: isAppError(e) ? t("loi." + e.code) : t("loi.internal.bug"),
        });
    } finally {
      await reloadAfterWrite();
      await refocus();
    }
  }
</script>

<svelte:window onfocus={wake} />
{#snippet goalButton()}
  <span class="opener" bind:this={opener}>
    <Button
      label={t("journey.goal.open")}
      disabled={disabled || saving || !ready || !goals}
      onclick={() => {
        if (goals) form = { goals };
      }}
    />
  </span>
{/snippet}
{#snippet goalLine()}
  {#if failed}
    <div role="alert">
      {t("journey.goal.error")}
      <Button
        label={t("journey.retry")}
        onclick={() => void refresh().then(refocus)}
      />
    </div>
  {:else if line}<p>{line}</p>{/if}
{/snippet}
{@render children(goalButton, goalLine)}
{#if form}
  <GoalDialog
    goals={form.goals}
    story_id={story}
    {today}
    suggested={SUGGESTED_TARGET}
    onclosed={closed}
    initial={form.text}
    error={form.error}
    readonly={disabled}
    retry={!!form.retry}
  />
{/if}

<style>
  /* Chỉ để tìm lại nút khi trả tiêu điểm. */
  .opener {
    display: contents;
  }

  p,
  div {
    margin: 0 0 var(--space-3);
  }
</style>
