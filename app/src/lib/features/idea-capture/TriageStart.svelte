<!--
  Hỏi trước khi mở lượt Duyệt nhanh (phiếu P-B69): chọn phạm vi và vòng đời khi bộ lọc chưa đủ hẹp, hoặc chọn
  «Tiếp tục», «Bắt đầu lại» khi có lượt dở. Không có ở bản sao.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import { usesDropdown } from "../../ui/overlay/choice";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { tabbables } from "../../ui/overlay/keyboard";
  import { LIFECYCLES, type Lifecycle } from "./ideas";
  import { lifecycleLabel } from "./labels";

  interface Resume {
    readonly scopeLabel: string;
    readonly lifecycle: Lifecycle;
    readonly number: number;
    readonly total: number;
  }

  interface Props {
    scopes: readonly { id: string; label: string }[];
    scopeId: string;
    // Có thì hỏi về lượt dở, không thì hỏi phạm vi.
    resume: Resume | undefined;
    onchoose: (scopeId: string, lifecycle: Lifecycle) => void;
    onresume: () => void;
    onrestart: () => void;
    onback: () => void;
  }

  let {
    scopes,
    scopeId,
    resume,
    onchoose,
    onresume,
    onrestart,
    onback,
  }: Props = $props();

  let root: HTMLElement;
  let scope = $state(untrack(() => scopeId));
  let lifecycle = $state<Lifecycle>("new");

  const scopeOptions = $derived(
    scopes.map(({ id, label }) => ({ value: id, label })),
  );
  const lifecycleOptions = LIFECYCLES.map((value) => ({
    value,
    label: lifecycleLabel(value),
  }));

  onMount(() => tabbables(root)[0]?.focus());
</script>

<section class="start" bind:this={root}>
  {#if resume}
    <h2>{t("idea_capture.triage.resume_title")}</h2>
    <p>
      {t("idea_capture.triage.resume_hint", {
        scope: resume.scopeLabel,
        lifecycle: lifecycleLabel(resume.lifecycle),
        number: resume.number,
        total: resume.total,
      })}
    </p>
    <div class="actions">
      <Button
        variant="primary"
        label={t("idea_capture.triage.resume")}
        onclick={onresume}
      />
      <Button label={t("idea_capture.triage.restart")} onclick={onrestart} />
      <Button label={t("idea_capture.triage.back")} onclick={onback} />
    </div>
  {:else}
    <h2>{t("idea_capture.triage.choose_title")}</h2>
    <p>{t("idea_capture.triage.choose_hint")}</p>
    <div class="row">
      <span aria-hidden="true">{t("idea_capture.triage.scope")}</span>
      {#if usesDropdown(scopeOptions.length)}
        <Dropdown
          label={t("idea_capture.triage.scope")}
          options={scopeOptions}
          bind:value={scope}
        />
      {:else}
        <SegmentedControl
          label={t("idea_capture.triage.scope")}
          options={scopeOptions}
          value={scope}
          onchange={(value: string) => (scope = value)}
        />
      {/if}
    </div>
    <div class="row">
      <span aria-hidden="true">{t("idea_capture.triage.lifecycle")}</span>
      <SegmentedControl
        label={t("idea_capture.triage.lifecycle")}
        options={lifecycleOptions}
        value={lifecycle}
        onchange={(value: Lifecycle) => (lifecycle = value)}
      />
    </div>
    <div class="actions">
      <Button
        variant="primary"
        label={t("idea_capture.triage.begin")}
        onclick={() => onchoose(scope, lifecycle)}
      />
      <Button label={t("idea_capture.triage.back")} onclick={onback} />
    </div>
  {/if}
</section>

<style>
  .start {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-3);
    box-sizing: border-box;
    inline-size: 100%;
    max-inline-size: calc(var(--space-8) * 8.6);
    padding: var(--space-5);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  h2,
  p {
    margin: 0;
  }

  h2 {
    font-size: var(--font-size-heading);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-heading);
  }

  p,
  .row span {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .row,
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .row span {
    min-inline-size: var(--space-8);
  }
</style>
