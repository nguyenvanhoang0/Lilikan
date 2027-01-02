<script lang="ts">
  import { onMount, tick, untrack, type Snippet } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import { isAppError } from "../../bridge/gen/commands";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { OpId } from "../../types/gen/OpId";
  import type { ToastRequest } from "../../shell/toast";
  import { t } from "../../i18n/translate";
  import { answered, mayBeWritten } from "../../workspace/idea-writes";
  import Button from "../../ui/basic/Button.svelte";
  import GoalDialog from "./GoalDialog.svelte";
  import { localDay, nextPeriodStart } from "./journey";
  import { dayLabel, formatNumber, goalLineText, goalMessage } from "./labels";
  import {
    goalAnswered,
    goalAsked,
    goalOnStatusBar,
  } from "./goal-request.svelte";
  import {
    storyGoals,
    scheduleTarget,
    SUGGESTED_TARGET,
    type GoalChange,
    type SimpleGoal,
  } from "./goals";
  import { sendTargetNow, targetNow, type GoalDays } from "./goal-target";
  import { writeProblem, type WriteProblem } from "./write-problem";

  interface Props {
    story: StoryId;
    // Tên Truyện ở dòng đầu hộp; trống khi chưa đặt tên.
    title: string;
    // Trang đã đọc xong Truyện; chưa thì nút đứng sẵn nhưng mờ (phiếu P-F78).
    ready: boolean;
    disabled: boolean;
    // Vì sao nút mờ: tính năng tắt hoặc kho chỉ đọc.
    reason?: string;
    showUndo: (toast: ToastRequest) => void;
    onday: () => void;
    onoff: () => void;
    children: Snippet<[Snippet, Snippet]>;
  }
  let {
    story,
    title,
    ready,
    disabled,
    reason,
    showUndo,
    onday,
    onoff,
    children,
  }: Props = $props();
  const app = appCommands();
  let goals = $state.raw<readonly SimpleGoal[]>();
  // Các ngày trong kỳ của mục tiêu duy nhất, để biết số mới áp được từ ngày nào.
  let days = $state.raw<GoalDays>([]);
  let line = $state("");
  let failed = $state(false);
  let saving = $state(false);
  let opener = $state<HTMLSpanElement>();
  let alive = true;
  let today = $state(localDay(Date.now()));
  // Mục tiêu lúc mở hộp.
  let form = $state.raw<readonly SimpleGoal[]>();
  // Lượt ghi của hộp đang mở. Gửi lại đúng cả ngày và số, kể cả sau nửa đêm.
  interface Attempt {
    readonly change: GoalChange;
    readonly previous: SimpleGoal | undefined;
    readonly date: string;
    // Mục tiêu mới đã chắc chắn vào kho.
    created: boolean;
    // Ngày số mới thật sự áp khi đổi ngay trong kỳ.
    applied_day: string | null;
    readonly send: () => Promise<void>;
  }
  let attempt: Attempt | null = null;
  // Việc báo khi hộp đã đóng sau một lượt ghi xong.
  let announce: (() => Promise<void>) | null = null;

  // Mỗi lượt đọc chụp một ngày duy nhất. Bỏ cả kết quả lẫn lỗi của lượt về trễ.
  let generation = 0;
  export async function refresh() {
    if (!alive) return;
    const token = ++generation;
    const now = new Date();
    const day = localDay(now.getTime());
    today = day;
    try {
      const result = await answered(
        app.jourGoalList({
          scope: story,
          today: day,
          include_archived: false,
        }),
      );
      if (token !== generation) return;
      const daily = storyGoals(result.goals, story);
      const progress =
        daily.length === 1
          ? await answered(
              app.jourGoalProgressGet({
                goal_id: daily[0].goal_id,
                day,
                tz_offset_min: -now.getTimezoneOffset(),
              }),
            )
          : null;
      if (token !== generation) return;
      goals = daily;
      days = progress?.days ?? [];
      line = progress ? goalLineText(daily[0], progress, day) : "";
      failed = false;
    } catch {
      if (token === generation) {
        failed = true;
        goals = undefined;
        // Yêu cầu mở hộp hết hiệu lực, để hộp không tự bật ở lượt đọc sau.
        goalAnswered({ story });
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
  // Lối vào thẳng hộp (HD-418). Nút mờ thì không mở hộp; lý do đã đứng ở nút.
  $effect(() => {
    if (!goalAsked({ story }) || !ready || !goals || saving || form) return;
    goalAnswered({ story });
    if (!disabled) form = goals;
  });
  // Trang đọc xong, kể cả đọc lại, thì mới đọc mục tiêu.
  $effect(() => {
    if (ready) untrack(wake);
  });
  onMount(() => {
    const own = story;
    return () => {
      alive = false;
      generation++;
      // Tab đóng trước khi hộp mở thì yêu cầu hết hiệu lực, không đợi lần mở sau.
      goalAnswered({ story: own });
      globalThis.clearTimeout(timer);
    };
  });
  async function submit(change: GoalChange): Promise<WriteProblem | null> {
    if (attempt?.change !== change) attempt = start(change);
    const turn = attempt;
    saving = true;
    try {
      await turn.send();
    } catch (e) {
      if (isAppError(e) && e.code === "module.off") onoff();
      const problem = writeProblem(e);
      if (problem.pending) return problem;
      // Lỗi dứt khoát kết thúc lượt này.
      attempt = null;
      saving = false;
      // Mục tiêu mới đã vào kho mà mục tiêu cũ không bỏ được: bỏ mục tiêu mới rồi mới báo. Bỏ cũng lỗi thì hộp đóng,
      // thông báo của lượt bỏ có «Thử lại».
      if (turn.created && !(await takeBack(turn))) return null;
      return problem;
    } finally {
      saving = false;
    }
    attempt = null;
    announce = () => report(turn);
    return null;
  }

  function start(change: GoalChange): Attempt {
    const { goal } = change;
    const date = localDay(Date.now());
    const req = {
      op_id: newOpId(),
      today: date,
      goal_id: goal.goal_id,
    };
    const target = goal.scheduled?.target ?? goal.target;
    const previous = form?.[0];
    const moved =
      change.kind === "update" && change.applied_day !== null && previous
        ? targetNow(previous, target, days, date)
        : null;
    const send = async () => {
      if (change.kind === "create" || change.kind === "replace") {
        // `op_id` là ID mục tiêu: gửi lại sau khi mất phản hồi không thành mục tiêu thứ hai.
        await answered(
          app.jourGoalCreate({
            op_id: goal.goal_id as OpId,
            start_day: date,
            scope: { story },
            measure: goal.measure,
            period: goal.period_kind,
            target,
            pin: goal.pinned,
          }),
        );
        turn.created = true;
        if (change.kind === "replace")
          await answered(
            app.jourGoalArchive({ ...req, goal_id: change.previous.goal_id }),
          );
      } else if (change.kind === "pause" || change.kind === "resume")
        await answered(
          app.jourGoalPausedSet({ ...req, paused: change.kind === "pause" }),
        );
      else if (change.kind === "archive")
        await answered(app.jourGoalArchive(req));
      else if (moved) turn.applied_day = await sendTargetNow(app, moved);
      else
        await answered(
          app.jourGoalTargetSet({ ...req, effective_day: null, target }),
        );
    };
    const turn: Attempt = {
      change,
      previous,
      date,
      created: false,
      applied_day: null,
      send,
    };
    return turn;
  }

  function closed() {
    form = undefined;
    const run = announce;
    const dropped = attempt;
    announce = null;
    attempt = null;
    if (run) void run();
    // Bỏ cuộc giữa lúc đổi cách đo hay kỳ: về đúng mục tiêu cũ.
    else if (dropped?.change.kind === "replace") void takeBack(dropped);
    else if (dropped) {
      // Đừng mở lượt tạo thứ hai trên danh sách trước lúc mất phản hồi.
      goals = undefined;
      void refresh();
    }
  }

  async function report({ change, previous, date, applied_day }: Attempt) {
    const { goal } = change;
    saving = true;
    await reloadAfterWrite();
    // Hộp giữ số đã gõ nhưng chỉ tiêu hôm nay có thể đã đổi trong lúc mở.
    // Khi lượt đọc bị thay thế, dùng chỉ tiêu đã biết tại ngày gửi.
    const current = goals?.find((item) => item.goal_id === goal.goal_id);
    const confirmed: GoalChange =
      change.kind !== "update" || !previous
        ? change
        : applied_day !== null
          ? { ...change, applied_day }
          : {
              kind: "update",
              applied_day: null,
              goal:
                current && today === date
                  ? current
                  : scheduleTarget(
                      reached(previous, date),
                      goal.scheduled?.target ?? goal.target,
                      nextPeriodStart(previous.period_kind, date),
                    ),
            };
    if (alive)
      showUndo({
        message: goalMessage(confirmed, date),
        onundo: () => void undo(confirmed, previous, date),
        ...showWhileWriting(change.kind),
      });
  }
  // Lần hẹn đã tới ngày thì là số đang áp, như lõi.
  const reached = (goal: SimpleGoal, date: string): SimpleGoal =>
    goal.scheduled &&
    goal.scheduled.start_day <= date &&
    goal.state === "active"
      ? { ...goal, target: goal.scheduled.target, scheduled: null }
      : goal;
  // Nút «Hoàn tác» hay «Thử lại» vừa bấm đã biến mất, còn nút mở hộp vừa hết mờ (phiếu P-F49, ca 16).
  async function refocus() {
    await tick();
    if (globalThis.document.activeElement === globalThis.document.body)
      opener?.querySelector("button")?.focus();
  }
  // Đặt xong mà thanh trạng thái chưa bật mục này thì thông báo có lối bật (P-F51, ca 6).
  function showWhileWriting(kind: GoalChange["kind"]) {
    const bar = goalOnStatusBar();
    if ((kind !== "create" && kind !== "replace") || !bar || bar.shown())
      return {};
    return { onview: () => bar.show(), viewLabel: t("journey.goal.show") };
  }
  // Không để hai mục tiêu cùng đứng: hộp này chỉ sửa được một. Tính năng vừa tắt thì không ghi được nữa, chỉ đọc lại.
  // Trả về `false` khi chưa bỏ được mục tiêu mới.
  async function takeBack({
    change,
    previous,
    date,
  }: Attempt): Promise<boolean> {
    goals = undefined;
    if (!disabled) return undo(change, previous, date);
    await refresh();
    return true;
  }
  async function undo(
    change: GoalChange,
    previous: SimpleGoal | undefined,
    date: string,
  ): Promise<boolean> {
    // Mọi lượt gửi lại dùng đúng các yêu cầu này, kể cả sau nửa đêm.
    const req = {
      op_id: newOpId(),
      goal_id: change.goal.goal_id,
      today: localDay(Date.now()),
    };
    const dropNew = { ...req, op_id: newOpId() };
    let lost = false;
    const send = async (): Promise<boolean> => {
      if (disabled || saving || !alive) return false;
      saving = true;
      try {
        await revert(change, previous, req, dropNew, date);
      } catch (e) {
        if (isAppError(e) && e.code === "module.off") onoff();
        const text = isAppError(e) ? t("loi." + e.code) : t("loi.internal.bug");
        if (mayBeWritten(e, lost)) {
          lost = true;
          // Chưa biết lượt này đã vào kho chưa: không chờ lượt đọc lại, để «Thử lại» bấm được ngay.
          goals = undefined;
          saving = false;
          if (alive)
            showUndo({
              message: text,
              onview: () => void send(),
              viewLabel: t("journey.retry"),
            });
          void refresh().then(refocus);
          return false;
        }
        if (alive) showUndo({ message: text });
        await reloadAfterWrite();
        await refocus();
        return false;
      }
      if (change.kind === "update" && change.applied_day === null && previous)
        sayLaterTarget(previous, req.today, date);
      await reloadAfterWrite();
      await refocus();
      return true;
    };
    return send();
  }
  async function revert(
    change: GoalChange,
    previous: SimpleGoal | undefined,
    req: { op_id: OpId; goal_id: string; today: string },
    dropNew: typeof req,
    date: string,
  ) {
    if (change.kind === "create") await answered(app.jourGoalArchive(req));
    else if (change.kind === "archive")
      await answered(app.jourGoalRestore(req));
    else if (change.kind === "pause" || change.kind === "resume")
      await answered(
        app.jourGoalPausedSet({ ...req, paused: change.kind === "resume" }),
      );
    else if (change.kind === "replace") {
      // Lấy lại mục tiêu cũ trước: hỏng giữa chừng thì còn cả hai, không mất cái nào.
      await answered(
        app.jourGoalRestore({ ...req, goal_id: change.previous.goal_id }),
      );
      try {
        await answered(app.jourGoalArchive(dropNew));
      } catch (e) {
        // Lượt đặt mất phản hồi có thể chưa từng vào kho: không có gì để bỏ.
        if (!isAppError(e) || e.code !== "notfound.object") throw e;
      }
    } else if (
      previous &&
      change.kind === "update" &&
      change.applied_day !== null
    ) {
      // Đổi ngay trong kỳ thì số cũ về đúng từ ngày đã đổi, rồi tới lần hẹn bị thay.
      const { target, scheduled } = reached(previous, date);
      await answered(
        app.jourGoalTargetSet({
          ...req,
          target,
          effective_day: change.applied_day,
        }),
      );
      if (scheduled)
        await answered(
          app.jourGoalTargetSet({
            ...dropNew,
            target: scheduled.target,
            effective_day: scheduled.start_day,
          }),
        );
    } else if (previous) {
      const target = previous.scheduled?.target ?? previous.target;
      await answered(
        app.jourGoalTargetSet({ ...req, target, effective_day: null }),
      );
    }
  }
  // Hoàn tác sang kỳ khác thì số cũ chỉ áp từ kỳ kế tiếp, nên nói rõ ngày.
  function sayLaterTarget(previous: SimpleGoal, today: string, date: string) {
    const { measure, period_kind: period } = previous;
    const next = nextPeriodStart(period, today);
    if (!alive || next === nextPeriodStart(period, date)) return;
    showUndo({
      message: t(
        period === "week"
          ? "journey.goal.undo_later_week"
          : "journey.goal.undo_later",
        {
          count: formatNumber(previous.scheduled?.target ?? previous.target),
          unit: t(`journey.goal.unit.${measure}`),
          day: dayLabel(next, today),
        },
      ),
    });
  }
</script>

<svelte:window onfocus={wake} />
{#snippet goalButton()}
  <!-- Lỗi đọc đứng cạnh nút ở mọi mục, không chỉ ở mục Phiên (HD-419). -->
  {#if failed && ready}
    <div class="failed" role="alert">
      <span>{t("journey.goal.error")}</span>
      <Button
        label={t("journey.retry")}
        onclick={() => void refresh().then(refocus)}
      />
    </div>
  {/if}
  <span
    bind:this={opener}
    title={reason ?? (failed ? t("journey.goal.error") : undefined)}
  >
    <Button
      label={t("journey.goal.open")}
      disabled={disabled || saving || !ready || !goals}
      onclick={() => {
        form = goals;
      }}
    />
  </span>
{/snippet}
{#snippet goalLine()}
  {#if line && !failed}<p>{line}</p>{/if}
{/snippet}
{@render children(goalButton, goalLine)}
{#if form}
  <GoalDialog
    goals={form}
    story_id={story}
    story_title={title}
    {today}
    {days}
    suggested={SUGGESTED_TARGET}
    readonly={disabled}
    onsubmit={submit}
    onclosed={closed}
  />
{/if}

<style>
  p {
    margin: 0 0 var(--space-3);
  }

  .failed {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
</style>
