// Dạng lưu của tab và khung ở Soạn thảo, nhớ theo máy cho từng kho (phiếu P-E68). Mỗi tab, mỗi khung kiểm riêng:
// phần nào hỏng, lạ hay trỏ nơi không còn thì chỉ bỏ đúng phần đó.
import type { ContextId } from "../../types/gen/ContextId";
import type { DocId } from "../../types/gen/DocId";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { StoryId } from "../../types/gen/StoryId";
import {
  INITIAL_RATIOS,
  LAYOUT_IDS,
  type LayoutId,
  type LayoutRatios,
} from "./layout";
import {
  findDoc,
  findMain,
  MAX_FRAMES,
  openFrameInNewTab,
  takeEdit,
  type ChildChoice,
  type Frame,
  type FrameRole,
  type NewFrame,
  type StudioTab,
  type Workspace,
} from "./tabs";

const VERSION = 1;

// Đoạn đầu tiên đang thấy ở một khung và phần của đoạn đã cuộn qua, tính bằng px.
export interface ReadingPlace {
  readonly block: string;
  readonly offset: number;
}

export interface SavedLayout {
  readonly space: Workspace;
  // Chỗ đang đọc theo ID khung.
  readonly reading: ReadonlyMap<string, ReadingPlace>;
  // Doc của điểm Viết tiếp lúc ghi. Điểm không đổi từ đó thì Doc ngoài bố cục là khung tác giả đã tự đóng.
  readonly resume: DocTarget | null;
}

export type LayoutRead =
  | ({ readonly kind: "layout" } & SavedLayout)
  // Chưa có, hỏng, hoặc không còn khung nào.
  | { readonly kind: "none" }
  // Của bản app mới hơn: không đọc và không được ghi đè.
  | { readonly kind: "newer" };

// Màn mà bản app này dựng được, ở tab hoặc trong khung.
export interface KnownViews {
  readonly tab: (viewId: string) => boolean;
  readonly frame: (screenId: string) => boolean;
}

type Fields = Readonly<Record<string, unknown>>;

const fieldsOf = (value: unknown): Fields =>
  typeof value === "object" && value !== null ? (value as Fields) : {};
const listOf = (value: unknown): readonly unknown[] =>
  Array.isArray(value) ? value : [];
const textOf = (value: unknown) =>
  typeof value === "string" && value !== "" ? value : null;
const isCount = (value: unknown): value is number =>
  Number.isSafeInteger(value) && (value as number) >= 0;

function idOf(value: unknown, prefix: "t" | "f"): string | null {
  const id = textOf(value);
  return id?.startsWith(prefix) && /^\d{1,15}$/.test(id.slice(1)) ? id : null;
}

// ---------- ghi ----------

// Mốc cũ của Tìm kiếm chỉ sống trong phiên app: khung phụ thì bỏ, khung Chính thì nhớ bài của nó, trừ khi bài đó đã có
// khung khác.
function lasting({ tabs }: Workspace, frame: Frame): boolean {
  return (
    frame.oldRevision === undefined ||
    (frame.role === "main" &&
      !tabs.some((tab) =>
        tab.frames.some(
          (other) => other !== frame && other.docId === frame.docId,
        ),
      ))
  );
}

export function writeLayout({ space, reading, resume }: SavedLayout): string {
  return JSON.stringify({
    v: VERSION,
    active: space.activeId,
    edit: space.editFrameId,
    seq: space.seq,
    resume: resume && { context: resume.context_id, doc: resume.doc_id },
    tabs: space.tabs.map((tab) => ({
      id: tab.id,
      name: tab.customName,
      number: tab.number,
      view: tab.viewId,
      story: tab.storyId,
      layout: tab.layout,
      ratios: tab.ratios,
      child: tab.child,
      frames: tab.frames
        .filter((frame) => lasting(space, frame))
        .map((frame) => ({
          id: frame.id,
          kind: frame.screen ? "screen" : frame.snapshot ? "snapshot" : "doc",
          doc: frame.docId,
          context: frame.contextId,
          title: frame.title,
          label: frame.label,
          role: frame.role,
          snapshot: frame.snapshot,
          screen: frame.screen,
          reading: reading.get(frame.id),
          stands: frame.standsFor && {
            context: frame.standsFor.contextId,
            doc: frame.standsFor.docId,
          },
        })),
    })),
  });
}

// ---------- đọc ----------

const ROLES: readonly FrameRole[] = ["main", "side", "doc"];

function readFrame(value: unknown, known: KnownViews): Frame | null {
  const saved = fieldsOf(value);
  const id = idOf(saved.id, "f");
  const role = ROLES.find((item) => item === saved.role);
  if (id === null || !role) return null;
  const names = {
    id,
    title: textOf(saved.title) ?? "",
    label: textOf(saved.label) ?? "",
  };
  if (saved.kind === "screen") {
    const screen = fieldsOf(saved.screen);
    const screenId = textOf(screen.id);
    if (screenId === null || !known.frame(screenId)) return null;
    const params = Object.entries(fieldsOf(screen.params)).filter(
      (entry): entry is [string, string] => typeof entry[1] === "string",
    );
    return {
      ...names,
      docId: "",
      role: "doc",
      screen: { id: screenId, params: Object.fromEntries(params) },
    };
  }
  const docId = textOf(saved.doc);
  const contextId = textOf(saved.context) as ContextId | null;
  if (docId === null || contextId === null) return null;
  if (saved.kind === "doc") {
    const stands = readDoc(saved.stands);
    return {
      ...names,
      docId,
      contextId,
      role,
      ...(stands && {
        standsFor: { docId: stands.doc_id, contextId: stands.context_id },
      }),
    };
  }
  if (saved.kind !== "snapshot") return null;
  const snapshot = fieldsOf(saved.snapshot);
  const revisionId = textOf(snapshot.revisionId);
  return revisionId === null
    ? null
    : {
        ...names,
        docId,
        contextId,
        role: "doc",
        snapshot: {
          revisionId,
          compareWith: textOf(snapshot.compareWith),
          name: textOf(snapshot.name) ?? "",
        },
      };
}

function readDoc(value: unknown): DocTarget | null {
  const { context, doc } = fieldsOf(value);
  const context_id = textOf(context) as ContextId | null;
  const doc_id = textOf(doc) as DocId | null;
  return context_id === null || doc_id === null ? null : { context_id, doc_id };
}

function readReading(value: unknown): ReadingPlace | null {
  const { block, offset } = fieldsOf(value);
  const id = textOf(block);
  return id !== null && typeof offset === "number" && Number.isFinite(offset)
    ? { block: id, offset }
    : null;
}

function readChild(value: unknown): ChildChoice | null {
  const { frameId, cellCount } = fieldsOf(value);
  const id = idOf(frameId, "f");
  return id === null
    ? null
    : { frameId: id, cellCount: isCount(cellCount) ? cellCount : null };
}

// Tỷ lệ phải đủ số cột, số hàng của bố cục; sai thì dùng tỷ lệ đầu.
function readRatios(value: unknown): StudioTab["ratios"] {
  const saved = fieldsOf(value);
  const kept: Partial<Record<LayoutId, LayoutRatios>> = {};
  const parts = (shares: unknown, initial: readonly number[]) => {
    const read = listOf(shares).filter(
      (part): part is number =>
        typeof part === "number" && Number.isFinite(part) && part > 0,
    );
    return read.length === initial.length ? read : null;
  };
  for (const layout of LAYOUT_IDS) {
    const ratios = fieldsOf(saved[layout]);
    const columns = parts(ratios.columns, INITIAL_RATIOS[layout].columns);
    const rows = parts(ratios.rows, INITIAL_RATIOS[layout].rows);
    if (columns && rows) kept[layout] = { columns, rows };
  }
  return kept;
}

export function readLayout(text: string | null, known: KnownViews): LayoutRead {
  const none = { kind: "none" } as const;
  if (text === null) return none;
  let saved: Fields;
  try {
    saved = fieldsOf(JSON.parse(text));
  } catch {
    return none;
  }
  if (typeof saved.v === "number" && saved.v > VERSION)
    return { kind: "newer" };
  if (saved.v !== VERSION) return none;

  const reading = new Map<string, ReadingPlace>();
  const taken = new Set<string>();
  const unseen = (id: string) => !taken.has(id) && taken.add(id).size > 0;
  // Bản chính duy nhất, và mỗi Doc một khung, dù tệp nói khác.
  let main: Frame | null = null;
  const opened: Frame[] = [];
  const tabs: StudioTab[] = [];
  for (const item of listOf(saved.tabs)) {
    const tab = fieldsOf(item);
    const id = idOf(tab.id, "t");
    if (id === null || !unseen(id)) continue;
    const viewId = textOf(tab.view);
    if (viewId !== null && !known.tab(viewId)) continue;
    const frames: Frame[] = [];
    const listed = viewId === null ? listOf(tab.frames) : [];
    for (const entry of listed) {
      const read = readFrame(entry, known);
      if (!read || frames.length === MAX_FRAMES) continue;
      const frame: Frame =
        read.role === "main" && main ? { ...read, role: "side" } : read;
      const repeated =
        !frame.snapshot &&
        !frame.screen &&
        opened.some(
          (other) =>
            other.docId === frame.docId && other.contextId === frame.contextId,
        );
      if (repeated || !unseen(frame.id)) continue;
      if (frame.role === "main") main = frame;
      if (!frame.snapshot && !frame.screen) opened.push(frame);
      frames.push(frame);
      const place = readReading(fieldsOf(entry).reading);
      if (place) reading.set(frame.id, place);
    }
    // Tab vốn trống thì giữ; tab mất hết khung thì bỏ.
    if (listed.length > 0 && frames.length === 0) continue;
    const child = readChild(tab.child);
    tabs.push({
      id,
      customName: textOf(tab.name),
      number: isCount(tab.number) ? tab.number : null,
      viewId,
      storyId: viewId === null ? null : (textOf(tab.story) as StoryId | null),
      layout: LAYOUT_IDS.find((layout) => layout === tab.layout) ?? "one",
      frames,
      ratios: readRatios(tab.ratios),
      child: frames.some((frame) => frame.id === child?.frameId) ? child : null,
    });
  }
  const highest = Math.max(1, ...[...taken].map((id) => Number(id.slice(1))));
  const space = settle({
    tabs,
    activeId: textOf(saved.active) ?? "",
    editFrameId: textOf(saved.edit),
    frameGap: "gap",
    seq: Math.max(isCount(saved.seq) ? saved.seq : 0, highest + 1),
  });
  return space
    ? {
        kind: "layout",
        space,
        reading,
        resume: readDoc(saved.resume),
      }
    : none;
}

// ---------- bỏ khung, và điểm Viết tiếp ----------

// Tab đang chọn và khung đang sửa luôn trỏ nơi còn đó; `null` khi không còn khung nào.
function settle(space: Workspace): Workspace | null {
  const frames = space.tabs.flatMap((tab) => tab.frames);
  if (frames.length === 0) return null;
  const main = findMain(space);
  const editing =
    frames.find(({ id, role }) => id === space.editFrameId && role !== "doc") ??
    main?.frame;
  const active =
    space.tabs.find((tab) => tab.id === space.activeId) ??
    space.tabs.find((tab) => tab.frames.some((frame) => frame === editing)) ??
    space.tabs[0];
  return {
    ...space,
    activeId: active.id,
    editFrameId: editing?.id ?? null,
  };
}

// Bỏ đúng các khung này. Khác `closeFrame`: khung Phụ đang sửa giữ quyền dù bản chính nằm trong số bị bỏ, và tab mất
// hết khung thì bỏ luôn.
export function dropFrames(
  space: Workspace,
  gone: ReadonlySet<string>,
): Workspace | null {
  if (gone.size === 0) return space;
  return settle({
    ...space,
    tabs: space.tabs.flatMap((tab) => {
      const frames = tab.frames.filter(({ id }) => !gone.has(id));
      if (frames.length === tab.frames.length) return [tab];
      if (frames.length === 0) return [];
      const child = tab.child && gone.has(tab.child.frameId) ? null : tab.child;
      return [{ ...tab, frames, child }];
    }),
  });
}

// Doc của điểm Viết tiếp nằm ngoài bố cục, vì app tắt trước lượt ghi: mở ở tab mới, tab đó được chọn và giữ quyền
// sửa, bản chính giữ nguyên. Doc đã có khung thì không đổi gì.
export function includeResumeDoc(space: Workspace, doc: NewFrame): Workspace {
  if (findDoc(space, doc.docId)) return space;
  const opened = openFrameInNewTab(space, doc);
  const frame = findDoc(opened, doc.docId)?.frame;
  return frame ? takeEdit(opened, frame.id) : opened;
}
