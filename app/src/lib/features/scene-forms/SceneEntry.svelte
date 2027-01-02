<!-- Một cảnh trong cột Timeline (phiếu P-F14; A25 mục 2 và 8): thẻ bấm để tô đoạn, menu mở bằng ⋯, chuột phải,
     Shift+F10. Nút ⋯ nằm ngoài thẻ vì thẻ của cảnh đã viết là một nút. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { OpId } from "../../types/gen/OpId";
  import EditableTitle from "../../ui/basic/EditableTitle.svelte";
  import ContextMenu from "../../ui/overlay/ContextMenu.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import SceneIdeasLine from "../../workspace/SceneIdeasLine.svelte";
  import { placeLabel } from "./labels";
  import { placedParts, type SceneIdeasEntry, type SceneItem } from "./scenes";

  interface Props {
    scene: SceneItem;
    picked: boolean;
    // Thiếu thì hàng không có menu: kho chỉ đọc, Timeline tắt, màn mẫu.
    onedit?: () => void;
    onarchive?: () => void;
    // Đưa cảnh «Chưa phân bổ» vào Quyển của Chương đang xem (phiếu P-F27).
    onadopt?: () => void;
    // Cảnh vừa thêm: tên mở sẵn để gõ.
    naming?: boolean;
    onrename?: (opId: OpId, title: string) => Promise<unknown>;
    onnamed?: () => void;
    onpick: () => void;
    // Số ý để dành và lối mở (phiếu P-K39); thiếu thì không có dòng đó.
    ideas?: SceneIdeasEntry;
  }

  let {
    scene,
    picked,
    onedit,
    onarchive,
    onadopt,
    naming = false,
    onrename,
    onnamed,
    onpick,
    ideas,
  }: Props = $props();

  let row = $state<HTMLElement>();
  let title = $state<{ edit: () => Promise<void> }>();
  let renaming = $state(false);
  let open = $state(false);

  const name = $derived(scene.title || t("library.move.untitled"));
  const label = $derived(t("timeline.scene.menu", { name }));
  const items = $derived([
    { id: "edit", label: t("timeline.scene.edit") },
    ...(onadopt ? [{ id: "adopt", label: t("scene_forms.panel.adopt") }] : []),
    {
      id: "archive",
      label: t("timeline.scene.archive"),
      danger: true,
      separatorBefore: true,
    },
  ]);
  const hasMenu = $derived(onedit !== undefined && onarchive !== undefined);

  function select(id: string): void {
    if (id === "edit") onedit?.();
    else if (id === "adopt") onadopt?.();
    else onarchive?.();
  }

  // Ô tên mở ngay khi hàng hiện ra, và báo lại khi đã đóng.
  $effect(() => {
    const field = title;
    if (naming && field) untrack(() => void field.edit());
  });
  let wasRenaming = false;
  $effect(() => {
    if (wasRenaming && !renaming) void tick().then(() => onnamed?.());
    wasRenaming = renaming;
  });
</script>

{#snippet ideasLine()}
  {#if ideas}
    <SceneIdeasLine count={ideas.count} scene={name} onopen={ideas.open} />
  {/if}
{/snippet}

{#snippet places()}
  {#each scene.parts ?? [scene.passage] as part, index (index)}
    {#if part !== null}<small>{placeLabel(scene, part)}</small>{/if}
  {/each}
{/snippet}

<li bind:this={row} class:menu={hasMenu}>
  {#if placedParts(scene).length > 0}
    <button
      type="button"
      class="scene"
      class:fresh={scene.fresh}
      class:with-ideas={ideas}
      aria-pressed={picked}
      data-scene={scene.scene_id}
      onclick={onpick}
    >
      <b>{name}</b>
      {@render places()}
    </button>
    {#if ideas}<div class="ideas">{@render ideasLine()}</div>{/if}
  {:else}
    <div
      class="scene"
      class:planned={scene.passage === null}
      class:fresh={scene.fresh}
      data-scene={scene.scene_id}
    >
      {#if naming && onrename}
        <div class="naming">
          <EditableTitle
            bind:this={title}
            bind:editing={renaming}
            value={scene.title}
            untitled={name}
            onsave={onrename}
            returnFocus={() => row?.querySelector("button[aria-haspopup]")}
          />
        </div>
      {:else}
        <b>{name}</b>
      {/if}
      {#if scene.passage !== null}
        {@render places()}
      {:else if scene.summary}
        <button
          type="button"
          class="summary"
          class:open
          aria-expanded={open}
          data-scene-summary
          onclick={() => (open = !open)}
        >
          <span>{scene.summary}</span>
        </button>
      {:else}
        <small>{t("scene_forms.panel.planned")}</small>
      {/if}
      {@render ideasLine()}
    </div>
  {/if}
  {#if hasMenu}
    <span class="more">
      <MenuButton {label} {items} onselect={select}>
        <span aria-hidden="true">⋯</span>
      </MenuButton>
    </span>
  {/if}
</li>
<ContextMenu
  target={hasMenu ? row : undefined}
  {label}
  {items}
  onselect={select}
/>

<style>
  li {
    position: relative;
  }

  .scene {
    box-sizing: border-box;
    display: block;
    inline-size: 100%;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: inherit;
    font: inherit;
    text-align: start;
    overflow-wrap: anywhere;
  }

  /* Chừa chỗ cho nút ⋯ đứng ở góc thẻ. */
  .menu .scene {
    padding-inline-end: calc(var(--space-6) + var(--space-1));
  }

  /* Thẻ của cảnh đã viết là một nút, nên dòng ý để dành đứng ngoài thẻ mà nằm đúng chỗ thẻ chừa ra dưới cùng. */
  .scene.with-ideas {
    padding-block-end: calc(var(--space-2) + var(--space-5));
  }

  .ideas {
    position: absolute;
    inset-block-end: calc(var(--space-2) + var(--border-width));
    inset-inline-start: calc(var(--space-3) + var(--border-width));
  }

  .more {
    position: absolute;
    inset-block-start: var(--space-1);
    inset-inline-end: var(--space-1);
  }

  .more :global(button) {
    inline-size: calc(var(--space-5) + var(--space-1) / 2);
    min-block-size: calc(var(--space-5) + var(--space-1) / 2);
    padding: 0;
    border: 0;
    background: transparent;
  }

  .more :global(button:hover),
  .more :global(button[aria-expanded="true"]) {
    background: var(--color-selected);
  }

  button.scene,
  .summary {
    cursor: pointer;
  }

  button.scene:hover,
  .scene[aria-pressed="true"] {
    background: var(--color-selected);
  }

  .fresh,
  .scene[aria-pressed="true"] {
    border-color: var(--color-accent);
  }

  .scene:focus-visible,
  .summary:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  .planned {
    border-style: dashed;
  }

  /* A0 vẽ bằng `--line`, quá nhạt: viền đứt là dấu duy nhất của cảnh dự kiến (phiếu P-F79). */
  .planned:not(.fresh) {
    border-color: var(--color-control-line);
  }

  b {
    display: block;
    font-weight: var(--font-weight-strong);
  }

  /* Viền của ô tên tràn ra ngoài dòng chữ. */
  .naming {
    padding-block-end: var(--space-2);
  }

  small,
  .summary {
    display: block;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .summary {
    inline-size: 100%;
    min-block-size: var(--space-5);
    padding: 0;
    border: 0;
    background: transparent;
    font-family: inherit;
    text-align: start;
  }

  .summary span {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    white-space: pre-line;
  }

  .summary.open span {
    display: block;
  }
</style>
