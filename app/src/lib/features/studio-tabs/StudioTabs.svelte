<!--
  Soạn thảo nhiều tab (phiếu P-B63): nối mô hình `tabs.ts` với dải tab, vùng khung, hộp hỏi và phím tắt.
  Mọi tab cùng sống; tab không mở chỉ bị ẩn, nên quay lại thì hoàn tác và vị trí cuộn còn nguyên.
  Không gian do nơi dùng giữ. Thao tác đổi nơi sửa đi qua `request`, đóng khung và tab qua `close`, để app thật
  lưu xong mới đổi (P-B95); thao tác khác đổi ngay.
-->
<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { provideTabHost } from "../../shell/tab-host";
  import { isComposing } from "../../ui/overlay/keyboard";
  import type { MenuItem } from "../../ui/overlay/menu";
  import type { FocusRegion } from "./focus-region";
  import FrameArea from "./FrameArea.svelte";
  import {
    CELL_COUNT,
    effectiveLayout,
    STRIP_HEIGHT,
    type FrameGap,
    type LayoutId,
    type LayoutRatios,
    type Size,
  } from "./layout";
  import PagePlaceholder from "./PagePlaceholder.svelte";
  import type {
    DocPicker,
    MainReopener,
    StudioPageEntry,
    StudioStories,
    StudioView,
    TabCommand,
  } from "./sources";
  import {
    activateTab,
    activeTab,
    closeMark,
    closeTab,
    documentName,
    findDoc,
    findFrame,
    findMain,
    isWritable,
    mainInOtherTab,
    nextLayout,
    openFrame,
    openFrameInNewTab,
    openTab,
    openView,
    planMark,
    planFrame,
    renameTab,
    replaceableFrame,
    replaceFrame,
    revealFrame,
    selectChild,
    setFrameGap,
    setLayout,
    setMain,
    setRatios,
    showWriting,
    stepTab,
    swapFrame,
    tabHoldsMain,
    takeEdit,
    type Frame,
    type NewFrame,
    type NoRoomReason,
    type StudioTab,
    type SpaceChange,
    type Workspace,
  } from "./tabs";
  import type { StripMenu } from "./strip-menu";
  import TabStrip from "./TabStrip.svelte";

  interface Props {
    space: Workspace;
    onspace: (next: Workspace) => void;
    // `change` có thể được tính lại trên không gian mới hơn. Trả `false` khi thao tác không thành.
    request: (change: SpaceChange) => Promise<boolean>;
    close: (change: SpaceChange) => Promise<boolean>;
    // Thân khung; hai tham số sau: khung đang sửa được, khung đang thấy trên màn.
    body: Snippet<[Frame, boolean, boolean]>;
    // Thanh chung trên mọi khung, chỉ có ở tab chứa khung (A0 `.fbar`).
    toolbar?: Snippet;
    // Nút về, đứng đầu dải tab, và lệnh thêm vào menu ⋯ của dải (phiếu P-F63).
    // `crowded`: không còn ô trống nào trên màn để mở lại khung Chính.
    before?: Snippet<[boolean]>;
    menu?: StripMenu;
    // Dải báo giữa các thanh trên cùng và khung viết; nơi dùng không vẽ gì thì không chiếm chỗ.
    notices?: Snippet;
    // Chân khung (A0 `.ff`).
    foot?: Snippet<[Frame]>;
    // Lệnh riêng ở đầu khung, đứng trước nút đổi chỗ và đóng.
    frameCommands?: Snippet<[Frame]>;
    // Khung vừa đóng. Trả `true` khi nơi dùng đã đặt tiêu điểm, như về hàng đã mở nó.
    onclosed?: (frame: Frame) => boolean;
    // Khung đang chờ nhận quyền sửa; trong lúc đó khung cũ hiện chỉ đọc để tác giả còn đổi ý.
    moving?: string | null;
    // Tài liệu mở được vào ô trống.
    documents: readonly NewFrame[];
    // Nút chọn tài liệu khác ở ô trống; không có thì ô trống chỉ có `documents`.
    picker?: DocPicker;
    // Có khi không gian không còn khung Chính: ô trống mở lại khung Chính thay cho `documents`.
    reopen?: MainReopener;
    // Nơi dùng giữ khoảng cách khung ngoài không gian (P-F10); không có thì đổi thẳng trong không gian.
    onframegap?: (frameGap: FrameGap) => void;
    // Mọi màn mở được thành tab, theo thứ tự hiện ở ＋.
    views: readonly StudioView[];
    // Màn không có ở ＋ lúc này; tab đang mở của nó vẫn hiện (phiếu P-E99).
    unavailable?: ReadonlySet<string>;
    stories?: StudioStories;
    pages?: readonly StudioPageEntry[];
    bareSingle?: boolean;
    readOnly?: boolean;
    behind?: (frameId: string) => boolean;
    // Các vùng ngoài thành phần này mà F6 đi qua: trước dải tab và sau các khung, theo thứ tự.
    regionsBefore?: readonly FocusRegion[];
    regionsAfter?: readonly FocusRegion[];
    // Tập trung: khung duy nhất còn hiện, dải tab cất đi (P-E87).
    solo?: string | null;
    // Thoát Tập trung, xong mới chạy việc cần dải tab hay nhiều khung.
    onleavesolo?: () => Promise<void>;
  }

  let {
    space,
    onspace,
    request,
    close,
    body,
    toolbar,
    before,
    menu,
    notices,
    foot,
    frameCommands,
    onclosed,
    moving = null,
    documents,
    picker,
    reopen,
    onframegap,
    views,
    unavailable = new Set(),
    stories = { current: null, titleOf: () => null },
    pages = [],
    bareSingle = false,
    readOnly = false,
    behind,
    regionsBefore = [],
    regionsAfter = [],
    solo = null,
    onleavesolo,
  }: Props = $props();

  provideTabHost();

  const NEW_TAB = "new";

  type Prompt =
    | { readonly kind: "close_tab"; readonly tabId: string }
    | { readonly kind: "set_main"; readonly frameId: string }
    | {
        readonly kind: "no_room";
        readonly tabId: string;
        readonly frame: NewFrame;
        readonly reason: NoRoomReason;
      };

  let prompt = $state.raw<Prompt | null>(null);
  let root = $state<HTMLElement>();
  let strip = $state<{ rename(tabId: string): void }>();
  let panels = $state<HTMLElement>();
  let areaWidth = $state(0);
  let areaHeight = $state(0);
  // Tiêu điểm chờ hộp hỏi đóng hẳn, vì `Dialog` trả tiêu điểm về chỗ cũ ở bước cuối.
  let afterPrompt: (() => void) | null = null;

  const uid = $props.id();
  const panelId = (tabId: string) => `${uid}-${tabId}`;

  const current = $derived(activeTab(space));
  // Cửa sổ hẹp gộp các ô thành một: khung Phụ còn lại chiếm cả ô, nên lối mở lại khung Chính đứng ở hàng tab (P-F39).
  const crowded = $derived(
    current.viewId === null &&
      current.frames.length >=
        CELL_COUNT[
          effectiveLayout(
            current.layout,
            { width: areaWidth, height: areaHeight },
            space.frameGap,
          )
        ],
  );

  const offered = $derived(views.filter(({ id }) => !unavailable.has(id)));
  const openItems = $derived<readonly MenuItem[]>([
    {
      id: NEW_TAB,
      label: t("studio_tabs.menu.new_tab"),
      shortcut: t("studio_tabs.key.new_tab"),
    },
    ...offered.map((view, index) => ({
      id: view.id,
      label: t(view.titleKey),
      heading: index === 0 ? t("studio_tabs.menu.full_space") : undefined,
    })),
    ...pages.map((page, index) => ({
      id: page.id,
      label: t(page.titleKey),
      heading: index === 0 ? t("studio_tabs.menu.app_pages") : undefined,
    })),
  ]);

  function tabName(tab: StudioTab): string {
    if (tab.customName !== null) return tab.customName;
    const page = [...views, ...pages].find(({ id }) => id === tab.viewId);
    if (page) {
      const name = t(page.titleKey);
      const story =
        tab.storyId !== null &&
        space.tabs.some((other) => other !== tab && other.viewId === tab.viewId)
          ? stories.titleOf(tab.storyId)
          : null;
      return story === null
        ? name
        : t("studio_tabs.tab.view_of_story", { view: name, story });
    }
    const name = documentName(tab);
    if (name !== null) return name;
    return tab.number === null || tab.number === 1
      ? t("studio_tabs.tab.untitled")
      : t("studio_tabs.tab.untitled_number", { number: tab.number });
  }

  function toggleGap(): void {
    const next = space.frameGap === "gap" ? "line" : "gap";
    if (onframegap) onframegap(next);
    else update(setFrameGap(space, next));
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
      // Thân khung có phím riêng, như ← → của So sánh, thì tiêu điểm vào thẳng đó.
      cell?.querySelector<HTMLElement>("[data-frame-focus]") ??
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

  // Vào vùng viết từ ngoài: khung đang sửa, không khung nào sửa được thì khung vừa xem.
  export function focusWriting(viewedId: string | null): void {
    const cells = visibleCells();
    focusCell(
      cells.find((cell) =>
        cell.querySelector('.ProseMirror[contenteditable="true"]'),
      ) ??
        cells.find((cell) => cell.dataset.frame === viewedId) ??
        cells[0],
    );
  }

  // F6: thanh điều hướng → dải tab → thanh định dạng → từng khung → cột công cụ → thanh trạng thái (T2, L3 §10).
  function stepRegion(step: 1 | -1): void {
    const focused = root?.ownerDocument.activeElement ?? null;
    const outer = ({ root: find, stop }: FocusRegion) => {
      const region = find();
      const target =
        region && !region.closest("[inert]") ? stop(region) : undefined;
      return region && target
        ? [
            {
              holds: region.contains(focused),
              enter: () => target.focus({ preventScroll: true }),
            },
          ]
        : [];
    };
    const inner = (selector: string, stop: string) =>
      outer({
        root: () => root?.querySelector<HTMLElement>(selector),
        stop: (region) => region.querySelector<HTMLElement>(stop),
      });
    const before = regionsBefore.flatMap(outer);
    const regions = [
      ...before,
      ...inner("[data-tab-strip]", '[aria-selected="true"]'),
      ...inner("[data-toolbar]", '[tabindex="0"]'),
      ...inner("[data-panel]:not([inert]) [data-writing-spot]", "button"),
      ...visibleCells().map((cell) => ({
        holds: cell.contains(focused),
        enter: () => focusCell(cell),
      })),
      ...regionsAfter.flatMap(outer),
    ];
    const held = regions.findIndex(({ holds }) => holds);
    // Focus ở ngoài mọi vùng thì tính như ở dải tab.
    const at = held < 0 ? before.length : held;
    regions[(at + step + regions.length) % regions.length]?.enter();
  }

  function update(next: Workspace, focus?: () => void): void {
    onspace(next);
    if (focus) void tick().then(focus);
  }

  // Thao tác chờ lưu: chỉ đưa tiêu điểm khi đã thành.
  function settled(done: Promise<boolean>, focus: () => void): void {
    void done.then(async (changed) => {
      if (!changed) return;
      await tick();
      focus();
    });
  }

  const requestEdit = (frameId: string) => {
    if (readOnly) return;
    settled(
      request((now) => takeEdit(now, frameId)),
      () => focusFrame(frameId),
    );
  };

  function ask(next: Prompt, onleave: (() => void) | null = null): void {
    prompt = next;
    afterPrompt = onleave;
  }

  // Như `update`; đang có hộp hỏi thì đóng hộp trước, tiêu điểm chờ hộp đóng hẳn.
  function settle(next: Workspace, focus: () => void): void {
    if (!prompt) {
      update(next, focus);
      return;
    }
    prompt = null;
    afterPrompt = focus;
    update(next);
  }

  // ---------- thao tác ----------

  function requestCloseTab(tabId: string): void {
    const tab = space.tabs.find((item) => item.id === tabId);
    if (!tab) return;
    if (tabHoldsMain(tab)) ask({ kind: "close_tab", tabId });
    else {
      const only = tab.frames.length === 1 ? tab.frames[0] : undefined;
      settled(
        close((now) =>
          only?.snapshot && tab.customName === null
            ? closeMark(now, only.id)
            : closeTab(now, tabId),
        ),
        () => focusAfterClose(only),
      );
    }
  }

  function focusAfterClose(frame: Frame | undefined): void {
    if (!frame || !onclosed?.(frame)) focusContent();
  }

  export function requestCloseFrame(frameId: string): void {
    const frame = findFrame(space, frameId)?.frame;
    settled(
      close((now) => closeMark(now, frameId)),
      () => focusAfterClose(frame),
    );
  }

  function requestMain(frameId: string): void {
    const frame = findFrame(space, frameId)?.frame;
    if (readOnly || frame?.role !== "side" || !isWritable(frame)) return;
    if (mainInOtherTab(space, frameId)) ask({ kind: "set_main", frameId });
    else {
      settled(
        request((now) => setMain(now, frameId)),
        () => focusFrame(frameId),
      );
    }
  }

  function confirmPrompt(): void {
    const asked = prompt;
    if (!asked) return;
    if (asked.kind === "no_room") {
      showDoc(openFrameInNewTab(space, asked.frame), asked.frame);
      return;
    }
    prompt = null;
    if (asked.kind === "close_tab") {
      const done = close((now) => closeTab(now, asked.tabId));
      afterPrompt = () => settled(done, focusContent);
    } else {
      const done = request((now) => setMain(now, asked.frameId));
      afterPrompt = () => settled(done, () => focusFrame(asked.frameId));
    }
  }

  function replaceSide(): void {
    if (prompt?.kind !== "no_room" || !replaceable) return;
    const { frame } = prompt;
    showDoc(replaceFrame(space, replaceable.id, frame), frame);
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
    if (id === NEW_TAB) {
      update(openTab(space), focusContent);
      return;
    }
    const view = views.find((item) => item.id === id);
    update(
      openView(space, id, view?.needsStory ? stories.current : null),
      focusContent,
    );
  }

  // Bảng lệnh mở màn như ＋ (phiếu P-E99).
  export const showView = (id: string): void => openPage(id);

  const viewParams = (tab: StudioTab) =>
    new URLSearchParams(tab.storyId === null ? {} : { story: tab.storyId });

  // Đọc thẳng từ DOM: `ResizeObserver` báo chậm hơn cửa sổ một nhịp.
  export const areaSize = (): Size => ({
    width: panels?.clientWidth ?? 0,
    height: panels?.clientHeight ?? 0,
  });

  function showDoc(next: Workspace, doc: NewFrame, frameId?: string): void {
    const { docId, snapshot, screen } = doc;
    const opened = frameId ?? findDoc(next, docId, snapshot, screen)?.frame.id;
    if (!opened) return;
    settle(revealFrame(next, opened, areaSize()), () => {
      // Màn mở ra để đọc cạnh bài: đang đứng trong một khung còn thấy thì viết tiếp được ngay (P-F15).
      if (!screen || !holdsFocus()) focusFrame(opened);
    });
  }

  function holdsFocus(): boolean {
    const cell =
      root?.ownerDocument.activeElement?.closest<HTMLElement>("[data-frame]");
    return cell != null && cell.closest("[inert]") === null;
  }

  // Cửa vào chung của mọi lối mở khung phụ (phiếu P-B99): Doc trong `documents`, khung mốc hoặc khung chứa màn. Không đủ
  // chỗ thì hỏi.
  // Hủy hộp hỏi thì tiêu điểm về phần tử đã gọi; `address` không có phần tử gọi nên về khung đang sửa.
  export function requestFrame(
    doc: NewFrame,
    from: "control" | "address" = "control",
  ): void {
    const { docId, snapshot, screen } = doc;
    const plan = snapshot
      ? planMark(space, docId, areaSize(), snapshot)
      : planFrame(space, docId, areaSize(), snapshot, screen);
    if (plan.kind === "ask") {
      const { tabId, reason } = plan;
      // Gọi «@» lần nữa thì hồ sơ mới thay hồ sơ vừa gọi, không hỏi (chủ dự án 31/12 22:03, đổi A1.2 #116).
      const earlier =
        doc.openedBy === "mention"
          ? space.tabs
              .find(({ id }) => id === tabId)
              ?.frames.find(({ openedBy }) => openedBy === "mention")
          : undefined;
      if (earlier) {
        showDoc(replaceFrame(space, earlier.id, doc), doc);
        return;
      }
      ask(
        { kind: "no_room", tabId, frame: doc, reason },
        from === "address" ? focusContent : null,
      );
    } else if (plan.kind === "open") {
      const { tabId, layout } = plan;
      showDoc(openFrame(setLayout(space, tabId, layout), tabId, doc), doc);
    } else if (plan.kind === "new_tab") {
      showDoc(openFrameInNewTab(space, doc), doc);
    } else {
      showDoc(space, doc, plan.frameId);
    }
  }

  function arrange(next: Workspace): void {
    const focused = focusedFrameId();
    update(next, () => {
      // Khung đang có tiêu điểm có thể vừa vào tab con bị ẩn; phím tắt kế tiếp vẫn cần một chỗ đứng.
      if (focused) focusFrame(focused);
      if (!focusedFrameId()) focusContent();
    });
  }

  function cycleLayout(): void {
    arrange(nextLayout(space, current.id));
  }

  // Lệnh của Bảng lệnh (phiếu P-B96): đúng việc của nút hay phím cùng tên, kể cả hộp hỏi. `frameId` là khung có tiêu
  // điểm lúc mở Bảng lệnh.
  export function runCommand(
    command: TabCommand,
    frameId: string | null,
  ): void {
    if (typeof command === "object") {
      arrange(setLayout(space, current.id, command.layout));
      return;
    }
    switch (command) {
      case "next_layout":
        return cycleLayout();
      case "new_tab":
        return openPage(NEW_TAB);
      case "close_tab":
        return requestCloseTab(current.id);
      case "rename_tab":
        return strip?.rename(current.id);
      case "make_main":
        if (frameId) requestMain(frameId);
        return;
      case "swap": {
        const cells = visibleCells().length;
        if (frameId && cells > 1) swap(frameId, cells);
        return;
      }
    }
  }

  // ---------- phím tắt (L3 mục 10) ----------

  // Số lấy theo phím vật lý: bố cục bàn phím Việt gõ chữ ở hàng phím số.
  function tabNumber(event: KeyboardEvent): number | null {
    const digit = /^(?:Digit|Numpad)([1-9])$/.exec(event.code)?.[1];
    return digit ? Number(digit) : null;
  }

  // Phím cần dải tab, đầu khung hay nhiều khung thì ra khỏi Tập trung trước.
  const outsideSolo = (run: () => void) => () => {
    if (solo === null || !onleavesolo) run();
    else void onleavesolo().then(run);
  };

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
      if (key === "m")
        return outsideSolo(() => {
          if (frameId) requestMain(frameId);
        });
      if (key === "e") {
        return () => frameId && requestEdit(frameId);
      }
      return null;
    }
    if (key === "t") return outsideSolo(() => openPage(NEW_TAB));
    if (key === "w") return () => requestCloseTab(current.id);
    if (key === "\\" || event.code === "Backslash")
      return outsideSolo(cycleLayout);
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
    // Bộ gõ đang ghép chữ, hộp hỏi đang mở hoặc menu đang mở thì phím thuộc về chúng. Hộp của một màn có thể không giữ
    // focus, ví dụ khi nút vừa bấm mờ đi.
    if (isComposing(event) || prompt || dialogOpen()) return;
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

  const dialogOpen = () =>
    root?.ownerDocument.querySelector("dialog[open]") != null;

  // Esc ở gốc một màn trả focus về tab của nó trên dải, không đóng tab (phiếu P-E99). Hộp, menu và form của màn tự nhận
  // Esc trước; phím giữ lì sau khi đóng hộp không tính.
  function onEscape(event: KeyboardEvent): void {
    if (event.key !== "Escape" || event.defaultPrevented || event.repeat)
      return;
    if (isComposing(event) || prompt || current.viewId === null) return;
    const { target } = event;
    const page = root?.ownerDocument;
    if (
      dialogOpen() ||
      page?.querySelector('[aria-haspopup][aria-expanded="true"]')
    )
      return;
    // Esc trong ô tìm còn chữ là xóa chữ.
    if (
      target instanceof HTMLInputElement &&
      target.type === "search" &&
      target.value !== ""
    )
      return;
    if (
      target === page?.body ||
      (target instanceof Element && panel()?.contains(target))
    )
      root
        ?.querySelector<HTMLElement>('[data-tab-strip] [aria-selected="true"]')
        ?.focus();
  }

  const replaceable = $derived(
    prompt?.kind === "no_room" ? replaceableFrame(space, prompt.tabId) : null,
  );

  // Vì sao nút Thay mờ; null khi thay được.
  const replaceBlocked = $derived.by(() => {
    if (prompt?.kind !== "no_room" || replaceable) return null;
    const { tabId } = prompt;
    const tab = space.tabs.find(({ id }) => id === tabId);
    return tab?.frames.some(({ role }) => role !== "main")
      ? t("studio_tabs.no_room.side_editing")
      : t("studio_tabs.no_room.no_side");
  });

  const promptText = $derived.by(() => {
    if (prompt?.kind === "no_room") {
      return {
        title: t("studio_tabs.no_room.title"),
        confirm: t("studio_tabs.no_room.new_tab"),
        cancel: t("studio_tabs.no_room.cancel"),
        lines: [
          t(`studio_tabs.no_room.${prompt.reason}`),
          ...(replaceBlocked ? [replaceBlocked] : []),
        ],
      };
    }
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
      cancel: t("studio_tabs.dialog.cancel"),
      lines: lines[prompt.kind](),
    };
  });
</script>

{#snippet stripStart()}{@render before?.(crowded)}{/snippet}

<svelte:window onkeydowncapture={onKeydown} onkeydown={onEscape} />

<div class="studio" bind:this={root} style:--strip-height={`${STRIP_HEIGHT}px`}>
  <div class="strip-slot" class:tucked={solo !== null} inert={solo !== null}>
    <TabStrip
      bind:this={strip}
      {space}
      area={{ width: areaWidth, height: areaHeight }}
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
      ongap={toggleGap}
      before={before && stripStart}
      {menu}
    />
  </div>

  {#if toolbar && current.viewId === null}
    <div class="toolbar" data-toolbar>{@render toolbar()}</div>
  {/if}

  {@render notices?.()}

  <div
    class="panels"
    bind:this={panels}
    bind:clientWidth={areaWidth}
    bind:clientHeight={areaHeight}
  >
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
            {documents}
            {picker}
            {reopen}
            {body}
            {foot}
            commands={frameCommands}
            {moving}
            active={shown}
            {bareSingle}
            {readOnly}
            {behind}
            solo={shown ? solo : null}
            onratios={(layout: LayoutId, ratios: LayoutRatios | null) =>
              update(setRatios(space, tab.id, layout, ratios))}
            onchild={(frameId: string, cellCount: number) =>
              update(selectChild(space, frameId, cellCount))}
            onopen={(doc: NewFrame) => requestFrame(doc)}
            onmain={requestMain}
            onedit={requestEdit}
            onswap={swap}
            onclose={requestCloseFrame}
          />
        {:else}
          {@const view = views.find(({ id }) => id === tab.viewId)}
          {@const page = pages.find(({ id }) => id === tab.viewId)}
          <div class="view" tabindex="-1" data-cell="0" role="group">
            {#if view}
              <view.component
                params={viewParams(tab)}
                onback={() => update(showWriting(space), focusContent)}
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
      // Esc và × báo trước khi hộp đóng; sự kiện `close` báo lần nữa, lúc đó mới đặt tiêu điểm được.
      if (prompt) {
        prompt = null;
        return;
      }
      const focus = afterPrompt;
      afterPrompt = null;
      if (focus) void tick().then(focus);
    }
  }
  title={promptText?.title ?? ""}
  size={prompt?.kind === "no_room" ? "medium" : "confirm"}
>
  {#each promptText?.lines ?? [] as line (line)}
    <p>{line}</p>
  {/each}
  {#snippet footer()}
    <Button label={promptText?.cancel ?? ""} onclick={() => (prompt = null)} />
    {#if prompt?.kind === "no_room"}
      <Button
        label={t("studio_tabs.no_room.replace")}
        disabled={!replaceable}
        onclick={replaceSide}
      />
    {/if}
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

  .strip-slot {
    display: contents;
  }

  /* Cất mà không gỡ: vẫn đo được nên hiện lại đúng như trước. */
  .strip-slot.tucked {
    display: block;
    position: absolute;
    inset-inline: 0;
    visibility: hidden;
  }

  .toolbar {
    flex: none;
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
