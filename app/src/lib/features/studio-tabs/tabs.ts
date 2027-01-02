// Mô hình tab và khung soạn thảo (phiếu P-B63; L3 mục 4–7). Hàm thuần, không phụ thuộc Svelte:
// mỗi thao tác nhận không gian cũ và trả không gian mới, để phiếu nối Doc thật dùng lại nguyên.
// Hai điều luôn đúng sau mọi thao tác: tối đa một khung Chính trong cả không gian; quyền sửa là một
// trường duy nhất (`editFrameId`) nên không thể có hai khung cùng sửa được.
import type { ContextId } from "../../types/gen/ContextId";
import type { StoryId } from "../../types/gen/StoryId";
import {
  CELL_COUNT,
  LAYOUT_IDS,
  effectiveLayout,
  layoutFits,
  compareFits,
  placeFrames,
  type FrameGap,
  type LayoutId,
  type LayoutRatios,
  type Size,
} from "./layout";

export type FrameRole = "main" | "side" | "doc";

// Khung chỉ đọc mở một mốc, hoặc hai mốc cạnh nhau (phiếu P-E25). Khóa bằng Doc cộng mốc, nên không tính vào luật
// «một Doc một khung».
export interface FrameSnapshot {
  readonly revisionId: string;
  // Mốc sau khi so sánh; null là chỉ xem một mốc.
  readonly compareWith: string | null;
  // Tên phiên bản hay cặp phiên bản, đứng sau tên Doc ở đầu khung.
  readonly name: string;
  // Tên tác giả gõ cho phiên bản, đứng cuối `name`: đầu khung hẹp thì phần này co được, số bản thì không.
  readonly note?: string;
  // Hàng của cột Phiên bản đã mở khung, để trả focus khi đóng.
  readonly opener?: { readonly versionId: string; readonly command: string };
}

// Khung chứa một màn chỉ đọc thay cho Doc, ví dụ hồ sơ Wiki (phiếu P-F15). Mã màn ở sổ đăng ký và tham số dạng chữ là
// đủ để dựng lại khung.
export interface FrameScreen {
  readonly id: string;
  readonly params: Readonly<Record<string, string>>;
}

// Nơi mở một khung chỉ để xem. Lượt mở sau từ cùng nơi dùng lại đúng khung đó (phiếu P-F39).
export type FrameOpener = "search" | "mention";

// Khung `main`, `side` chứa bản thảo; `doc` là tài liệu, không nhận quyền sửa và không đổi vai trò (L3 mục 4).
export interface Frame {
  readonly id: string;
  // Rỗng khi khung chứa màn.
  readonly docId: string;
  // Ngữ cảnh của Doc thật (P-B95); bản mẫu không có.
  readonly contextId?: ContextId;
  // Tên tài liệu, dùng làm tên tab khi tác giả chưa đặt.
  readonly title: string;
  // Nhãn đủ ở đầu khung, ví dụ «Chương 12 · Cầu Bến Gió».
  readonly label: string;
  readonly role: FrameRole;
  // Có thì khung hiện mốc này: vai trò là `side` nhưng không bao giờ nhận quyền sửa hay thành khung Chính (P-F69).
  readonly snapshot?: FrameSnapshot;
  // Có thì khung chứa màn này, vai trò luôn là `doc`.
  readonly screen?: FrameScreen;
  // Chỉ sống trong phiên app, mất khi khung nhận quyền sửa.
  readonly openedBy?: FrameOpener;
  // Mốc cũ của một kết quả Tìm kiếm (phiếu P-F39): khung khóa bằng Doc cộng mốc và chỉ đọc như khung mốc, nhưng vẫn
  // là khung bài để tô được đoạn khớp.
  readonly oldRevision?: string;
  // Bài đang viết mà khung này đã thay chỗ để xem bài khác; sửa bài đang xem thì mất (phiếu P-F39, ca 11d đến 11h).
  readonly standsFor?: DocRef;
  // Có khi mở khung này đã chia tab: đóng khung thì tab về bố cục cũ, trừ khi tác giả đã đổi bố cục. Chỉ sống trong
  // phiên app.
  readonly split?: { readonly before: LayoutId; readonly opened: LayoutId };
}

export interface DocRef {
  readonly docId: string;
  readonly contextId?: ContextId;
}

// Khung nhận được quyền sửa và làm khung Chính được.
export const isWritable = (frame: Frame): boolean =>
  frame.role !== "doc" && !frame.snapshot && frame.oldRevision === undefined;

export type NewFrame = Omit<Frame, "id" | "role"> & {
  readonly role: "side" | "doc";
};

export interface ChildChoice {
  readonly frameId: string;
  // Số ô lúc tác giả chọn; null là chọn cho mọi số ô (tới một khung từ ngoài Soạn thảo).
  readonly cellCount: number | null;
}

export interface StudioTab {
  readonly id: string;
  // Tên tác giả đặt; null thì theo tên tài liệu.
  readonly customName: string | null;
  // Số trong tên «Tab mới 2» của tab trống, cấp một lần và giữ suốt đời tab (phiếu P-F10); null khi tab chưa từng
  // trống.
  readonly number: number | null;
  // Màn chiếm cả tab (Timeline, Tìm kiếm…); null là tab chứa khung.
  readonly viewId: string | null;
  // Truyện của màn, giữ suốt đời tab (phiếu P-E99); null khi màn không theo Truyện nào.
  readonly storyId: StoryId | null;
  readonly layout: LayoutId;
  readonly frames: readonly Frame[];
  // Chỉ có tỷ lệ của bố cục đã kéo; thiếu nghĩa là tỷ lệ đầu.
  readonly ratios: Readonly<Partial<Record<LayoutId, LayoutRatios>>>;
  // Tab con tác giả chọn ở ô cuối.
  readonly child: ChildChoice | null;
}

export interface Workspace {
  readonly tabs: readonly StudioTab[];
  readonly activeId: string;
  readonly editFrameId: string | null;
  readonly frameGap: FrameGap;
  // Số cấp ID kế tiếp cho tab và khung.
  readonly seq: number;
}

// Một thao tác trên không gian, tính lại được khi không gian đổi trong lúc chờ.
export type SpaceChange = (space: Workspace) => Workspace;

export interface FramePlace {
  readonly tab: StudioTab;
  readonly frame: Frame;
}

// L3 mục 4: mỗi tab tối đa ba khung.
export const MAX_FRAMES = 3;

function emptyTab(id: string, number: number | null): StudioTab {
  return {
    id,
    customName: null,
    number,
    viewId: null,
    storyId: null,
    layout: "col2",
    frames: [],
    ratios: {},
    child: null,
  };
}

// Số nhỏ nhất chưa tab nào giữ.
function freeNumber(tabs: readonly StudioTab[]): number {
  const taken = new Set(tabs.map((tab) => tab.number));
  let number = 1;
  while (taken.has(number)) number += 1;
  return number;
}

export function createWorkspace(): Workspace {
  return {
    tabs: [emptyTab("t1", 1)],
    activeId: "t1",
    editFrameId: null,
    frameGap: "gap",
    seq: 2,
  };
}

export function activeTab(space: Workspace): StudioTab {
  // Không gian luôn còn ít nhất một tab và `activeId` luôn trỏ tới tab đang có.
  return space.tabs.find((tab) => tab.id === space.activeId) ?? space.tabs[0];
}

export function findFrame(
  space: Workspace,
  frameId: string,
): FramePlace | null {
  for (const tab of space.tabs) {
    const frame = tab.frames.find((item) => item.id === frameId);
    if (frame) return { tab, frame };
  }
  return null;
}

const sameSnapshot = (a?: FrameSnapshot, b?: FrameSnapshot) =>
  a?.revisionId === b?.revisionId && a?.compareWith === b?.compareWith;

const screenKey = (screen?: FrameScreen) =>
  screen && JSON.stringify([screen.id, Object.entries(screen.params).sort()]);
const sameScreen = (a?: FrameScreen, b?: FrameScreen) =>
  screenKey(a) === screenKey(b);

// Một Doc chỉ ở một khung trong cả không gian (N6); khung mốc tìm bằng cả mốc, khung màn bằng cả màn.
export function findDoc(
  space: Workspace,
  docId: string,
  snapshot?: FrameSnapshot,
  screen?: FrameScreen,
): FramePlace | null {
  for (const tab of space.tabs) {
    const frame = tab.frames.find(
      (item) =>
        item.docId === docId &&
        item.oldRevision === undefined &&
        sameSnapshot(item.snapshot, snapshot) &&
        sameScreen(item.screen, screen),
    );
    if (frame) return { tab, frame };
  }
  return null;
}

export function findMain(space: Workspace): FramePlace | null {
  for (const tab of space.tabs) {
    const frame = tab.frames.find((item) => item.role === "main");
    if (frame) return { tab, frame };
  }
  return null;
}

function patchTab(
  space: Workspace,
  tabId: string,
  patch: Partial<StudioTab>,
): Workspace {
  return {
    ...space,
    tabs: space.tabs.map((tab) =>
      tab.id === tabId ? { ...tab, ...patch } : tab,
    ),
  };
}

// Tên tab khi tác giả chưa đặt: khung Chính, không có thì khung đầu. Tab trống trả null để nơi dùng điền chữ.
export function documentName(tab: StudioTab): string | null {
  const source =
    tab.frames.find((frame) => frame.role === "main") ?? tab.frames[0];
  return source?.title ?? null;
}

// ---------- tab ----------

export function openTab(space: Workspace): Workspace {
  const id = `t${space.seq}`;
  return {
    ...space,
    tabs: [...space.tabs, emptyTab(id, freeNumber(space.tabs))],
    activeId: id,
    seq: space.seq + 1,
  };
}

// Mỗi cặp màn và Truyện một tab: đang mở thì chuyển tới.
export function openView(
  space: Workspace,
  viewId: string,
  storyId: StoryId | null = null,
): Workspace {
  const opened = space.tabs.find(
    (tab) => tab.viewId === viewId && tab.storyId === storyId,
  );
  if (opened) return { ...space, activeId: opened.id };
  const next = openTab(space);
  return patchTab(next, next.activeId, {
    viewId,
    storyId,
    layout: "one",
    number: null,
  });
}

// Về tab có khung đang sửa, không khung nào đang sửa thì tab có khung Chính, rồi tab có khung bất kỳ.
export function showWriting(space: Workspace): Workspace {
  const place =
    (space.editFrameId === null ? null : findFrame(space, space.editFrameId)) ??
    findMain(space);
  const tab = place?.tab ?? space.tabs.find(({ frames }) => frames.length > 0);
  return tab ? { ...space, activeId: tab.id } : space;
}

export function activateTab(space: Workspace, tabId: string): Workspace {
  return space.tabs.some((tab) => tab.id === tabId)
    ? { ...space, activeId: tabId }
    : space;
}

// Ctrl+Tab đi vòng.
export function stepTab(space: Workspace, step: 1 | -1): Workspace {
  const count = space.tabs.length;
  const index = space.tabs.findIndex((tab) => tab.id === space.activeId);
  const next = space.tabs[(index + step + count) % count];
  return next ? { ...space, activeId: next.id } : space;
}

// Quyền sửa sau khi vài khung vừa đóng: đóng khung Chính thì không khung nào giữ (hợp đồng P-B63);
// đóng khung khác đang giữ quyền thì quyền về khung Chính (A0, thao tác Đóng khung).
function settleEdit(before: Workspace, after: Workspace): Workspace {
  const main = findMain(after);
  if (findMain(before) && !main) return { ...after, editFrameId: null };
  if (after.editFrameId && !findFrame(after, after.editFrameId)) {
    return { ...after, editFrameId: main?.frame.id ?? null };
  }
  return after;
}

// Nơi dùng hỏi trước khi tab giữ khung Chính (`tabHoldsMain`). Đóng tab cuối thì còn một tab trống.
export function closeTab(space: Workspace, tabId: string): Workspace {
  const index = space.tabs.findIndex((tab) => tab.id === tabId);
  if (index < 0) return space;
  const rest = space.tabs.filter((tab) => tab.id !== tabId);
  let next: Workspace;
  if (rest.length === 0) {
    next = openTab({ ...space, tabs: [] });
  } else {
    const neighbour = rest[Math.min(index, rest.length - 1)];
    next = {
      ...space,
      tabs: rest,
      activeId: space.activeId === tabId ? neighbour.id : space.activeId,
    };
  }
  return settleEdit(space, next);
}

export function tabHoldsMain(tab: StudioTab): boolean {
  return tab.frames.some((frame) => frame.role === "main");
}

// Tên rỗng hoặc chỉ có dấu cách nghĩa là dùng lại tên tài liệu.
export function renameTab(
  space: Workspace,
  tabId: string,
  name: string,
): Workspace {
  return patchTab(space, tabId, { customName: name.trim() || null });
}

// ---------- bố cục ----------

export function setLayout(
  space: Workspace,
  tabId: string,
  layout: LayoutId,
): Workspace {
  const tab = space.tabs.find((item) => item.id === tabId);
  return tab && tab.viewId === null
    ? patchTab(space, tabId, { layout })
    : space;
}

export function nextLayout(space: Workspace, tabId: string): Workspace {
  const tab = space.tabs.find((item) => item.id === tabId);
  if (!tab) return space;
  const index = LAYOUT_IDS.indexOf(tab.layout);
  const next = LAYOUT_IDS[(index + 1) % LAYOUT_IDS.length];
  return setLayout(space, tabId, next);
}

// `ratios` null đưa bố cục về tỷ lệ đầu.
export function setRatios(
  space: Workspace,
  tabId: string,
  layout: LayoutId,
  ratios: LayoutRatios | null,
): Workspace {
  const tab = space.tabs.find((item) => item.id === tabId);
  if (!tab) return space;
  const next = { ...tab.ratios };
  if (ratios) next[layout] = ratios;
  else delete next[layout];
  return patchTab(space, tabId, { ratios: next });
}

export function setFrameGap(space: Workspace, frameGap: FrameGap): Workspace {
  return { ...space, frameGap };
}

// ---------- khung ----------

// Đặt một tài liệu vào ô trống kế tiếp. Khung mới chỉ đọc; tab đủ ba khung hoặc tab toàn màn thì giữ nguyên.
export function openFrame(
  space: Workspace,
  tabId: string,
  frame: NewFrame,
): Workspace {
  const tab = space.tabs.find((item) => item.id === tabId);
  if (!tab || tab.viewId !== null || tab.frames.length >= MAX_FRAMES) {
    return space;
  }
  const id = `f${space.seq}`;
  return {
    ...patchTab(space, tabId, {
      frames: [...tab.frames, { ...frame, id }],
    }),
    seq: space.seq + 1,
  };
}

export function closeFrame(space: Workspace, frameId: string): Workspace {
  const place = findFrame(space, frameId);
  if (!place) return space;
  const frames = place.tab.frames.filter((frame) => frame.id !== frameId);
  // Tab mang tên tài liệu từ lúc mở vừa thành tab trống: lúc này mới cần số.
  const number =
    place.tab.number ?? (frames.length === 0 ? freeNumber(space.tabs) : null);
  const { split } = place.frame;
  const layout =
    split?.opened === place.tab.layout ? split.before : place.tab.layout;
  return settleEdit(
    space,
    patchTab(space, place.tab.id, { frames, number, layout }),
  );
}

// Đóng khung; tab mở riêng cho một mốc hay So sánh thì đóng theo và về tab có Doc của nó, để viết tiếp được ngay thay vì
// đứng ở tab trống (P-F69). Tab tác giả đã đặt tên thì giữ.
export function closeMark(space: Workspace, frameId: string): Workspace {
  const place = findFrame(space, frameId);
  if (!place) return space;
  const { tab, frame } = place;
  if (!frame.snapshot || tab.frames.length > 1 || tab.customName !== null)
    return closeFrame(space, frameId);
  const next = closeTab(space, tab.id);
  const home = findDoc(next, frame.docId);
  return home && space.activeId === tab.id
    ? activateTab(next, home.tab.id)
    : next;
}

// Đổi chỗ với khung đang thấy đứng trước, khung đầu đổi với khung thấy cuối (A0). Vai trò và quyền sửa không đổi.
export function swapFrame(
  space: Workspace,
  frameId: string,
  cellCount: number,
): Workspace {
  const place = findFrame(space, frameId);
  if (!place) return space;
  const { tab, frame } = place;
  const child = shownChild(space, tab, cellCount);
  const visible = [
    ...tab.frames.slice(0, cellCount - 1),
    ...(child ? [child] : []),
  ];
  const from = visible.indexOf(frame);
  if (from < 0 || visible.length < 2) return space;
  const other = visible[(from - 1 + visible.length) % visible.length];
  const swapped = (item: Frame) => {
    if (item === frame) return other;
    return item === other ? frame : item;
  };
  const next = patchTab(space, tab.id, { frames: tab.frames.map(swapped) });
  // Hai khung vừa đổi đều còn thấy: khung sang ô cuối thay chỗ tab con đang hiện.
  return child ? selectChild(next, swapped(child).id, cellCount) : next;
}

export function selectChild(
  space: Workspace,
  frameId: string,
  cellCount: number,
): Workspace {
  const place = findFrame(space, frameId);
  return place
    ? patchTab(space, place.tab.id, { child: { frameId, cellCount } })
    : space;
}

// Tab con đã chọn, trừ khi nó che khung vừa nhận quyền sửa ở cùng ô cuối.
function childBeside(tab: StudioTab, frameId: string): ChildChoice | null {
  if (!tab.child || tab.child.frameId === frameId) return tab.child;
  if (tab.child.cellCount === null) return null;
  const index = tab.frames.findIndex((frame) => frame.id === frameId);
  return index < tab.child.cellCount - 1 ? tab.child : null;
}

// Khung Chính đang ở tab khác tab của `frameId`: nơi dùng phải hỏi trước khi gọi `setMain` (L3 mục 5).
export function mainInOtherTab(
  space: Workspace,
  frameId: string,
): FramePlace | null {
  const main = findMain(space);
  const place = findFrame(space, frameId);
  return main && place && main.tab.id !== place.tab.id ? main : null;
}

// Khung vừa nhận quyền sửa không còn là khung mở để xem.
const editableFrame = (frame: Frame): Frame =>
  frame.openedBy ? { ...frame, openedBy: undefined } : frame;

// Khung Chính cũ thành Phụ trong cùng một bước, nên không lúc nào có hai khung Chính.
export function setMain(space: Workspace, frameId: string): Workspace {
  const frame = findFrame(space, frameId)?.frame;
  if (frame?.role !== "side" || !isWritable(frame)) return space;
  return {
    ...space,
    editFrameId: frameId,
    tabs: space.tabs.map((tab) => ({
      ...tab,
      child: childBeside(tab, frameId),
      frames: tab.frames.map((frame) => {
        if (frame.id === frameId)
          return { ...editableFrame(frame), role: "main" as const };
        return frame.role === "main"
          ? { ...frame, role: "side" as const }
          : frame;
      }),
    })),
  };
}

export function takeEdit(space: Workspace, frameId: string): Workspace {
  const place = findFrame(space, frameId);
  if (!place || !isWritable(place.frame)) return space;
  return {
    ...patchTab(space, place.tab.id, {
      child: childBeside(place.tab, frameId),
      frames: place.tab.frames.map((frame) =>
        frame.id === frameId ? editableFrame(frame) : frame,
      ),
    }),
    editFrameId: frameId,
  };
}

// ---------- Doc mở từ ngoài Soạn thảo (P-B95) ----------

export const sameTarget = (a: DocRef, b: DocRef) =>
  a.docId === b.docId && a.contextId === b.contextId;

const holdsDoc = (frame: Frame, doc: NewFrame) =>
  sameTarget(frame, doc) &&
  frame.oldRevision === doc.oldRevision &&
  sameSnapshot(frame.snapshot, doc.snapshot) &&
  sameScreen(frame.screen, doc.screen);

// Khung đang giữ đúng bài đó, kể cả đúng mốc.
export function findHeld(space: Workspace, doc: NewFrame): FramePlace | null {
  for (const tab of space.tabs) {
    const frame = tab.frames.find((item) => holdsDoc(item, doc));
    if (frame) return { tab, frame };
  }
  return null;
}

// Khung đang hiện mốc cũ của Doc, từ Tìm kiếm.
function findOldRevision(space: Workspace, docId: string): FramePlace | null {
  for (const tab of space.tabs) {
    const frame = tab.frames.find(
      (item) => item.docId === docId && item.oldRevision !== undefined,
    );
    if (frame) return { tab, frame };
  }
  return null;
}

// Khung mốc cũ hiện bản chính, vẫn ở chỗ của nó.
export function showCurrent(space: Workspace, frameId: string): Workspace {
  const place = findFrame(space, frameId);
  if (place?.frame.oldRevision === undefined) return space;
  return patchTab(space, place.tab.id, {
    frames: place.tab.frames.map((frame) =>
      frame.id === frameId ? { ...frame, oldRevision: undefined } : frame,
    ),
  });
}

// Mốc cũ mở ở khung Chính khi chưa có gì để viết chỉ đứng đó tới lượt mở kế tiếp.
export function leaveOldRevisions(space: Workspace): Workspace {
  return space.tabs
    .flatMap(({ frames }) => frames)
    .filter(
      ({ oldRevision, openedBy }) => oldRevision !== undefined && !openedBy,
    )
    .reduce((now, { id }) => showCurrent(now, id), space);
}

// Không gian của lần đầu mở Doc: một tab, bố cục Một khung.
export function createDocWorkspace(doc: NewFrame): Workspace {
  const space = createWorkspace();
  return placeDoc(
    patchTab(space, space.activeId, { layout: "one", number: null }),
    doc,
  );
}

// Tới Doc: đang mở thì tới khung đó và đặt làm chính; chưa mở thì thay Doc của khung Chính; không còn khung Chính
// thì vào ô trống của tab đang xem, hết ô thì tab mới. Khung Chính đang mở sẵn không lấy quyền sửa của khung khác.
export function placeDoc(space: Workspace, doc: NewFrame): Workspace {
  // Không khung nào có bản chính của Doc thì khung đang hiện mốc cũ của nó chuyển sang bản chính.
  const old =
    doc.oldRevision === undefined &&
    !doc.snapshot &&
    !findHeld(space, doc) &&
    findOldRevision(space, doc.docId);
  const now = old ? showCurrent(space, old.frame.id) : space;
  const held = findHeld(now, doc)?.frame;
  if (held) {
    const next = setMain(now, held.id);
    return showFrame(
      next.editFrameId === null ? takeEdit(next, held.id) : next,
      held.id,
    );
  }
  const main = findMain(now);
  if (main) return takeEdit(showInMain(now, doc), main.frame.id);
  const tab = activeTab(now);
  const hasRoom =
    tab.viewId === null && tab.frames.length < CELL_COUNT[tab.layout];
  const target = hasRoom ? now : openTab(now);
  const opened = openFrame(target, target.activeId, doc);
  const frame = activeTab(opened).frames.at(-1);
  if (!frame) return opened;
  return doc.oldRevision === undefined
    ? setMain(opened, frame.id)
    : patchTab(opened, opened.activeId, {
        frames: activeTab(opened).frames.map((item) =>
          item === frame ? { ...item, role: "main" as const } : item,
        ),
      });
}

// Thay Doc của khung Chính. Mốc cũ không nhận quyền sửa; quyền đang ở khung khác thì ở nguyên.
export function showInMain(space: Workspace, doc: NewFrame): Workspace {
  const main = findMain(space);
  if (!main) return space;
  const { tab, frame: before } = main;
  const frame: Frame = { ...doc, id: before.id, role: "main" };
  const reads = doc.openedBy !== undefined || doc.oldRevision !== undefined;
  const next = patchTab(space, tab.id, {
    frames: tab.frames.map((item) => (item === before ? frame : item)),
  });
  return showFrame(
    reads && next.editFrameId === frame.id
      ? { ...next, editFrameId: null }
      : next,
    frame.id,
  );
}

// Quay lại Soạn thảo ở địa chỉ của khung Chính: tới khung đang sửa, dù ở tab khác, để viết tiếp được ngay (Quyết định
// TL 28/12, #834). Khung Chính và quyền sửa giữ nguyên. Doc khác khung Chính, hoặc không khung nào đang sửa, thì như
// `placeDoc`.
export function returnToDoc(space: Workspace, doc: NewFrame): Workspace {
  const main = findMain(space);
  return main && sameTarget(main.frame, doc) && space.editFrameId !== null
    ? showFrame(space, space.editFrameId)
    : placeDoc(space, doc);
}

const mapFrames = (
  space: Workspace,
  change: (frame: Frame) => Frame,
): Workspace => ({
  ...space,
  tabs: space.tabs.map((tab) => ({ ...tab, frames: tab.frames.map(change) })),
});

// Khung vừa đổi sang bài khác thì nhớ bài đang viết mà nó thay chỗ. Đã nhớ từ trước thì giữ bài đầu tiên: xem Chương 12
// rồi Chương 15 ở cùng khung vẫn là thay chỗ Chương 80.
export function rememberReplaced(
  before: Workspace | null,
  after: Workspace,
  writing: DocRef | null,
): Workspace {
  const replaced = (frame: Frame): DocRef | null => {
    const was = before && findFrame(before, frame.id)?.frame;
    if (!was || sameTarget(was, frame)) return null;
    const doc =
      was.standsFor ?? (writing && sameTarget(was, writing) ? writing : null);
    return doc && !sameTarget(doc, frame) ? doc : null;
  };
  if (!after.tabs.some((tab) => tab.frames.some(replaced))) return after;
  return mapFrames(after, (frame) => {
    const doc = replaced(frame);
    return doc ? { ...frame, standsFor: doc } : frame;
  });
}

// Tác giả vừa sửa bài này: khung của nó không còn là chỗ xem tạm.
export function settleReplaced(space: Workspace, doc: DocRef): Workspace {
  const viewed = ({ standsFor, ...frame }: Frame) =>
    standsFor !== undefined && sameTarget(frame, doc);
  return space.tabs.some((tab) => tab.frames.some(viewed))
    ? mapFrames(space, (frame) =>
        viewed(frame) ? { ...frame, standsFor: undefined } : frame,
      )
    : space;
}

// Bài đang viết về đúng khung đã thay chỗ nó; `null` khi không khung nào thay chỗ bài đó.
export function restoreReplaced(
  space: Workspace,
  doc: NewFrame,
): Workspace | null {
  const held = space.tabs
    .flatMap((tab) => tab.frames)
    .find(({ standsFor }) => standsFor && sameTarget(standsFor, doc));
  return held
    ? mapFrames(space, (frame) =>
        frame === held ? { ...doc, id: frame.id, role: frame.role } : frame,
      )
    : null;
}

// Doc vừa dời sang ngữ cảnh khác: mọi khung của nó, kể cả khung mốc, đi theo.
export function rehomeDoc(
  space: Workspace,
  target: { readonly doc_id: string; readonly context_id: ContextId },
): Workspace {
  const stays = (doc: DocRef | undefined) =>
    doc?.docId !== target.doc_id || doc.contextId === target.context_id;
  const settled = (frame: Frame) => stays(frame) && stays(frame.standsFor);
  if (space.tabs.every((tab) => tab.frames.every(settled))) return space;
  return mapFrames(space, (frame) => {
    const moved = stays(frame)
      ? frame
      : { ...frame, contextId: target.context_id };
    return stays(frame.standsFor)
      ? moved
      : {
          ...moved,
          standsFor: {
            docId: target.doc_id,
            contextId: target.context_id,
          },
        };
  });
}

export function showFrame(space: Workspace, frameId: string): Workspace {
  const place = findFrame(space, frameId);
  if (!place) return space;
  return patchTab({ ...space, activeId: place.tab.id }, place.tab.id, {
    child: { frameId, cellCount: null },
  });
}

// Tên đọc được sau khi khung đã mở, hoặc vừa đổi.
export function nameFrame(
  space: Workspace,
  frameId: string,
  names: Pick<Frame, "title" | "label">,
): Workspace {
  const place = findFrame(space, frameId);
  if (
    !place ||
    (place.frame.title === names.title && place.frame.label === names.label)
  )
    return space;
  return patchTab(space, place.tab.id, {
    frames: place.tab.frames.map((frame) =>
      frame.id === frameId ? { ...frame, ...names } : frame,
    ),
  });
}

// Đi tiếp trong khung chứa màn, ví dụ bấm liên kết sang hồ sơ khác: khung giữ ID và chỗ của nó.
export function setFrameScreen(
  space: Workspace,
  frameId: string,
  screen: FrameScreen,
  title: string,
): Workspace {
  const place = findFrame(space, frameId);
  if (!place?.frame.screen) return space;
  return patchTab(space, place.tab.id, {
    frames: place.tab.frames.map((frame) =>
      frame.id === frameId ? { ...frame, screen, title, label: title } : frame,
    ),
  });
}

// ---------- khung nào ở ô nào ----------

// Mỗi khung nằm ở ô theo thứ tự; khung thừa cùng nằm ở ô cuối thành tab con, không bị đóng.
export function frameCell(index: number, cellCount: number): number {
  return Math.min(index, cellCount - 1);
}

// Tab con đang hiện ở ô cuối: khung tác giả chọn, rồi khung giữ quyền sửa, rồi khung đầu của ô. Khung chọn ở số
// ô khác không được che khung giữ quyền sửa khi cửa sổ hẹp lại.
export function shownChild(
  space: Workspace,
  tab: StudioTab,
  cellCount: number,
): Frame | null {
  const last = tab.frames.slice(cellCount - 1);
  const chosen = last.find((frame) => frame.id === tab.child?.frameId);
  const editing = last.find((frame) => frame.id === space.editFrameId);
  const chosenFor = tab.child?.cellCount;
  if (chosen && (!editing || chosenFor === null || chosenFor === cellCount))
    return chosen;
  return editing ?? last[0] ?? null;
}

// ---------- mở khung phụ khi đủ chỗ (phiếu P-B99, A1.2 #116) ----------

// `narrow`: không đủ ngang cho Hai cột; `one_side`: chỉ thiếu chỗ cho khung phụ thứ hai; `full`: tab đủ ba khung.
export type NoRoomReason = "narrow" | "one_side" | "full";

export type FramePlan =
  | { readonly kind: "reveal"; readonly frameId: string }
  | {
      readonly kind: "open";
      readonly tabId: string;
      readonly layout: LayoutId;
    }
  | { readonly kind: "new_tab" }
  | {
      readonly kind: "ask";
      readonly tabId: string;
      readonly reason: NoRoomReason;
    };

// Bố cục để tab có thêm một khung mà không khung nào bị ép nhỏ; null là không bố cục nào đủ chỗ.
function layoutForNext(
  tab: StudioTab,
  size: Size,
  frameGap: FrameGap,
): LayoutId | null {
  const count = tab.frames.length;
  // Bố cục đang chọn còn ô trống ở vùng khung này thì giữ nguyên.
  const shown = effectiveLayout(tab.layout, size, frameGap);
  if (CELL_COUNT[shown] > count) return tab.layout;
  const candidates: readonly LayoutId[] =
    count === 1 ? ["col2"] : ["main2", "col3"];
  return (
    candidates.find((layout) => layoutFits(layout, size, frameGap)) ?? null
  );
}

// Hai bản so sánh có đủ chỗ đọc ở ô thứ `index` của tab không.
const comparisonFits = (
  tab: StudioTab,
  layout: LayoutId,
  index: number,
  size: Size,
  frameGap: FrameGap,
): boolean => {
  const { cells } = placeFrames(layout, tab.ratios, size, frameGap);
  return compareFits(cells[frameCell(index, cells.length)]?.width ?? 0);
};

// Bản cũ và So sánh không chen vào khung hẹp, và không hỏi: thiếu chỗ thì mở ở tab mới (P-E25, P-F69, P-F46).
export function planMark(
  space: Workspace,
  docId: string,
  size: Size,
  snapshot: FrameSnapshot,
): FramePlan {
  const plan = planFrame(space, docId, size, snapshot);
  if (plan.kind === "ask") return { kind: "new_tab" };
  const tab =
    plan.kind === "open" && space.tabs.find(({ id }) => id === plan.tabId);
  return plan.kind === "open" &&
    tab &&
    snapshot.compareWith !== null &&
    !comparisonFits(tab, plan.layout, tab.frames.length, size, space.frameGap)
    ? { kind: "new_tab" }
    : plan;
}

// Việc phải làm khi có yêu cầu mở một Doc thành khung phụ; `size` là vùng khung lúc yêu cầu.
export function planFrame(
  space: Workspace,
  docId: string,
  size: Size,
  snapshot?: FrameSnapshot,
  screen?: FrameScreen,
): FramePlan {
  const opened =
    findDoc(space, docId, snapshot, screen) ??
    (snapshot || screen ? null : findOldRevision(space, docId));
  if (opened) return { kind: "reveal", frameId: opened.frame.id };
  const active = activeTab(space);
  // Tab là một màn không chứa khung: khung phụ mở cạnh khung Chính.
  const tab = active.viewId === null ? active : findMain(space)?.tab;
  return tab ? planRoom(space, tab, size) : { kind: "new_tab" };
}

// Tab có chỗ cho thêm một khung không.
export function planRoom(
  space: Workspace,
  tab: StudioTab,
  size: Size,
): FramePlan {
  if (tab.frames.length >= MAX_FRAMES) {
    return { kind: "ask", tabId: tab.id, reason: "full" };
  }
  const layout = layoutForNext(tab, size, space.frameGap);
  if (layout) return { kind: "open", tabId: tab.id, layout };
  const reason = layoutFits("col2", size, space.frameGap)
    ? "one_side"
    : "narrow";
  return { kind: "ask", tabId: tab.id, reason };
}

// Tới tab chứa khung; khung đang bị tab con khác che thì hiện nó ra.
export function revealFrame(
  space: Workspace,
  frameId: string,
  size: Size,
): Workspace {
  const place = findFrame(space, frameId);
  if (!place) return space;
  const { tab } = place;
  const next = activateTab(space, tab.id);
  const cellCount =
    CELL_COUNT[effectiveLayout(tab.layout, size, space.frameGap)];
  const index = tab.frames.findIndex((frame) => frame.id === frameId);
  const hidden =
    index >= cellCount - 1 && shownChild(space, tab, cellCount)?.id !== frameId;
  return hidden ? selectChild(next, frameId, cellCount) : next;
}

export function openFrameInNewTab(
  space: Workspace,
  frame: NewFrame,
): Workspace {
  const next = openTab(space);
  return openFrame(setLayout(next, next.activeId, "one"), next.activeId, frame);
}

// ID khung là `f<số>`; so theo số vì chuỗi «f10» đứng trước «f9».
const frameOrder = (frame: Frame) => Number(frame.id.slice(1));

// Khung phụ mở gần nhất thay được: không phải khung Chính, không giữ quyền sửa, và khác `kept`.
export function replaceableFrame(
  space: Workspace,
  tabId: string,
  kept?: string,
): Frame | null {
  const tab = space.tabs.find((item) => item.id === tabId);
  const sides = (tab?.frames ?? []).filter(
    ({ id, role }) =>
      role !== "main" && id !== space.editFrameId && id !== kept,
  );
  return sides.sort((a, b) => frameOrder(b) - frameOrder(a))[0] ?? null;
}

// Khung mở gần nhất bằng cùng một lối trong tab.
export function latestOpened(
  space: Workspace,
  tabId: string,
  opener: FrameOpener,
): Frame | null {
  const tab = space.tabs.find((item) => item.id === tabId);
  return (tab?.frames ?? [])
    .filter(({ openedBy }) => openedBy === opener)
    .reduce<Frame | null>(
      (latest, frame) =>
        latest && frameOrder(latest) > frameOrder(frame) ? latest : frame,
      null,
    );
}

// Khung mới vào đúng ô của khung cũ và chỉ đọc.
export function replaceFrame(
  space: Workspace,
  frameId: string,
  frame: NewFrame,
): Workspace {
  const place = findFrame(space, frameId);
  if (!place) return space;
  const id = `f${space.seq}`;
  return {
    ...patchTab(space, place.tab.id, {
      frames: place.tab.frames.map((item) =>
        item.id === frameId ? { ...frame, id } : item,
      ),
    }),
    seq: space.seq + 1,
  };
}
