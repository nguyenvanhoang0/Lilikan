<!-- Tab (phiếu P-B06; L3 §6 cho nhãn): mũi tên trái/phải, Home, End đổi tab ngay; Tab đi từ tab
     đang chọn vào nội dung. Nhãn dài cắt bớt, chú giải hiện đủ tên. Tab đang chọn biến mất thì tự
     chọn tab kề (quyết định Q4, 06/12). Với `controlled`, nơi gọi quyết định tab đang chọn (P-F18). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { TabItem } from "./types";
  import { tick, type Snippet } from "svelte";
  import { nextIndex } from "./roving";

  interface Props {
    // Tên truy cập của nhóm tab, đã dịch.
    label: string;
    tabs: readonly TabItem[];
    selected?: string;
    onselect?: (id: string) => void;
    // Nơi gọi giữ `selected`: bấm tab chỉ gọi `onselect`, tab đổi khi nơi gọi đổi `selected`, và không tự chọn tab
    // kề. Dùng khi đổi tab còn phải qua cổng chờ lưu.
    controlled?: boolean;
    // Nội dung của tab đang chọn.
    panel: Snippet<[string]>;
  }

  let {
    label,
    tabs,
    selected = $bindable(tabs[0]?.id ?? ""),
    onselect,
    controlled = false,
    panel,
  }: Props = $props();

  const id = $props.id();
  let root: HTMLDivElement;
  let buttons: HTMLElement[] = $state([]);

  // Chỉ số của tab đang chọn; -1 khi không còn tab nào hoặc ID chọn chưa có trong danh sách.
  const current = $derived(tabs.findIndex((tab) => tab.id === selected));
  // Chỗ của tab đang chọn ở lần vẽ trước, để biết tab kề khi nó biến mất.
  let lastIndex = 0;
  $effect(() => {
    if (current >= 0) lastIndex = current;
  });

  // Quyết định Q4 (06/12): tab đang chọn biến mất (đóng, lọc) thì chọn tab kề: tab đứng vào chỗ đó
  // (bên phải), hết thì tab cuối (bên trái); cập nhật bind:selected và chuyển focus nếu focus đang
  // trong Tabs. Chạy trước khi DOM đổi để còn đọc được focus trên nút sắp bị bỏ.
  $effect.pre(() => {
    if (controlled || current >= 0) return;
    if (tabs.length === 0) {
      if (selected !== "") selected = "";
      return;
    }
    const hadFocus = root?.contains(root.ownerDocument.activeElement) ?? false;
    const next = Math.min(lastIndex, tabs.length - 1);
    const tab = tabs[next];
    if (tab === undefined) return;
    selected = tab.id;
    onselect?.(tab.id);
    if (hadFocus) void tick().then(() => buttons[next]?.focus());
  });

  // Nơi gọi vừa đổi tab: focus ở hàng tab, hay ở nội dung vừa gỡ, thì sang tab mới. Chạy trước khi DOM đổi để còn
  // biết focus có ở trong Tabs không.
  $effect.pre(() => {
    const next = current;
    if (!controlled || !root) return;
    const { ownerDocument } = root;
    if (!root.contains(ownerDocument.activeElement)) return;
    void tick().then(() => {
      const focused = ownerDocument.activeElement;
      if (
        focused === ownerDocument.body ||
        buttons.some((button) => button === focused)
      )
        buttons[next]?.focus();
    });
  });

  const nameOf = ({ label: name, count }: TabItem) =>
    count === undefined ? name : t("ui.basic.tabs.count", { name, count });

  function choose(index: number) {
    const tab = tabs[index];
    if (tab === undefined || tab.id === selected) return;
    if (!controlled) selected = tab.id;
    onselect?.(tab.id);
  }

  async function handleKeydown(event: KeyboardEvent, index: number) {
    const next = nextIndex(event.key, index, tabs.length, "horizontal");
    if (next === null) return;
    event.preventDefault();
    choose(next);
    if (controlled) return;
    await tick();
    buttons[next]?.focus();
  }
</script>

<div class="tabs" bind:this={root}>
  <div class="tablist" role="tablist" aria-label={label}>
    {#each tabs as tab, index (tab.id)}
      <button
        bind:this={buttons[index]}
        type="button"
        class="tab"
        role="tab"
        id={`${id}-tab-${tab.id}`}
        aria-selected={index === current}
        aria-controls={`${id}-panel`}
        tabindex={index === current ? 0 : -1}
        title={nameOf(tab)}
        onclick={() => choose(index)}
        onkeydown={(event) => void handleKeydown(event, index)}
      >
        {#if tab.iconPath}
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d={tab.iconPath} />
          </svg>
        {/if}
        <span class="label">{tab.label}</span>
        {#if tab.count !== undefined}
          <small>{tab.count}</small>
        {/if}
      </button>
    {/each}
  </div>
  <!-- Hết tab: không có tabpanel, không còn điểm dừng Tab (quyết định Q4). -->
  {#if current >= 0}
    <div
      class="panel"
      role="tabpanel"
      id={`${id}-panel`}
      aria-labelledby={`${id}-tab-${selected}`}
      tabindex="0"
    >
      {@render panel(selected)}
    </div>
  {/if}
</div>

<style>
  .tablist {
    display: flex;
    gap: var(--space-1);
    min-inline-size: 0;
    overflow-x: auto;
    border-bottom: var(--border-width) solid var(--color-line);
  }

  .tab {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    flex: 0 1 auto;
    min-inline-size: 0;
    max-inline-size: calc(var(--space-8) * 3);
    min-block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: 0;
    border-bottom: var(--focus-ring-width) solid transparent;
    background: none;
    color: var(--color-text-muted);
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
    cursor: pointer;
  }

  .tab[aria-selected="true"] {
    border-bottom-color: var(--color-accent);
    color: var(--color-text);
    font-weight: var(--font-weight-strong);
  }

  /* B1 `.sh-tab .ico`: 17 px (16 + 1). */
  svg {
    flex: none;
    inline-size: calc(var(--space-4) + var(--border-width));
    block-size: calc(var(--space-4) + var(--border-width));
    fill: none;
    stroke: var(--color-text-muted);
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .tab[aria-selected="true"] svg {
    stroke: var(--color-accent);
  }

  small {
    flex: none;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-regular);
    font-variant-numeric: tabular-nums;
  }

  .tab:hover:not([aria-selected="true"]) {
    background: var(--color-selected);
  }

  .label {
    display: block;
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tab:focus-visible,
  .panel:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(var(--focus-ring-width) * -1);
  }

  .panel {
    padding: var(--space-4) 0;
  }

  @media (forced-colors: active) {
    .tab:not([aria-selected="true"]) {
      border-bottom-color: Canvas;
    }

    .tab[aria-selected="true"] {
      border-bottom-color: Highlight;
    }
  }
</style>
