<!-- Một cảnh dự kiến trong danh sách (phiếu P-B70; A25 `.tsc`, viền đứt theo A0). Menu mở bằng ⋯, chuột phải, Shift+F10. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import type { TlPlannedScene } from "../../types/gen/TlPlannedScene";
  import Button from "../../ui/basic/Button.svelte";
  import ContextMenu from "../../ui/overlay/ContextMenu.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";

  interface Props {
    scene: TlPlannedScene;
    writable: boolean;
    // Chữ cho biết cảnh thuộc Arc đang tô; rỗng khi không thuộc.
    mark: string;
    dots: Snippet;
    onedit: () => void;
    onarchive: () => void;
  }

  let { scene, writable, mark, dots, onedit, onarchive }: Props = $props();

  let row = $state<HTMLElement>();

  const label = $derived(t("timeline.scene.menu", { name: scene.title }));
  const items = $derived([
    { id: "edit", label: t("timeline.scene.edit") },
    { id: "archive", label: t("timeline.scene.archive"), danger: true },
  ]);

  function select(id: string): void {
    if (id === "edit") onedit();
    else onarchive();
  }
</script>

<li
  bind:this={row}
  class:marked={mark !== ""}
  data-scene={scene.scene_id}
  tabindex="-1"
>
  <span class="dot" aria-hidden="true"></span>
  <span class="name">
    <b>{scene.title}</b>
    {#if scene.summary}<small>{scene.summary}</small>{/if}
  </span>
  {#if mark}<span class="mark" data-arc-mark>{mark}</span>{/if}
  <span class="tag">{t("timeline.scene.planned")}</span>
  {#if writable}
    <MenuButton {label} {items} onselect={select} children={dots} />
  {:else}
    <Button {label} icon={dots} iconOnly disabled />
  {/if}
</li>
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
    border: var(--border-width) dashed var(--color-text-muted);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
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

  .name {
    flex: 1;
    min-inline-size: 0;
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
