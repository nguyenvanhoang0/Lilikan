<!--
  Bảng Ý tưởng cạnh bản văn (phiếu P-B69; A26 mục 2 `.vcol`). Khung của bảng (tên, nút đóng) do cột công cụ vẽ.
  Chữ gõ dở và bộ lọc nằm ở nơi gọi, vì cột và cửa sổ lớn là hai bản của cùng một bảng.
-->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { showToast, type ToastRequest } from "../../shell/toast";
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
    // Trả mã của ý vừa ghi, hoặc `undefined` khi kho bận.
    onsave: (text: string) => string | undefined;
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
  // Kết quả hiện ngay trong bảng khi bảng nằm trong cửa sổ lớn.
  let notice = $state.raw<ToastRequest>();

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

  // Hộp thoại đang mở che thông báo chung và chặn bấm vào nó.
  function report(request: ToastRequest): void {
    if (root?.closest("dialog")) notice = request;
    else showToast(request);
  }

  function answer(action: () => void): void {
    notice = undefined;
    action();
  }

  function save(text: string): SaveOutcome {
    const ideaId = onsave(text);
    if (ideaId === undefined) return "busy";
    const scope = targets.find((item) => item.id === place.story_id)?.label;
    report({
      message: t("idea_capture.panel.saved", { scope: scope ?? "" }),
      viewLabel: t("idea_capture.panel.view"),
      onview: () => {
        filter = "story";
        void focusIdea(ideaId);
      },
    });
    return "saved";
  }

  function openAttach(idea: Idea): void {
    attaching = idea;
    targetId = place.target_id;
    attachOpen = true;
  }

  function attach(idea: Idea, target: AttachTarget): boolean {
    const undo = onattach(idea.id, target);
    if (!undo) return false;
    report({
      message: t("idea_capture.attach.done", { target: target.label }),
      onundo: () => {
        undo();
        void focusIdea(idea.id);
      },
    });
    return true;
  }

  // Nút vừa bấm biến mất cùng thông báo: focus về ⋯ của ý, hoặc về bộ lọc khi ý không còn trong danh sách.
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
    <div class="notice" role="status">
      {#if notice}
        {@const { message, onundo, onview } = notice}
        <span>{message}</span>
        {#if onundo}
          <Button
            label={t("idea_capture.panel.undo")}
            onclick={() => answer(onundo)}
          />
        {/if}
        {#if onview}
          <Button
            label={t("idea_capture.panel.view")}
            onclick={() => answer(onview)}
          />
        {/if}
      {/if}
    </div>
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
    <div class="footer">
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
    box-sizing: border-box;
    min-block-size: 100%;
    /* Viền focus của ô nhập không bị vùng cuộn cắt. */
    padding-block: var(--space-1);
  }

  .notice {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  /* Vẫn ở trong cây truy cập để câu tới sau được đọc, nhưng không chiếm khoảng cách. */
  .notice:empty {
    position: absolute;
  }

  /* A26 `.vcol .dd-btn`: rộng hết cột, mũi tên ở mép phải. */
  .scope {
    display: grid;
    /* Cho cột co dưới bề rộng chữ, để nút cắt bằng «…» thay vì tràn khung. */
    grid-template-columns: minmax(0, 1fr);
  }

  .scope :global(.chevron) {
    margin-inline-start: auto;
  }

  /* A26 `.vft`: đáy cột, sát phải. */
  .footer {
    display: flex;
    justify-content: flex-end;
    margin-block-start: auto;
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
