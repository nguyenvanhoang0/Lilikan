<!-- Ví dụ catalog của menu nút và menu ngữ cảnh trên hàng danh sách Chương. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import ContextMenu from "./ContextMenu.svelte";
  import MenuButton from "./MenuButton.svelte";
  import type { MenuItem } from "./menu";

  const items: MenuItem[] = [
    { id: "rename", label: t("ui.overlay.catalog.menu_item.rename") },
    {
      id: "duplicate",
      label: t("ui.overlay.catalog.menu_item.duplicate"),
      shortcut: t("ui.overlay.catalog.menu_item.duplicate_shortcut"),
    },
    { id: "move", label: t("ui.overlay.catalog.menu_item.move") },
    {
      id: "archive",
      label: t("ui.overlay.catalog.menu_item.archive"),
      disabled: true,
    },
    {
      id: "delete",
      label: t("ui.overlay.catalog.menu_item.delete"),
      danger: true,
      separatorBefore: true,
    },
  ];

  const rows = ["letter", "bridge", "wind"].map((key) => ({
    key,
    title: t(`ui.overlay.catalog.row.${key}`),
  }));

  const labelOf = (id: string) =>
    items.find((item) => item.id === id)?.label ?? id;

  let list = $state<HTMLUListElement>();
  let chosen = $state("");
</script>

<div class="examples">
  <div class="buttons">
    <MenuButton
      {items}
      label={t("ui.overlay.catalog.menu.more")}
      onselect={(id: string) =>
        (chosen = t("ui.overlay.catalog.menu.chosen", {
          command: labelOf(id),
        }))}
    >
      <span class="dots" aria-hidden="true"></span>
    </MenuButton>
    <MenuButton
      {items}
      label={t("ui.overlay.catalog.menu.text_button")}
      onselect={(id: string) =>
        (chosen = t("ui.overlay.catalog.menu.chosen", {
          command: labelOf(id),
        }))}
    />
  </div>

  <div>
    <p class="note">{t("ui.overlay.catalog.context_menu.hint")}</p>
    <ul
      bind:this={list}
      class="rows"
      aria-label={t("ui.overlay.catalog.context_menu.chapters")}
    >
      {#each rows as row, index (row.key)}
        <li>
          <button type="button" class="row" data-row={row.key}>
            <span class="number">{index + 11}</span>
            {row.title}
          </button>
        </li>
      {/each}
    </ul>
    <ContextMenu
      target={list}
      {items}
      label={t("ui.overlay.catalog.context_menu.chapters")}
      onselect={(id: string, origin: Element) => {
        const target = origin.closest("button")?.textContent?.trim() ?? "";
        chosen = t("ui.overlay.catalog.context_menu.chosen", {
          command: labelOf(id),
          target,
        });
      }}
    />
  </div>

  <p class="note" data-testid="menu-chosen">{chosen}</p>
</div>

<style>
  .examples {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .buttons {
    display: flex;
    gap: var(--space-3);
  }

  /* Dấu ba chấm vẽ bằng bóng của một chấm. */
  .dots {
    width: var(--space-1);
    height: var(--space-1);
    margin: 0 var(--space-2);
    background: currentColor;
    border-radius: var(--radius-pill);
    box-shadow:
      calc(-1 * var(--space-2)) 0 currentColor,
      var(--space-2) 0 currentColor;
  }

  .note {
    margin: 0 0 var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .rows {
    max-width: calc(5 * var(--space-8));
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .row {
    display: flex;
    box-sizing: border-box;
    width: 100%;
    background: transparent;
    color: inherit;
    border: 0;
    font: inherit;
    text-align: start;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border-bottom: var(--border-width) solid var(--color-line);
    cursor: default;
  }

  .row:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .number {
    color: var(--color-text-muted);
    font-variant-numeric: tabular-nums;
  }
</style>
