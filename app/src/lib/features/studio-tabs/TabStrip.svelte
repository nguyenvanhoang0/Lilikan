<!--
  Dải tab soạn thảo: nút về, tab, ＋, nút gom tab thừa, menu Bố cục và ⋯ (phiếu P-B63, P-F63; A0 `.tabsx`, L3 mục 6).
  Không dùng `Tabs.svelte`: thành phần đó dựng lại nội dung khi đổi tab, làm mất lịch sử hoàn tác.
-->
<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import { nextIndex } from "../../ui/basic/roving";
  import ContextMenu from "../../ui/overlay/ContextMenu.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import type { MenuItem } from "../../ui/overlay/menu";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import Picker from "../../ui/overlay/Picker.svelte";
  import { splitLabel, splitSnapshot, visibleTabs } from "./labels";
  import {
    CELL_COUNT,
    LAYOUT_IDS,
    effectiveLayout,
    layoutShortage,
    type LayoutId,
    type Size,
  } from "./layout";
  import LayoutIcon from "./LayoutIcon.svelte";
  import type { StripMenu } from "./strip-menu";
  import { tabHoldsMain, type StudioTab, type Workspace } from "./tabs";
  import LineGlyph from "../../ui/basic/LineGlyph.svelte";

  interface Props {
    space: Workspace;
    // Vùng khung đang có trên màn; 0 khi chưa đo.
    area: Size;
    // Mục của menu ＋.
    openItems: readonly MenuItem[];
    tabName: (tab: StudioTab) => string;
    // `id` của vùng nội dung mà tab điều khiển.
    panelId: (tabId: string) => string;
    onopen: (id: string) => void;
    onactivate: (tabId: string, focusContent: boolean) => void;
    onclose: (tabId: string) => void;
    onrename: (tabId: string, name: string) => void;
    onlayout: (layout: LayoutId) => void;
    ongap: () => void;
    // Nút về nơi đã mở Soạn thảo, đứng đầu dải (A0 `.tx-l`).
    before?: Snippet;
    // Lệnh của nơi dùng trong menu ⋯, đứng quanh nhóm lệnh của tab.
    menu?: StripMenu;
  }

  let {
    space,
    area,
    openItems,
    tabName,
    panelId,
    onopen,
    onactivate,
    onclose,
    onrename,
    onlayout,
    ongap,
    before,
    menu,
  }: Props = $props();

  // Tab hẹp nhất còn đọc được phần đầu và phần cuối của tên; hẹp hơn thì gom vào nút ⌄.
  const TAB_MIN_WIDTH = 120;
  // Chỗ của nút ＋ trong cùng hàng với các tab.
  const PLUS_WIDTH = 40;
  const GAP_ITEM = "line";

  let room = $state(0);
  let list = $state<HTMLElement>();
  let renaming = $state<string | null>(null);
  let draftName = $state("");

  const activeIndex = $derived(
    space.tabs.findIndex((tab) => tab.id === space.activeId),
  );
  const active = $derived(space.tabs[activeIndex]);
  const shown = $derived(
    visibleTabs(
      space.tabs.length,
      activeIndex,
      Math.floor((room - PLUS_WIDTH) / TAB_MIN_WIDTH),
    ).flatMap((index) => space.tabs[index] ?? []),
  );
  const rest = $derived(space.tabs.filter((tab) => !shown.includes(tab)));

  // Bố cục đã chọn vẫn được nhớ khi vùng khung không đủ chỗ; thiếu gì và đang hiện gì thì nói ở nút và menu.
  const shortageOf = (layout: LayoutId) =>
    area.width === 0 ? null : layoutShortage(layout, area, space.frameGap);
  const shortage = $derived(active ? shortageOf(active.layout) : null);
  const layoutLabel = $derived.by(() => {
    if (!active) return "";
    const layout = t(`studio_tabs.layout.${active.layout}`);
    if (shortage === null) return t("studio_tabs.layout.menu", { layout });
    const shown = effectiveLayout(active.layout, area, space.frameGap);
    return t("studio_tabs.layout.menu_short", {
      layout,
      shown: t(`studio_tabs.layout.${shown}`),
    });
  });
  const layoutHeading = $derived(
    active && shortage !== null
      ? t(`studio_tabs.layout.heading_${shortage}`, {
          count:
            CELL_COUNT[effectiveLayout(active.layout, area, space.frameGap)],
        })
      : t("studio_tabs.layout.heading"),
  );

  const layoutItems = $derived<readonly MenuItem[]>([
    ...LAYOUT_IDS.map((layout, index): MenuItem => {
      const short = shortageOf(layout);
      return {
        id: layout,
        label: t(`studio_tabs.layout.${layout}`),
        detail: short ? t(`studio_tabs.layout.need_${short}`) : undefined,
        radio: true,
        checked: active?.layout === layout,
        heading: index === 0 ? layoutHeading : undefined,
      };
    }),
    {
      id: GAP_ITEM,
      label: t("studio_tabs.layout.line"),
      checked: space.frameGap === "line",
      heading: t("studio_tabs.layout.gap_heading"),
    },
  ]);

  const tabItems: readonly MenuItem[] = [
    { id: "rename", label: t("studio_tabs.tab.rename") },
    {
      id: "close",
      label: t("studio_tabs.tab.close"),
      shortcut: t("studio_tabs.key.close_tab"),
    },
  ];

  // Menu ⋯: nhóm của tài liệu, nhóm của tab, rồi lệnh chung. Chuột phải trên tab chỉ có nhóm của tab.
  const stripItems = $derived<readonly MenuItem[]>([
    ...(menu?.items ?? []),
    ...tabItems.map((item, index) =>
      menu && index === 0
        ? { ...item, heading: t("studio_tabs.tab.heading") }
        : item,
    ),
    ...(menu?.after ?? []),
  ]);

  const holdsEdit = (tab: StudioTab) =>
    tab.frames.some((frame) => frame.id === space.editFrameId);

  // Tab chỉ có một bản cũ cắt như đầu khung: số bản hay mốc luôn hiện đủ (phiếu P-F46, HD-414).
  function labelParts(
    tab: StudioTab,
    name: string,
  ): readonly [string, string, string] {
    const [only, ...others] = tab.frames;
    const parts = splitSnapshot(
      name,
      others.length === 0 ? only?.snapshot : undefined,
    );
    return parts[1] === "" ? [...splitLabel(name), ""] : parts;
  }

  // Chú giải và tên truy cập: tên đủ, kèm vai trò mà ★ và chấm chỉ báo bằng hình.
  function describe(tab: StudioTab): string {
    let name = tabName(tab);
    if (tabHoldsMain(tab)) name = t("studio_tabs.tab.main", { name });
    if (holdsEdit(tab)) name = t("studio_tabs.tab.edit", { name });
    return name;
  }

  // Ctrl+1 đến Ctrl+9 theo thứ tự tab; chỉ chú giải ghi phím, tên truy cập giữ nguyên.
  function hintOf(tab: StudioTab): string {
    const place = space.tabs.indexOf(tab) + 1;
    return place <= 9
      ? t("studio_tabs.tab.hint", { name: describe(tab), number: place })
      : describe(tab);
  }

  function focusTab(tabId: string): void {
    void tick().then(() =>
      list?.querySelector<HTMLElement>(`[data-tab="${tabId}"] .pick`)?.focus(),
    );
  }

  export function rename(tabId: string): void {
    const tab = space.tabs.find(({ id }) => id === tabId);
    if (tab) startRename(tab);
  }

  function startRename(tab: StudioTab): void {
    renaming = tab.id;
    draftName = tabName(tab);
    void tick().then(() => {
      const input = list?.querySelector("input");
      input?.focus();
      input?.select();
    });
  }

  // `renaming` xóa trước khi ghi, nên blur do ô nhập biến mất không chốt lần thứ hai.
  function endRename(commit: boolean): void {
    const tabId = renaming;
    if (tabId === null) return;
    renaming = null;
    const tab = space.tabs.find((item) => item.id === tabId);
    // Không sửa gì thì không lưu tên riêng, để tab vẫn theo tên tài liệu.
    if (commit && tab && draftName.trim() !== tabName(tab)) {
      onrename(tabId, draftName);
    }
  }

  function onRenameKeydown(event: KeyboardEvent): void {
    if (isComposing(event)) return;
    if (event.key !== "Enter" && event.key !== "Escape") return;
    event.preventDefault();
    event.stopPropagation();
    const tabId = renaming;
    endRename(event.key === "Enter");
    if (tabId !== null) focusTab(tabId);
  }

  function onTabKeydown(event: KeyboardEvent, tab: StudioTab): void {
    if (event.ctrlKey || event.altKey || event.metaKey || event.shiftKey)
      return;
    const index = space.tabs.indexOf(tab);
    const next = nextIndex(event.key, index, space.tabs.length, "horizontal");
    const target = next === null ? undefined : space.tabs[next];
    if (!target) return;
    event.preventDefault();
    onactivate(target.id, false);
    focusTab(target.id);
  }

  function onTabMenu(id: string, tab: StudioTab | undefined): void {
    if (!tab) return;
    if (id === "close") {
      onclose(tab.id);
      return;
    }
    onactivate(tab.id, false);
    startRename(tab);
  }

  function onContextMenu(id: string, origin: Element): void {
    const tabId = origin.closest<HTMLElement>("[data-tab]")?.dataset.tab;
    onTabMenu(
      id,
      space.tabs.find((tab) => tab.id === tabId),
    );
  }
</script>

<div class="strip" data-tab-strip>
  {#if before}<div class="before">{@render before()}</div>{/if}
  <div class="lead" bind:clientWidth={room}>
    <div
      class="tabs"
      role="tablist"
      aria-label={t("studio_tabs.strip.label")}
      bind:this={list}
    >
      {#each shown as tab (tab.id)}
        {@const selected = tab.id === space.activeId}
        {@const name = tabName(tab)}
        {@const [head, tail, note] = labelParts(tab, name)}
        <div class="tab" class:selected data-tab={tab.id} role="presentation">
          {#if renaming === tab.id}
            <input
              bind:value={draftName}
              aria-label={t("studio_tabs.tab.rename_input")}
              onkeydown={onRenameKeydown}
              onblur={() => endRename(true)}
            />
          {:else}
            <button
              type="button"
              class="pick"
              role="tab"
              aria-selected={selected}
              aria-controls={panelId(tab.id)}
              aria-label={describe(tab)}
              title={hintOf(tab)}
              tabindex={selected ? 0 : -1}
              onclick={() => onactivate(tab.id, false)}
              ondblclick={() => startRename(tab)}
              onkeydown={(event) => onTabKeydown(event, tab)}
            >
              {#if tabHoldsMain(tab)}
                <span class="star" aria-hidden="true">★</span>
              {/if}
              {#if tab.viewId !== null}
                <svg viewBox="0 0 24 24" aria-hidden="true">
                  <path d="M12 3v18M8 7h8M8 12h8M8 17h8" />
                </svg>
              {/if}
              <span class="name">
                <span class="head">{head}</span>{#if tail}<span class="tail">
                    {tail}
                  </span>{/if}{#if note}<span class="head">{note}</span>{/if}
              </span>
              {#if holdsEdit(tab)}
                <span class="dot" aria-hidden="true"></span>
              {/if}
            </button>
          {/if}
          <button
            type="button"
            class="close"
            tabindex="-1"
            aria-label={t("studio_tabs.tab.close_named", { tab: name })}
            title={t("studio_tabs.tab.close_named", { tab: name })}
            onclick={() => onclose(tab.id)}
          >
            <LineGlyph shape="close" size={9} />
          </button>
        </div>
      {/each}
    </div>
    <span class="plain">
      <MenuButton
        items={openItems}
        label={t("studio_tabs.menu.open")}
        onselect={onopen}
      >
        <LineGlyph shape="plus" />
      </MenuButton>
    </span>
  </div>

  <div class="tools">
    {#if rest.length > 0}
      <Picker
        compact
        label={t("studio_tabs.strip.more", { count: rest.length })}
        unit={t("studio_tabs.strip.unit")}
        value=""
        groups={[
          {
            title: t("studio_tabs.strip.label"),
            options: rest.map((tab) => ({
              value: tab.id,
              label: describe(tab),
            })),
          },
        ]}
        onchange={(tabId: string) => onactivate(tabId, true)}
      />
    {/if}
    {#if active && active.viewId === null}
      <MenuButton
        items={layoutItems}
        label={layoutLabel}
        hint={t("studio_tabs.layout.hint", { label: layoutLabel })}
        onselect={(id: string) => {
          const layout = LAYOUT_IDS.find((item) => item === id);
          if (layout) onlayout(layout);
          else ongap();
        }}
      >
        <LayoutIcon layout={active.layout} />
        <span aria-hidden="true">▾</span>
      </MenuButton>
    {/if}
    <span class="plain">
      <MenuButton
        items={stripItems}
        variant="quiet"
        label={menu?.label ?? t("studio_tabs.tab.menu")}
        onselect={(id: string) => {
          if (tabItems.some((item) => item.id === id)) onTabMenu(id, active);
          else menu?.onselect(id);
        }}
      >
        ⋯
      </MenuButton>
    </span>
  </div>
</div>

<ContextMenu
  target={list}
  items={tabItems}
  label={t("studio_tabs.tab.menu")}
  onselect={onContextMenu}
/>

<style>
  .strip {
    flex: 0 0 var(--strip-height);
    display: flex;
    align-items: flex-end;
    gap: var(--space-2);
    box-sizing: border-box;
    padding: 0 var(--space-3);
    border-bottom: var(--border-width) solid var(--color-line);
    background: var(--color-chrome);
    color: var(--color-text);
    font-family: var(--font-ui);
  }

  .before {
    flex: none;
    display: flex;
    align-self: center;
    padding-inline-end: var(--space-2);
    border-inline-end: var(--border-width) solid var(--color-line);
  }

  .lead {
    flex: 1;
    display: flex;
    align-items: flex-end;
    min-width: 0;
  }

  .tabs {
    display: flex;
    align-items: flex-end;
    gap: calc(var(--space-1) / 2);
    min-width: 0;
  }

  .tab {
    flex: 0 1 auto;
    display: flex;
    align-items: center;
    min-width: 0;
    max-width: 220px;
    margin-bottom: calc(-1 * var(--border-width));
    border: var(--border-width) solid transparent;
    border-bottom: 0;
    border-radius: var(--radius-control) var(--radius-control) 0 0;
  }

  .tab.selected {
    border-color: var(--color-line);
    background: var(--color-paper);
  }

  .pick {
    display: flex;
    flex: 1;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
    height: var(--tab-height);
    padding: 0 var(--space-1) 0 var(--space-3);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: inherit;
    font: inherit;
    font-size: var(--font-size-secondary);
    cursor: pointer;
  }

  .name {
    display: flex;
    min-width: 0;
    white-space: pre;
  }

  .head {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .tail {
    flex: none;
  }

  .star {
    color: var(--color-warm);
  }

  .dot {
    flex: none;
    width: var(--dot-size);
    height: var(--dot-size);
    border-radius: 50%;
    background: var(--color-accent);
  }

  svg {
    flex: none;
    width: 15px;
    height: 15px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
  }

  input {
    flex: 1;
    min-width: 0;
    height: var(--compact-control);
    margin: var(--space-1);
    padding: 0 var(--space-2);
    box-sizing: border-box;
    border: var(--border-width) solid var(--color-accent);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: inherit;
    font: inherit;
    font-size: var(--font-size-secondary);
  }

  .close {
    flex: none;
    display: grid;
    place-items: center;
    width: var(--space-5);
    height: var(--space-5);
    margin-right: var(--space-1);
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-muted);
    font: inherit;
    cursor: pointer;
  }

  .close:hover {
    background: var(--color-selected);
    color: var(--color-text);
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .tools {
    flex: none;
    display: flex;
    align-items: center;
    align-self: center;
    gap: var(--space-2);
  }

  .plain {
    flex: none;
    align-self: center;
    margin-left: var(--space-1);
  }

  .plain :global(.trigger) {
    padding: 0;
    border-color: transparent;
    background: transparent;
  }

  @media (forced-colors: active) {
    .dot {
      forced-color-adjust: none;
      background: CanvasText;
    }
  }
</style>
