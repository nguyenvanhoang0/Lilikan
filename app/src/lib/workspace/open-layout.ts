// Đọc bố cục Soạn thảo đã nhớ của kho vừa mở (phiếu P-E68). Hỏi trước chỗ của mọi Doc trong bố cục: Doc không còn thì
// bỏ đúng khung đó, và tab ẩn có tên hiện hành ngay. Đọc lỗi hay chậm thì mở như khi chưa có bố cục, không báo.
import type { WritingCommands } from "../bridge/commands";
import {
  dropFrames,
  includeResumeDoc,
  readLayout,
  type KnownViews,
  type ReadingPlace,
} from "../features/studio-tabs/saved-layout";
import {
  findHeld,
  findMain,
  placeDoc,
  showFrame,
  takeEdit,
  type Frame,
  type NewFrame,
  type Workspace,
} from "../features/studio-tabs/tabs";
import type { DocId } from "../types/gen/DocId";
import type { DocTarget } from "../types/gen/DocTarget";
import type { LibDocPlaceGetRes } from "../types/gen/LibDocPlaceGetRes";
import { TIMED_OUT, toAppError, withDeadline } from "./autosave";
import type { LayoutKeeper } from "./layout-keeper";

export interface DocPlace {
  readonly doc: DocTarget;
  readonly home: LibDocPlaceGetRes;
}

export interface OpenedLayout {
  // `null`: chưa có bố cục, không còn khung nào, hoặc tác giả tắt khôi phục.
  readonly space: Workspace | null;
  // Doc của điểm Viết tiếp lúc ghi bố cục.
  readonly resume: DocTarget | null;
  // Doc đó bị bài khác mở thay chỗ để xem, chứ không do tác giả đóng (phiếu P-F39).
  readonly covered: boolean;
  readonly places: readonly DocPlace[];
  // Chỗ đang đọc theo ID khung.
  readonly reading: ReadonlyMap<string, ReadingPlace>;
  // Số khung không mở lại vì Doc đã vào Lưu trữ hay đã xóa.
  readonly dropped: number;
}

const docOf = (frame: Frame | undefined): DocTarget | null =>
  frame?.contextId === undefined || frame.docId === ""
    ? null
    : { context_id: frame.contextId, doc_id: frame.docId as DocId };

const NOTHING: OpenedLayout = {
  space: null,
  resume: null,
  covered: false,
  places: [],
  reading: new Map(),
  dropped: 0,
};

type LayoutCommands = Pick<WritingCommands, "edLayoutGet" | "libDocPlaceGet">;

// Hỏng ở đâu cũng không được chặn lượt mở kho.
export async function openLayout(
  commands: LayoutCommands,
  keeper: LayoutKeeper,
  known: KnownViews,
  restore: boolean,
): Promise<OpenedLayout> {
  try {
    return await readStored(commands, keeper, known, restore);
  } catch {
    return NOTHING;
  }
}

async function readStored(
  commands: LayoutCommands,
  keeper: LayoutKeeper,
  known: KnownViews,
  restore: boolean,
): Promise<OpenedLayout> {
  // Tới khi biết mã kho và bố cục đang có thì chưa ghi gì.
  keeper.follow(null, null);
  const stored = await withDeadline(commands.edLayoutGet({}).catch(() => null));
  if (stored === null || stored === TIMED_OUT) return NOTHING;
  const layout = readLayout(stored.layout, known);
  if (layout.kind === "newer") return NOTHING;
  keeper.follow(stored.vault_id, stored.layout);
  if (layout.kind === "none") return NOTHING;
  const { resume, covered } = layout;
  // Tắt khôi phục thì vẫn giữ mốc của điểm Viết tiếp, để bật lại là dùng được ngay.
  if (!restore) return { ...NOTHING, resume };

  const docs = new Map<string, { doc: DocTarget; frames: string[] }>();
  for (const frame of layout.space.tabs.flatMap((tab) => tab.frames)) {
    const doc = docOf(frame);
    if (doc === null) continue;
    const key = JSON.stringify([doc.context_id, doc.doc_id]);
    docs.set(key, {
      doc,
      frames: [...(docs.get(key)?.frames ?? []), frame.id],
    });
  }
  const gone = new Set<string>();
  const places: DocPlace[] = [];
  await Promise.all(
    [...docs.values()].map(async ({ doc, frames }) => {
      try {
        const home = await withDeadline(commands.libDocPlaceGet(doc));
        if (home !== TIMED_OUT) places.push({ doc, home });
      } catch (error) {
        // Lỗi tạm thời thì khung ở lại và tự hiện Thử lại.
        if (toAppError(error).code.startsWith("notfound."))
          for (const id of frames) gone.add(id);
      }
    }),
  );
  const space = dropFrames(layout.space, gone);
  return {
    space,
    resume,
    covered,
    places,
    // Không còn khung nào thì không gian mới đánh số khung lại từ đầu.
    reading: space === null ? NOTHING.reading : layout.reading,
    dropped: gone.size,
  };
}

const pointFrame = (point: DocTarget, title: string): NewFrame => ({
  docId: point.doc_id,
  contextId: point.context_id,
  title,
  label: title,
  role: "side",
});

function toWriting(
  space: Workspace,
  doc: NewFrame,
  moved: boolean,
  covered: boolean,
): Workspace {
  const open = findHeld(space, doc)?.frame;
  if (open) return showFrame(takeEdit(space, open.id), open.id);
  if (moved) return includeResumeDoc(space, doc);
  // Về đúng khung Chính mà bài kia đã thay.
  return covered ? placeDoc(space, doc) : space;
}

export interface ReopenedStudio {
  readonly space: Workspace;
  // Doc của bản chính, cũng là địa chỉ; không có bản chính thì là khung đang sửa, rồi khung đầu tiên.
  readonly address: DocTarget;
  // Khung đang sửa; `null` khi mọi khung chỉ đọc.
  readonly editing: DocTarget | null;
}

// Các khung lúc đóng app, cộng Doc của điểm Viết tiếp khi app tắt ngang trước lượt ghi bố cục. `point` là `null` khi
// kho chưa có điểm, hoặc điểm chỉ là đích dự phòng nên không nói tác giả vừa viết ở đâu. Chỗ đang viết theo điểm đó,
// không theo khung đang mở lúc đóng app: bài mở ra chỉ để xem không giữ quyền sửa qua lần mở sau (phiếu P-F39, ca 11d
// đến 11g).
export function reopenStudio(
  {
    space,
    resume,
    covered,
  }: Pick<OpenedLayout, "space" | "resume" | "covered">,
  point: DocTarget | null,
  title: string,
): ReopenedStudio | null {
  if (space === null) return null;
  const moved =
    point !== null &&
    (point.context_id !== resume?.context_id || point.doc_id !== resume.doc_id);
  const next = point
    ? toWriting(space, pointFrame(point, title), moved, covered)
    : space;
  const frames = next.tabs.flatMap((tab) => tab.frames);
  const editing = docOf(frames.find(({ id }) => id === next.editFrameId));
  const address =
    docOf(findMain(next)?.frame) ??
    editing ??
    docOf(frames.find((frame) => docOf(frame) !== null));
  return address && { space: next, address, editing };
}
