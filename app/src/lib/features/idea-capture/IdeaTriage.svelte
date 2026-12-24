<!--
  Thẻ Duyệt nhanh (phiếu P-B69; A26 mục 1). G, S, →, A chỉ nhận khi focus ở thẻ; Ctrl+Z nhận ở cả màn trừ khi đang ở
  ô nhập, kể cả khi đã hết thẻ.
-->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { lifecycleLabel, usesLine } from "./labels";
  import {
    actionForKey,
    isUndoKey,
    type ReviewAction,
    type TriageCard,
    type UndoResult,
  } from "./triage";
  import TriageAction from "./TriageAction.svelte";

  interface Props {
    // Không có thẻ nghĩa là đã duyệt hết lượt.
    card: TriageCard | undefined;
    total: number;
    scopeLabel: string;
    readOnly: boolean;
    canUndo: boolean;
    ongrade: (action: ReviewAction) => void;
    // `force`: hoàn tác cả khi ý đã đổi hoặc không còn, sau khi tác giả đã đọc hậu quả.
    onundo: (force: boolean) => UndoResult | undefined;
    onfull: (ideaId: string) => void;
    onfinish: () => void;
  }

  let {
    card,
    total,
    scopeLabel,
    readOnly,
    canUndo,
    ongrade,
    onundo,
    onfull,
    onfinish,
  }: Props = $props();

  const id = $props.id();
  let root: HTMLElement;
  let cardElement = $state<HTMLElement>();
  let doneElement = $state<HTMLElement>();
  let refusal = $state.raw<Exclude<UndoResult, { kind: "done" }>>();

  // Nút vừa bấm biến mất hoặc bị tắt thì focus về thẻ (hay màn hết lượt), để phím sau vẫn tới đúng chỗ.
  async function keepFocus(): Promise<void> {
    await tick();
    const focused = root.ownerDocument.activeElement;
    if (root.contains(focused) && !focused?.matches(":disabled")) return;
    (cardElement ?? doneElement)?.focus();
  }

  function grade(action: ReviewAction): void {
    if (readOnly) return;
    refusal = undefined;
    ongrade(action);
    void keepFocus();
  }

  function undo(force = false): void {
    if (!canUndo) return;
    const result = onundo(force);
    refusal = result?.kind === "done" ? undefined : result;
    void keepFocus();
  }

  function onCardKey(event: KeyboardEvent): void {
    if (isComposing(event) || event.repeat) return;
    const action = actionForKey(event);
    if (!action) return;
    event.preventDefault();
    grade(action);
  }

  function onWindowKey(event: KeyboardEvent): void {
    if (!isUndoKey(event) || isComposing(event)) return;
    const target = event.target;
    if (
      target instanceof Element &&
      target.closest("input, textarea, [contenteditable='true'], dialog")
    )
      return;
    event.preventDefault();
    if (!event.repeat) undo();
  }

  onMount(() => (cardElement ?? doneElement)?.focus());
</script>

<svelte:window onkeydown={onWindowKey} />

<div class="triage" bind:this={root}>
  <p class="meta" role="status">
    {t("idea_capture.triage.meta", {
      scope: scopeLabel,
      number: card?.number ?? total,
      total,
    })}
  </p>
  {#if refusal}
    <div class="refusal">
      <div role="alert">
        {#if refusal.kind === "changed"}
          <p>{t("idea_capture.triage.changed", { title: refusal.title })}</p>
          <p>
            {t("idea_capture.triage.force_hint", {
              lifecycle: lifecycleLabel(refusal.lifecycle),
            })}
          </p>
        {:else}
          <p>{t("idea_capture.triage.gone")}</p>
        {/if}
      </div>
      <Button
        label={refusal.kind === "changed"
          ? t("idea_capture.triage.force")
          : t("idea_capture.triage.drop_step")}
        onclick={() => undo(true)}
      />
    </div>
  {/if}
  {#if card}
    {@const { idea } = card}
    <!-- Thẻ nhận phím chấm nên phải nhận focus; các nút bên dưới làm cùng việc cho chuột. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div
      class="card"
      role="group"
      tabindex="0"
      aria-label={t("idea_capture.triage.card")}
      aria-describedby={`${id}-title`}
      bind:this={cardElement}
      onkeydown={onCardKey}
      data-triage-card={idea.id}
    >
      <p class="kind">
        {[
          ...idea.tags.map((tag) => tag.name),
          lifecycleLabel(idea.lifecycle_code),
        ].join(" · ")}
      </p>
      <h2 id={`${id}-title`}>{idea.title}</h2>
      {#if idea.body}<p>{idea.body}</p>{/if}
      <p class="uses">{usesLine(idea.uses)}</p>
      <TriageAction
        label={t("idea_capture.triage.full")}
        quiet
        onclick={() => onfull(idea.id)}
      />
    </div>
  {:else}
    <div class="done" tabindex="-1" bind:this={doneElement}>
      <h2>{t("idea_capture.triage.done")}</h2>
      <p>{t("idea_capture.triage.done_hint")}</p>
      <Button label={t("idea_capture.triage.back")} onclick={onfinish} />
    </div>
  {/if}
  <div class="actions">
    {#if card}
      <TriageAction
        label={t("idea_capture.triage.keep")}
        shortcut="G"
        disabled={readOnly}
        onclick={() => grade("keep")}
      />
      <TriageAction
        label={t("idea_capture.triage.later")}
        shortcut="S"
        disabled={readOnly}
        onclick={() => grade("later")}
      />
      <TriageAction
        label={t("idea_capture.triage.skip")}
        shortcut="→"
        ariaShortcut="ArrowRight"
        disabled={readOnly}
        onclick={() => grade("skip")}
      />
      <TriageAction
        label={t("idea_capture.triage.archive")}
        shortcut="A"
        disabled={readOnly}
        onclick={() => grade("archive")}
      />
    {/if}
    <span class="spring"></span>
    <TriageAction
      label={t("idea_capture.triage.undo")}
      shortcut="Ctrl+Z"
      ariaShortcut="Control+Z"
      quiet
      disabled={!canUndo}
      onclick={() => undo()}
    />
  </div>
</div>

<style>
  /* 620 px của `.rcard`, làm tròn theo thang khoảng cách. */
  .triage {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    max-inline-size: calc(var(--space-8) * 8.6);
  }

  p,
  h2 {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .meta,
  .kind,
  .uses {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .refusal {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-control);
    background: var(--color-error-bg);
    color: var(--color-error);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .card,
  .done {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    padding: var(--space-5);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  .done {
    border-style: dashed;
    background: transparent;
  }

  .card:focus-visible,
  .done:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  h2 {
    font-size: var(--font-size-heading);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-heading);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .spring {
    flex: 1;
  }
</style>
