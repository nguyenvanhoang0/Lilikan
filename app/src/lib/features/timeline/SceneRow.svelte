<!-- Một cảnh trong danh sách (phiếu P-B70; A25 `.tsc`, cảnh dự kiến viền đứt theo A0). Menu mở bằng ⋯, chuột phải,
     Shift+F10. Bấm tên thì mở Chương tại cảnh, hoặc hộp Sửa với cảnh dự kiến (phiếu P-F26). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import ContextMenu from "../../ui/overlay/ContextMenu.svelte";
  import SceneIdeasLine from "../../workspace/SceneIdeasLine.svelte";
  import { shownName } from "./labels";
  import MoreButton from "./MoreButton.svelte";
  import { isWritten, type BoardScene } from "./timeline";

  interface Props {
    scene: BoardScene;
    // Tên hiện trong dòng, kèm số khi cảnh đã có bản văn.
    name: string;
    // Tên loại ghi ở dòng phụ; rỗng thì bỏ.
    type: string;
    writable: boolean;
    // Timeline độc lập không gọi cảnh nào là dự kiến (phiếu P-F27).
    standalone: boolean;
    // Chữ cho biết cảnh thuộc Arc đang tô; rỗng khi không thuộc.
    mark: string;
    // Bấm tên cảnh; thiếu thì tên chỉ để đọc.
    onopen?: () => void;
    onedit: () => void;
    onarchive: () => void;
    // Xếp lại cảnh dự kiến (phiếu P-F27). Thiếu cả nhóm thì menu không có các mục đó; thiếu riêng một hướng thì mục
    // ấy mờ, vì cảnh đã ở đầu, ở cuối, hoặc không có nơi nào khác.
    order?: {
      readonly up?: () => void;
      readonly down?: () => void;
      // null là Timeline không có nơi nào để chuyển.
      readonly move?: (() => void) | null;
    };
    onarcs?: () => void;
    // Số ý để dành và lối mở (phiếu P-K39).
    ideas: number;
    onideas: () => void;
  }

  let {
    scene,
    name,
    type,
    writable,
    standalone,
    mark,
    onopen,
    onedit,
    onarchive,
    order,
    onarcs,
    ideas,
    onideas,
  }: Props = $props();

  let row = $state<HTMLElement>();

  const label = $derived(
    t("timeline.scene.menu", { name: shownName(scene.title) }),
  );
  const detail = $derived([type, scene.summary].filter(Boolean).join(" · "));
  const planned = $derived(!isWritten(scene) && !standalone);
  const commands = $derived<Record<string, (() => void) | undefined>>({
    edit: onedit,
    up: order?.up,
    down: order?.down,
    move: order?.move ?? undefined,
    arcs: onarcs,
    archive: onarchive,
  });
  const items = $derived([
    { id: "edit", label: t("timeline.scene.edit") },
    ...(order
      ? [
          {
            id: "up",
            label: t("timeline.scene.up"),
            disabled: !order.up,
            separatorBefore: true,
          },
          {
            id: "down",
            label: t("timeline.scene.down"),
            disabled: !order.down,
          },
        ]
      : []),
    ...(order && order.move !== null
      ? [
          {
            id: "move",
            label: t("timeline.scene.move"),
            disabled: !order.move,
          },
        ]
      : []),
    ...(onarcs
      ? [
          {
            id: "arcs",
            label: t("timeline.scene.arcs"),
            separatorBefore: !order,
          },
        ]
      : []),
    {
      id: "archive",
      label: t("timeline.scene.archive"),
      danger: true,
      separatorBefore: true,
    },
  ]);

  function select(id: string): void {
    commands[id]?.();
  }
</script>

<li
  bind:this={row}
  class:marked={mark !== ""}
  class:planned
  data-scene={scene.scene_id}
  tabindex="-1"
>
  <span class="dot" aria-hidden="true"></span>
  <div class="main">
    {#if onopen}
      <button type="button" class="name" data-open onclick={onopen}>
        {@render content()}
      </button>
    {:else}
      <span class="name">{@render content()}</span>
    {/if}
    {#if ideas > 0}
      <SceneIdeasLine
        count={ideas}
        scene={shownName(scene.title)}
        onopen={onideas}
      />
    {/if}
  </div>
  {#if mark}<span class="mark" data-arc-mark>{mark}</span>{/if}
  {#if planned}
    <span class="tag">{t("timeline.scene.planned")}</span>
  {:else if isWritten(scene) && scene.needs_reattach}
    <span class="tag">{t("timeline.scene.reattach")}</span>
  {/if}
  <MoreButton {label} {items} disabled={!writable} onselect={select} />
</li>
{#snippet content()}
  <b>{name}</b>
  {#if detail}<small>{detail}</small>{/if}
{/snippet}
<!-- Không ghi được thì cả menu mờ như bản sao, nên chuột phải và Shift+F10 cũng không mở. -->
<ContextMenu
  target={writable ? row : undefined}
  {label}
  {items}
  onselect={select}
/>

<style>
  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  li.planned {
    border: var(--border-width) dashed var(--color-text-muted);
  }

  li:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  li.marked {
    border-color: var(--color-accent);
    background: var(--color-selected);
  }

  /* `.dot` 10 px. */
  .dot {
    flex: none;
    inline-size: calc(var(--space-2) + var(--space-1) / 2);
    block-size: calc(var(--space-2) + var(--space-1) / 2);
    border-radius: var(--radius-pill);
    background: var(--color-accent);
  }

  .main {
    flex: 1;
    min-inline-size: 0;
  }

  .name {
    display: block;
    inline-size: 100%;
  }

  button.name {
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  button.name:hover b {
    text-decoration: underline;
  }

  button.name:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  b,
  small {
    display: block;
    overflow-wrap: anywhere;
  }

  b {
    font-weight: var(--font-weight-strong);
  }

  small,
  .tag,
  .mark {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .mark {
    color: var(--color-accent);
    overflow-wrap: anywhere;
  }

  .tag {
    flex: none;
  }
</style>
