<!-- Hộp «Mục tiêu viết» ở mức Cơ bản (phiếu P-B72; A26 `.dlg2`, A1.2 #118): một ô «Số tiếng mỗi ngày» cho cả Truyện.
     Nơi dùng gắn hộp khi mở, gỡ ở `onclosed`. Hộp ở lại tới khi ghi xong; lỗi hiện dưới ô (phiếu P-F95, ca 1). -->
<script lang="ts">
  import { tick, untrack } from "svelte";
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
  import type { WriteProblem } from "./write-problem";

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
    // Ghi thay đổi; `null` là đã ghi xong, hộp đóng. Gọi lại với đúng thay đổi cũ là gửi lại lượt đó.
    onsubmit: (change: GoalChange) => Promise<WriteProblem | null>;
    // Hộp đã đóng hẳn.
    onclosed: () => void;
  }

  let {
    goals,
    story_id,
    today,
    suggested,
    readonly = false,
    onlist,
    onsubmit,
    onclosed,
  }: Props = $props();

  // Hộp gắn lại mỗi lần mở, nên chỉ đọc mục tiêu một lần.
  const daily = untrack(() => dailyGoals(goals, story_id));
  const goal = daily.length === 1 ? daily[0] : undefined;
  const scheduled = goal?.scheduled ?? null;

  let open = $state(true);
  // Số đang có, hoặc số gợi ý.
  const current = untrack(() =>
    formatNumber(scheduled?.target ?? goal?.target ?? suggested),
  );
  let value = $state(current);
  let problem = $state.raw<WriteProblem | null>(null);
  let sending = $state(false);
  // Chưa rõ lượt trước đã vào kho chưa: giữ nguyên điều đã gửi tới khi thử lại hay bỏ.
  const retry = $derived(problem?.pending === true);
  let invalid = $state(false);
  let form = $state<HTMLDivElement>();
  let sent: GoalChange | null = null;
  let toList = false;

  askAboutForm({
    open: () => open && !readonly,
    dirty: () => retyped(value, current),
    sending: () => sending,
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

  async function send(change: GoalChange): Promise<void> {
    if (sending) return;
    sent = change;
    sending = true;
    problem = await onsubmit(change);
    sending = false;
    if (!problem) {
      open = false;
      return;
    }
    // Ô đang gõ hay nút vừa bấm đã khóa thì nơi kế tiếp là «Thử lại».
    await tick();
    if (form?.ownerDocument.activeElement?.matches("body, :disabled"))
      form.querySelector<HTMLElement>("[data-submit] button")?.focus();
  }

  function submit(): void {
    if (!open || readonly || sending) return;
    if (retry && sent) return void send(sent);
    const target = parseTarget(value);
    if (target === null) {
      invalid = true;
      void tick().then(() => form?.querySelector("input")?.focus());
      return;
    }
    if (!goal)
      void send({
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
      });
    else if (target !== (scheduled?.target ?? goal.target))
      void send({
        kind: "update",
        goal: scheduleTarget(goal, target, addDays(today, 1)),
      });
    else open = false;
  }

  function remove(): void {
    if (!goal || readonly) return;
    void send({ kind: "archive", goal: { ...goal, state: "archived" } });
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    submit();
  }

  function closed(): void {
    onclosed();
    if (toList) onlist?.();
  }
</script>

<div bind:this={form} use:dialogClosed={closed}>
  <Dialog
    bind:open
    title={t("journey.goal.title")}
    size="medium"
    busy={sending}
  >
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
      <div class="field" {onkeydown}>
        <TextField
          label={t("journey.goal.label")}
          bind:value
          {hint}
          error={invalid ? t("journey.goal.invalid") : problem?.message}
          disabled={readonly || retry}
          oninput={() => {
            invalid = false;
            problem = null;
          }}
        />
      </div>
      <p>{t(onlist ? "journey.goal.note" : "journey.goal.live_note")}</p>
      <div class="actions">
        {#if goal}
          <Button
            label={t("journey.goal.remove")}
            disabled={readonly || retry || sending}
            onclick={remove}
          />
        {/if}
        <span class="space"></span>
        <Button
          label={t("journey.cancel")}
          disabled={sending}
          onclick={() => (open = false)}
        />
        <span data-submit>
          <Button
            label={t(retry ? "journey.retry" : "journey.goal.save")}
            variant="primary"
            busy={sending}
            disabled={readonly}
            onclick={submit}
          />
        </span>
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
