<!-- Mục Cột mốc (phiếu P-B72; A26 `.msf`, `.jr`): form tạo ngay đầu mục, ⋯ của từng hàng, và danh sách cột mốc đã ẩn ở
     cuối. Trong kho thật, tạo mới chỉ mời ẩn vì chưa có lệnh xóa. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { showToast, type ToastRequest } from "../../shell/toast";
  import type { StoryId } from "../../types/gen/StoryId";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import { holdUnsaved } from "../../workspace/unsaved-entry.svelte";
  import {
    milestoneDay,
    milestonesIn,
    type JourneyData,
    type JourneyMilestone,
    type MilestoneAction,
  } from "./journey";
  import { dayLabel } from "./labels";
  import RenameDialog from "./RenameDialog.svelte";

  interface Props {
    showUndo?: (request: ToastRequest) => void;
    data: JourneyData;
    scope: string;
    readonly: boolean;
    // Giờ hiện tại của nguồn dữ liệu, để cột mốc mới có đúng ngày tạo.
    now: () => number;
    onaction: (action: MilestoneAction) => void | Promise<boolean>;
    // Cột mốc vừa tạo không thuộc Phạm vi đang chọn: đổi sang Phạm vi thấy được nó.
    onscope: (scope: string) => void;
    onreset: () => void;
  }

  let {
    showUndo,
    data,
    scope,
    readonly,
    now,
    onaction,
    onscope,
    onreset,
  }: Props = $props();

  const id = $props.id();
  const shown = $derived(milestonesIn(data, scope, false));
  const hidden = $derived(milestonesIn(data, scope, true));

  let root: HTMLDivElement;
  let creating = $state(false);
  let name = $state("");
  let owner = $state<"story" | "personal">("story");
  let blank = $state(false);
  let expanded = $state(false);
  let renaming = $state<JourneyMilestone | null>(null);

  holdUnsaved({
    // Không xét `readonly`: lúc một lượt ghi khác đang chạy nó cũng bật, còn kho chỉ đọc thì không mở được form.
    unsaved: () => creating && name.trim() !== "",
    discard: () => (creating = false),
  });

  const owned = (milestone: JourneyMilestone): string =>
    milestone.scope === "personal"
      ? t("journey.scope.personal")
      : data.story_title;

  const detail = (milestone: JourneyMilestone): string =>
    milestone.pinned
      ? t("journey.milestones.pinned", { scope: owned(milestone) })
      : owned(milestone);

  const focusInput = async () => {
    await tick();
    root.querySelector<HTMLInputElement>("input[type=text]")?.focus();
  };

  // Nút vừa bấm có thể biến mất theo hàng. Focus về lệnh của đúng cột mốc đó, không còn thì về dòng «Đã ẩn», rồi về
  // nút tạo.
  async function keepFocus(milestone_id: string): Promise<void> {
    await tick();
    const doc = root?.ownerDocument;
    if (!doc || doc.activeElement !== doc.body) return;
    // Hàng đã ẩn vẫn còn trong trang khi danh sách ẩn đang thu lại, nên chỉ lấy nút đang nhìn thấy.
    const target = [
      `[data-milestone="${milestone_id}"] button`,
      "[data-hidden-toggle]",
      "[data-create] button",
    ]
      .map((selector) => root.querySelector<HTMLElement>(selector))
      .find((node) => node && node.getClientRects().length > 0);
    target?.focus();
  }

  // Ghi, giữ focus, rồi mới hiện thông báo vì thông báo nhớ nơi đang giữ focus.
  async function run(
    action: MilestoneAction,
    undo: MilestoneAction,
    milestone_id: string,
    message: string,
  ): Promise<void> {
    if (readonly || (await onaction(action)) === false) return;
    await keepFocus(milestone_id);
    if (showUndo && action.kind === "create") {
      showToast({
        message: t("journey.created", { name: action.milestone.name }),
      });
      return;
    }
    (showUndo ?? showToast)({
      message,
      onundo: () => {
        void Promise.resolve(onaction(undo)).then(() =>
          keepFocus(milestone_id),
        );
      },
    });
  }

  function openForm(): void {
    creating = true;
    name = "";
    owner = "story";
    blank = false;
    void focusInput();
  }

  async function closeForm(): Promise<void> {
    creating = false;
    await tick();
    root.querySelector<HTMLElement>("[data-create] button")?.focus();
  }

  async function create(): Promise<void> {
    if (!creating || readonly) return;
    const value = name.trim();
    if (!value) {
      blank = true;
      void focusInput();
      return;
    }
    const milestone: JourneyMilestone = {
      milestone_id: globalThis.crypto.randomUUID(),
      name: value,
      scope:
        owner === "personal" ? "personal" : { story: data.story_id as StoryId },
      reached_day: null,
      hidden: false,
      created_utc_ms: now(),
      pinned: false,
    };
    if (owner === "personal" && scope !== "all") onscope("all");
    else if (owner === "story" && scope === "standalone") onscope("story");
    await closeForm();
    await run(
      { kind: "create", milestone },
      { kind: "undo_create", milestone_id: milestone.milestone_id },
      milestone.milestone_id,
      t("journey.milestones.created", { name: value }),
    );
  }

  function onFormKeydown(event: KeyboardEvent): void {
    if (isComposing(event)) return;
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      void closeForm();
    } else if (
      event.key === "Enter" &&
      event.target instanceof HTMLInputElement
    ) {
      event.preventDefault();
      void create();
    }
  }

  function command(milestone: JourneyMilestone, command_id: string): void {
    if (command_id === "rename") renaming = milestone;
    else if (command_id === "pin") togglePin(milestone);
    else setHidden(milestone, true);
  }

  function togglePin(milestone: JourneyMilestone): void {
    const { milestone_id, pinned } = milestone;
    void run(
      { kind: "pin", milestone_id, pinned: !pinned },
      { kind: "pin", milestone_id, pinned },
      milestone_id,
      t(
        pinned
          ? "journey.milestones.unpinned_done"
          : "journey.milestones.pinned_done",
        { name: milestone.name },
      ),
    );
  }

  function setHidden(milestone: JourneyMilestone, next: boolean): void {
    const { milestone_id } = milestone;
    void run(
      { kind: "hide", milestone_id, hidden: next },
      { kind: "hide", milestone_id, hidden: !next },
      milestone_id,
      t(
        next
          ? "journey.milestones.hidden_done"
          : "journey.milestones.shown_done",
        { name: milestone.name },
      ),
    );
  }

  function renamed(value: string | null): void {
    const milestone = renaming;
    renaming = null;
    if (!milestone || value === null) return;
    const { milestone_id } = milestone;
    void run(
      { kind: "rename", milestone_id, name: value },
      { kind: "rename", milestone_id, name: milestone.name },
      milestone_id,
      t("journey.milestones.renamed", { name: value }),
    );
  }
</script>

{#snippet row(milestone: JourneyMilestone)}
  <li data-milestone={milestone.milestone_id}>
    <span class="day">{dayLabel(milestoneDay(milestone), data.today)}</span>
    <span class="text">
      <b>{milestone.name}</b>
      <small>{detail(milestone)}</small>
    </span>
    {#if milestone.hidden}
      <Button
        label={t("journey.milestones.show")}
        disabled={readonly}
        onclick={() => setHidden(milestone, false)}
      />
    {:else}
      <MenuButton
        label={t("journey.milestones.commands", { name: milestone.name })}
        items={[
          {
            id: "rename",
            label: t("journey.milestones.rename"),
            disabled: readonly,
          },
          {
            id: "pin",
            label: t(
              milestone.pinned
                ? "journey.milestones.unpin"
                : "journey.milestones.pin",
            ),
            disabled: readonly,
          },
          {
            id: "hide",
            label: t("journey.milestones.hide"),
            disabled: readonly,
            separatorBefore: true,
          },
        ]}
        onselect={(command_id: string) => command(milestone, command_id)}
      >
        <span aria-hidden="true">⋯</span>
      </MenuButton>
    {/if}
  </li>
{/snippet}

<div bind:this={root}>
  <div class="bar" data-create>
    <Button
      label={t("journey.milestones.create")}
      disabled={readonly}
      onclick={openForm}
    >
      {#snippet icon()}
        <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg>
      {/snippet}
    </Button>
  </div>
  {#if creating}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div
      class="form"
      role="group"
      aria-label={t("journey.milestones.form")}
      onkeydown={onFormKeydown}
    >
      <TextField
        label={t("journey.milestones.name")}
        bind:value={name}
        error={blank ? t("journey.milestones.blank") : undefined}
        oninput={() => (blank = false)}
      />
      <div class="owner">
        <span aria-hidden="true">{t("journey.filter.scope")}</span>
        <span>
          <SegmentedControl
            label={t("journey.milestones.scope")}
            options={[
              { value: "story", label: data.story_title },
              { value: "personal", label: t("journey.scope.personal") },
            ]}
            value={owner}
            onchange={(value: "story" | "personal") => (owner = value)}
          />
        </span>
      </div>
      <div class="actions">
        <Button label={t("journey.cancel")} onclick={() => void closeForm()} />
        <Button
          disabled={readonly}
          label={t("journey.milestones.save")}
          variant="primary"
          onclick={() => void create()}
        />
      </div>
    </div>
  {/if}
  {#if shown.length > 0}
    <ul aria-label={t("journey.tab.milestones")}>
      {#each shown as milestone (milestone.milestone_id)}
        {@render row(milestone)}
      {/each}
    </ul>
  {:else if hidden.length === 0}
    <EmptyState title={t("journey.milestones.empty")}>
      {#snippet actions()}
        {#if scope === "standalone"}
          <Button label={t("journey.no_match.action")} onclick={onreset} />
        {/if}
      {/snippet}
    </EmptyState>
  {/if}
  {#if hidden.length > 0}
    <button
      type="button"
      class="toggle"
      data-hidden-toggle
      aria-expanded={expanded}
      aria-controls={`${id}-hidden`}
      onclick={() => (expanded = !expanded)}
    >
      <span class="chevron" aria-hidden="true"></span>
      {t("journey.milestones.hidden", { count: hidden.length })}
    </button>
    <ul
      id={`${id}-hidden`}
      hidden={!expanded}
      aria-label={t("journey.milestones.hidden", { count: hidden.length })}
    >
      {#each hidden as milestone (milestone.milestone_id)}
        {@render row(milestone)}
      {/each}
    </ul>
  {/if}
</div>
{#if renaming}
  <RenameDialog name={renaming.name} onclosed={renamed} />
{/if}

<style>
  .bar {
    display: flex;
    justify-content: flex-end;
    margin-block-end: var(--space-3);
  }

  svg {
    display: block;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
  }

  /* A26 `.msf`: rộng nhất 460 px, viền accent. */
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    box-sizing: border-box;
    max-inline-size: calc(var(--space-8) * 6 + var(--space-6));
    margin-block-end: var(--space-2);
    padding: var(--space-3) var(--space-4);
    border: var(--border-width) solid var(--color-accent);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  /* `.msf .frow`: nhãn 90 px. */
  .owner {
    display: grid;
    grid-template-columns: calc(var(--space-7) * 2 - var(--space-2)) minmax(
        0,
        1fr
      );
    align-items: center;
    gap: var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* Cùng lưới `.jr` với mục Phiên. */
  li {
    display: grid;
    grid-template-columns:
      calc(var(--space-6) * 4 - var(--space-2)) minmax(0, 1fr)
      auto;
    align-items: center;
    gap: var(--space-3);
    min-block-size: calc(var(--space-7) + 2px);
    padding: var(--space-1) var(--space-3);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .text {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .day,
  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  b {
    font-weight: var(--font-weight-strong);
  }

  .toggle {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--control-height);
    margin-block-start: var(--space-3);
    padding: 0;
    border: 0;
    background: none;
    color: var(--color-text);
    font: inherit;
    font-weight: var(--font-weight-strong);
    cursor: pointer;
  }

  .toggle:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .chevron {
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-block-end: 1.5px solid currentColor;
    border-inline-end: 1.5px solid currentColor;
    transform: rotate(-45deg);
  }

  .toggle[aria-expanded="true"] .chevron {
    transform: rotate(45deg);
  }
</style>
