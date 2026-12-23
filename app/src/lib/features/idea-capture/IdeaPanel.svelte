<!--
  Bảng Ý tưởng cạnh bản văn (phiếu P-B69; A26 mục 2 `.vcol`). Khung của bảng (tên, nút đóng) do cột công cụ vẽ.
  Chữ gõ dở và bộ lọc nằm ở nơi gọi, vì cột và cửa sổ lớn là hai bản của cùng một bảng.
-->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import AttachDialog from "./AttachDialog.svelte";
  import {
    filterByScope,
    SCOPE_FILTERS,
    type AttachTarget,
    type Idea,
    type SaveOutcome,
    type ScopeFilter,
    type WritingPlace,
  } from "./ideas";
  import { cardLine } from "./labels";
  import OffNotice from "./OffNotice.svelte";
  import QuickIdea from "./QuickIdea.svelte";

  interface Props {
    ideas: readonly Idea[];
    place: WritingPlace;
    targets: readonly AttachTarget[];
    situation: ViewState;
    draft: string;
    filter: ScopeFilter;
    onsave: (text: string) => SaveOutcome;
    // Trả hàm hoàn tác, hoặc `undefined` khi kho bận.
    onattach: (
      ideaId: string,
      target: AttachTarget,
    ) => (() => void) | undefined;
    onretry: () => void;
    onlibrary: () => void;
  }

  let {
    ideas,
    place,
    targets,
    situation,
    draft = $bindable(),
    filter = $bindable(),
    onsave,
    onattach,
    onretry,
    onlibrary,
  }: Props = $props();

  let root = $state<HTMLElement>();
  let attaching = $state.raw<Idea>();
  let attachOpen = $state(false);
  let targetId = $state("");

  const readOnly = $derived(
    situation === "read_only" || situation === "locked",
  );
  const shown = $derived(filterByScope(ideas, filter, place));
  const here = $derived(targets.find((item) => item.id === place.target_id));
  const options = $derived(
    SCOPE_FILTERS.map((value) => ({
      value,
      label: t(`idea_capture.panel.scope.${value}`),
      description: value === "draft" ? here?.label : undefined,
    })),
  );

  function save(text: string): SaveOutcome {
    const outcome = onsave(text);
    if (outcome === "saved") {
      const scope = targets.find((item) => item.id === place.story_id)?.label;
      showToast({
        message: t("idea_capture.panel.saved", { scope: scope ?? "" }),
      });
    }
    return outcome;
  }

  function openAttach(idea: Idea): void {
    attaching = idea;
    targetId = place.target_id;
    attachOpen = true;
  }

  function attach(idea: Idea, target: AttachTarget): boolean {
    const undo = onattach(idea.id, target);
    if (!undo) return false;
    showToast({
      message: t("idea_capture.attach.done", { target: target.label }),
      onundo: () => {
        undo();
        void focusIdea(idea.id);
      },
    });
    return true;
  }

  // Nút Hoàn tác biến mất cùng thông báo: focus về ⋯ của ý, hoặc về bộ lọc khi ý không còn trong danh sách.
  async function focusIdea(ideaId: string): Promise<void> {
    await tick();
    const card = root?.querySelector(`[data-idea="${ideaId}"] button`);
    const fallback = root?.querySelector("[data-scope] button");
    const next = card ?? fallback;
    if (next instanceof HTMLElement) next.focus();
  }

  async function showStory(): Promise<void> {
    filter = "story";
    await tick();
    root?.querySelector<HTMLElement>("[data-scope] button")?.focus();
  }
</script>

<div class="panel" bind:this={root}>
  <ViewStateNotice state={situation} {onretry} />
  {#if situation === "off"}
    <OffNotice />
  {:else}
    <QuickIdea
      bind:value={draft}
      disabled={readOnly}
      busy={situation === "busy"}
      onsave={save}
    />
    <div class="scope" data-scope>
      <Dropdown
        label={t("idea_capture.panel.scope")}
        {options}
        value={filter}
        onchange={(value: string) => (filter = value as ScopeFilter)}
      />
    </div>
    {#if shown.length > 0}
      <ul aria-label={t("idea_capture.panel.list")}>
        {#each shown as idea (idea.id)}
          <li data-idea={idea.id}>
            <div class="text">
              <b>{idea.title}</b>
              <small>{cardLine(idea, place.target_id)}</small>
            </div>
            <MenuButton
              label={t("idea_capture.panel.menu", { title: idea.title })}
              items={[
                {
                  id: "attach",
                  label: t("idea_capture.panel.attach"),
                  disabled: readOnly,
                },
              ]}
              onselect={() => openAttach(idea)}
            >
              <span aria-hidden="true">⋯</span>
            </MenuButton>
          </li>
        {/each}
      </ul>
    {:else}
      <div class="empty">
        {#if filter === "draft"}
          <b>{t("idea_capture.panel.empty")}</b>
          <Button
            label={t("idea_capture.panel.show_story")}
            onclick={() => void showStory()}
          />
        {:else}
          <b>
            {ideas.length === 0
              ? t("idea_capture.empty")
              : t("idea_capture.panel.no_match")}
          </b>
        {/if}
      </div>
    {/if}
    <div>
      <Button label={t("idea_capture.panel.library")} onclick={onlibrary} />
    </div>
    <AttachDialog
      bind:open={attachOpen}
      bind:targetId
      idea={attaching}
      {targets}
      onattach={attach}
    />
  {/if}
</div>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    /* Viền focus của ô nhập không bị vùng cuộn cắt. */
    padding-block: var(--space-1);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    padding: var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  .text {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  b {
    display: block;
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    padding: var(--space-3);
    border: var(--border-width) dashed var(--color-line);
    border-radius: var(--radius-control);
  }
</style>
