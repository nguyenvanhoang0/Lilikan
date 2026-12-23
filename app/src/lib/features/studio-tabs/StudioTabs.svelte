<!--
  Soạn thảo nhiều tab (phiếu P-B63): nối mô hình `tabs.ts` với dải tab, vùng khung, hộp hỏi và phím tắt.
  Mọi tab cùng sống; tab không mở chỉ bị ẩn, nên quay lại thì hoàn tác và vị trí cuộn còn nguyên.
-->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import type { DocContent } from "../../editor/create-editor";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import type { MenuItem } from "../../ui/overlay/menu";
  import FrameArea from "./FrameArea.svelte";
  import type { LayoutId, LayoutRatios } from "./layout";
  import PagePlaceholder from "./PagePlaceholder.svelte";
  import type { StudioDoc, StudioView } from "./sources";
  import {
    activateTab,
    activeTab,
    closeFrame,
    closeTab,
    documentName,
    findFrame,
    findMain,
    mainInOtherTab,
    nextLayout,
    openFrame,
    openTab,
    openView,
    renameTab,
    selectChild,
    setFrameGap,
    setLayout,
    setMain,
    setRatios,
    stepTab,
    swapFrame,
    tabHoldsMain,
    takeEdit,
    type StudioTab,
    type Workspace,
  } from "./tabs";
  import TabStrip from "./TabStrip.svelte";

  interface Props {
    initial: Workspace;
    // Tài liệu mở được vào ô trống.
    documents: readonly StudioDoc[];
    // Màn mở được thành tab, theo thứ tự hiện ở ＋.
    views: readonly StudioView[];
  }

  let { initial, documents, views }: Props = $props();

  // Trang ứng dụng có tiền tố riêng để không trùng `id` của màn do vỏ gom. Nội dung thật: P-B77.
  const APP_PAGES = [
    { id: "app:search", titleKey: "studio_tabs.page.search" },
    { id: "app:settings", titleKey: "studio_tabs.page.settings" },
  ] as const;
  const NEW_TAB = "new";

  type Prompt =
    | { readonly kind: "close_tab"; readonly tabId: string }
    | { readonly kind: "set_main"; readonly frameId: string };

  let space = $state.raw(untrack(() => initial));
  let prompt = $state.raw<Prompt | null>(null);
  let root = $state<HTMLElement>();
  // Tiêu điểm chờ hộp hỏi đóng hẳn, vì `Dialog` trả tiêu điểm về chỗ cũ ở bước cuối.
  let afterPrompt: (() => void) | null = null;

  const uid = $props.id();
  const panelId = (tabId: string) => `${uid}-${tabId}`;

  // Bản đang có của từng Doc mẫu: đóng khung rồi mở lại không mất chữ vừa gõ.
  let docs = $state.raw(untrack(() => documents));

  const current = $derived(activeTab(space));

  const openItems = $derived<readonly MenuItem[]>([
    {
      id: NEW_TAB,
      label: t("studio_tabs.menu.new_tab"),
      shortcut: t("studio_tabs.key.new_tab"),
    },
    ...views.map((view, index) => ({
      id: view.id,
      label: t(view.titleKey),
      heading: index === 0 ? t("studio_tabs.menu.full_space") : undefined,
    })),
    ...APP_PAGES.map((page, index) => ({
      id: page.id,
      label: t(page.titleKey),
      heading: index === 0 ? t("studio_tabs.menu.app_pages") : undefined,
    })),
  ]);

  function tabName(tab: StudioTab): string {
    if (tab.customName !== null) return tab.customName;
    const page = [...views, ...APP_PAGES].find(({ id }) => id === tab.viewId);
    if (page) return t(page.titleKey);
    return documentName(tab) ?? t("studio_tabs.tab.untitled");
  }

  // ---------- tiêu điểm ----------

  const panel = () =>
    root?.querySelector<HTMLElement>(`[data-panel="${space.activeId}"]`);

  // Các ô đang thấy theo thứ tự trên màn, không theo thứ tự trong cây DOM.
  const visibleCells = () =>
    Array.from(
      panel()?.querySelectorAll<HTMLElement>("[data-cell]") ?? [],
    ).sort((a, b) => Number(a.dataset.cell) - Number(b.dataset.cell));

  // Không cuộn tới con trỏ: tác giả có thể đang đọc chỗ khác.
  function focusCell(cell: HTMLElement | undefined): void {
    const target =
      cell?.querySelector<HTMLElement>(
        '.ProseMirror[contenteditable="true"]',
      ) ??
      cell?.querySelector<HTMLElement>(".openers button") ??
      cell?.querySelector<HTMLElement>("[data-frame-body]") ??
      cell;
    target?.focus({ preventScroll: true });
  }

  function focusFrame(frameId: string): void {
    focusCell(visibleCells().find((cell) => cell.dataset.frame === frameId));
  }

  // Vào tab: khung đang giữ quyền sửa, không có thì ô đầu.
  function focusContent(): void {
    const cells = visibleCells();
    focusCell(
      cells.find((cell) => cell.dataset.frame === space.editFrameId) ??
        cells[0],
    );
  }

  function focusedFrameId(): string | undefined {
    return root?.ownerDocument.activeElement?.closest<HTMLElement>(
      "[data-frame]",
    )?.dataset.frame;
  }

  // F6: dải tab → từng khung. Còn lại: thanh điều hướng, cột công cụ và thanh trạng thái thuộc phiếu của chúng.
  function stepRegion(step: 1 | -1): void {
    const focused = root?.ownerDocument.activeElement ?? null;
    const cells = visibleCells();
    const at = cells.findIndex((cell) => cell.contains(focused)) + 1;
    const count = cells.length + 1;
    const next = (at + step + count) % count;
    if (next === 0) {
      root
        ?.querySelector<HTMLElement>('[data-tab-strip] [aria-selected="true"]')
        ?.focus();
    } else {
      focusCell(cells[next - 1]);
    }
  }

  function update(next: Workspace, focus?: () => void): void {
    space = next;
    if (focus) void tick().then(focus);
  }

  // ---------- thao tác ----------

  function requestCloseTab(tabId: string): void {
    const tab = space.tabs.find((item) => item.id === tabId);
    if (!tab) return;
    if (tabHoldsMain(tab)) prompt = { kind: "close_tab", tabId };
    else update(closeTab(space, tabId), focusContent);
  }

  function requestMain(frameId: string): void {
    if (findFrame(space, frameId)?.frame.role !== "side") return;
    if (mainInOtherTab(space, frameId)) prompt = { kind: "set_main", frameId };
    else update(setMain(space, frameId), () => focusFrame(frameId));
  }

  function confirmPrompt(): void {
    const asked = prompt;
    prompt = null;
    if (!asked) return;
    if (asked.kind === "close_tab") {
      update(closeTab(space, asked.tabId));
      afterPrompt = focusContent;
    } else {
      update(setMain(space, asked.frameId));
      afterPrompt = () => focusFrame(asked.frameId);
    }
  }

  // Đổi chỗ dời khung trong cây DOM theo thứ tự đọc; trình duyệt bỏ vị trí cuộn và tiêu điểm của phần tử bị
  // dời, nên ghi lại rồi trả về.
  function swap(frameId: string, cellCount: number): void {
    const focused = root?.ownerDocument.activeElement;
    const scrolls = Array.from(
      panel()?.querySelectorAll<HTMLElement>("[data-frame-body]") ?? [],
      (body) => [body, body.scrollTop] as const,
    );
    update(swapFrame(space, frameId, cellCount), () => {
      for (const [body, top] of scrolls) body.scrollTop = top;
      if (focused instanceof HTMLElement)
        focused.focus({ preventScroll: true });
    });
  }

  function openPage(id: string): void {
    update(id === NEW_TAB ? openTab(space) : openView(space, id), focusContent);
  }

  function openDoc(tabId: string, doc: StudioDoc): void {
    const { docId, title, label, role } = doc;
    const next = openFrame(space, tabId, { docId, title, label, role });
    const opened = next.tabs.find((tab) => tab.id === tabId)?.frames.at(-1);
    update(next, () => {
      if (opened) focusFrame(opened.id);
    });
  }

  function cycleLayout(): void {
    const focused = focusedFrameId();
    update(nextLayout(space, current.id), () => {
      // Khung đang có tiêu điểm có thể vừa vào tab con bị ẩn; phím tắt kế tiếp vẫn cần một chỗ đứng.
      if (focused) focusFrame(focused);
      if (!focusedFrameId()) focusContent();
    });
  }

  // ---------- phím tắt (L3 mục 10) ----------

  // Số lấy theo phím vật lý: bố cục bàn phím Việt gõ chữ ở hàng phím số.
  function tabNumber(event: KeyboardEvent): number | null {
    const digit = /^(?:Digit|Numpad)([1-9])$/.exec(event.code)?.[1];
    return digit ? Number(digit) : null;
  }

  // Trả lệnh ứng với phím, hoặc null khi phím không thuộc màn này.
  function shortcut(event: KeyboardEvent): (() => void) | null {
    if (event.altKey || event.metaKey) return null;
    if (event.key === "F6" && !event.ctrlKey) {
      return () => stepRegion(event.shiftKey ? -1 : 1);
    }
    if (!event.ctrlKey) return null;
    if (event.key === "Tab") {
      return () =>
        update(stepTab(space, event.shiftKey ? -1 : 1), focusContent);
    }
    const key = event.key.toLowerCase();
    if (event.shiftKey) {
      const frameId = focusedFrameId();
      if (key === "m") return () => frameId && requestMain(frameId);
      if (key === "e") {
        return () =>
          frameId &&
          update(takeEdit(space, frameId), () => focusFrame(frameId));
      }
      return null;
    }
    if (key === "t") return () => openPage(NEW_TAB);
    if (key === "w") return () => requestCloseTab(current.id);
    if (key === "\\" || event.code === "Backslash") return cycleLayout;
    const number = tabNumber(event);
    if (number !== null) {
      return () => {
        const tab = space.tabs[number - 1];
        if (tab) update(activateTab(space, tab.id), focusContent);
      };
    }
    return null;
  }

  function onKeydown(event: KeyboardEvent): void {
    // Bộ gõ đang ghép chữ, hộp hỏi đang mở hoặc menu đang mở thì phím thuộc về chúng.
    if (isComposing(event) || prompt) return;
    if (
      event.target instanceof Element &&
      event.target.closest('[role="menu"], dialog')
    )
      return;
    const run = shortcut(event);
    if (!run) return;
    event.preventDefault();
    event.stopPropagation();
    // Giữ Ctrl+T hay Ctrl+W không được mở, đóng hàng loạt; chỉ chuyển tab và vùng mới lặp.
    if (event.repeat && event.key !== "Tab" && event.key !== "F6") return;
    run();
  }

  const promptText = $derived.by(() => {
    const main = findMain(space);
    if (!prompt || !main) return null;
    const lines = {
      close_tab: () => [
        t("studio_tabs.close_tab.body", {
          tab: tabName(main.tab),
          doc: main.frame.label,
        }),
        t("studio_tabs.close_tab.after"),
      ],
      set_main: () => [
        t("studio_tabs.set_main.body", {
          doc: main.frame.label,
          tab: tabName(main.tab),
        }),
        t("studio_tabs.set_main.effect", {
          next:
            (prompt?.kind === "set_main" &&
              findFrame(space, prompt.frameId)?.frame.label) ||
            "",
        }),
      ],
    };
    return {
      title: t(`studio_tabs.${prompt.kind}.title`),
      confirm: t(`studio_tabs.${prompt.kind}.confirm`),
      lines: lines[prompt.kind](),
    };
  });
</script>

<svelte:window onkeydowncapture={onKeydown} />

<div class="studio" bind:this={root}>
  <TabStrip
    {space}
    {openItems}
    {tabName}
    {panelId}
    onopen={openPage}
    onactivate={(tabId: string, focus: boolean) =>
      update(activateTab(space, tabId), focus ? focusContent : undefined)}
    onclose={requestCloseTab}
    onrename={(tabId: string, name: string) =>
      update(renameTab(space, tabId, name))}
    onlayout={(layout: LayoutId) =>
      update(setLayout(space, current.id, layout))}
    ongap={() =>
      update(setFrameGap(space, space.frameGap === "gap" ? "line" : "gap"))}
  />

  <div class="panels">
    {#each space.tabs as tab (tab.id)}
      {@const shown = tab.id === space.activeId}
      <div
        class="panel"
        class:hidden={!shown}
        role="tabpanel"
        aria-label={tabName(tab)}
        inert={!shown}
        id={panelId(tab.id)}
        data-panel={tab.id}
      >
        {#if tab.viewId === null}
          <FrameArea
            {space}
            {tab}
            documents={docs}
            onratios={(layout: LayoutId, ratios: LayoutRatios | null) =>
              update(setRatios(space, tab.id, layout, ratios))}
            onchild={(frameId: string, cellCount: number) =>
              update(selectChild(space, frameId, cellCount))}
            onopen={(doc: StudioDoc) => openDoc(tab.id, doc)}
            onmain={requestMain}
            onedit={(frameId: string) =>
              update(takeEdit(space, frameId), () => focusFrame(frameId))}
            onswap={swap}
            onclose={(frameId: string) =>
              update(closeFrame(space, frameId), focusContent)}
            oncontent={(docId: string, content: DocContent) => {
              docs = docs.map((doc) =>
                doc.docId === docId ? { ...doc, content } : doc,
              );
            }}
          />
        {:else}
          {@const view = views.find(({ id }) => id === tab.viewId)}
          {@const page = APP_PAGES.find(({ id }) => id === tab.viewId)}
          <div class="view" tabindex="-1" data-cell="0" role="group">
            {#if view}
              <view.component
                params={new URLSearchParams()}
                onback={() => requestCloseTab(tab.id)}
              />
            {:else if page}
              <PagePlaceholder titleKey={page.titleKey} />
            {/if}
          </div>
        {/if}
      </div>
    {/each}
  </div>
</div>

<Dialog
  bind:open={
    () => prompt !== null,
    (open) => {
      if (open) return;
      prompt = null;
      const focus = afterPrompt;
      afterPrompt = null;
      if (focus) void tick().then(focus);
    }
  }
  title={promptText?.title ?? ""}
>
  {#each promptText?.lines ?? [] as line (line)}
    <p>{line}</p>
  {/each}
  {#snippet footer()}
    <Button
      label={t("studio_tabs.dialog.cancel")}
      onclick={() => (prompt = null)}
    />
    <Button
      variant="primary"
      label={promptText?.confirm ?? ""}
      onclick={confirmPrompt}
    />
  {/snippet}
</Dialog>

<style>
  .studio {
    /* Cỡ theo A0 mà bộ token chưa có; các thành phần con dùng chung. */
    --strip-height: 44px;
    --tab-height: 36px;
    --frame-header-height: 42px;
    --compact-control: 28px;
    --dot-size: 7px;
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
    background: var(--color-bg);
  }

  .panels {
    position: relative;
    flex: 1;
    min-height: 0;
  }

  .panel {
    position: absolute;
    inset: 0;
  }

  /* Không dùng display: none, để vị trí cuộn của tab ẩn còn nguyên. */
  .panel.hidden {
    visibility: hidden;
  }

  .view {
    height: 100%;
    overflow: auto;
    outline: none;
  }
</style>
