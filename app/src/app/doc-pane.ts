// Phần của khung viết `DocPane` mà Studio dùng (phiếu P-B95): nhận quyền sửa, và những gì đầu trang, menu ⋯ đọc.
import type { Editor } from "@tiptap/core";
import type { DocEditor } from "../lib/editor/create-editor";
import type { SearchOpenTarget } from "../lib/bridge/search";
import type { Frame } from "../lib/features/studio-tabs/tabs";
import type { OpenedScene, WritingAid } from "../lib/shell/registry";
import type { AppError } from "../lib/types/gen/AppError";
import type { DocTarget } from "../lib/types/gen/DocTarget";
import type { EdDocOpenRes } from "../lib/types/gen/EdDocOpenRes";
import type { WikiChangedText } from "../lib/types/gen/WikiChangedText";
import type { Caret } from "../lib/workspace/caret";
import type { EditPane } from "../lib/workspace/edit-handover";

// Mở Chương tại một cảnh, từ Timeline (phiếu P-F26).
export interface SceneOpening {
  readonly target: DocTarget;
  readonly scene: OpenedScene;
}

// Mở một bản đã lưu của Doc ở khung chỉ đọc, từ Tiến độ (phiếu P-F46).
export interface SavedOpening {
  readonly target: DocTarget;
  readonly revisionId: string;
  readonly versionNo: number;
  readonly publishedUtcMs: number | null;
}

// Về nơi đang viết kèm một cột hay bảng, từ «Thư viện chức năng» (phiếu P-F70).
export interface AidOpening {
  readonly target: DocTarget;
  readonly aid: WritingAid;
}

// Một kết quả Tìm kiếm vừa chọn, chờ Soạn thảo đo xong vùng khung rồi đặt vào chỗ (phiếu P-F39). `writing`: Chương đang
// viết lúc đó; `null` là chưa có khung nào để viết.
export interface SearchArrival {
  readonly opening: SearchOpenTarget;
  readonly writing: DocTarget | null;
}

export type SearchOpenings = ReadonlyMap<string, SearchOpenTarget>;

// Mốc cũ thì khung khóa bằng cả mốc.
export const revisionOf = ({ snapshot, revision }: SearchOpenTarget) =>
  snapshot ? revision : undefined;

// Khung đang hiện đúng kết quả đó.
export const holdsResult = (frame: Frame, opening: SearchOpenTarget) =>
  frame.docId === opening.target.doc_id &&
  frame.contextId === opening.target.context_id &&
  frame.oldRevision === revisionOf(opening) &&
  !frame.snapshot;

// Bỏ kết quả của khung đã đóng hoặc đã mở bài khác.
export function keepOpenings(
  openings: SearchOpenings,
  frames: readonly Frame[],
): SearchOpenings {
  const kept = [...openings].filter(([id, opening]) =>
    frames.some((frame) => frame.id === id && holdsResult(frame, opening)),
  );
  return kept.length === openings.size ? openings : new Map(kept);
}

// Phiên viết mở lại tại chỗ: kết quả bản thường đã xem xong nên bỏ, để con trỏ về chỗ đang viết; mốc cũ đang xem ở lại.
export const snapshotsOnly = (openings: SearchOpenings): SearchOpenings =>
  new Map([...openings].filter(([, { snapshot }]) => snapshot !== null));

// Bài vừa sang ngữ cảnh khác (P-F89): kết quả bản thường của nó thì bỏ như trên, mốc cũ theo ngữ cảnh mới để khung
// không hiện bản chính dưới tên mốc cũ.
export function rehomeOpenings(
  openings: SearchOpenings,
  target: DocTarget,
): SearchOpenings {
  const { doc_id, context_id } = target;
  const other = (opening: SearchOpenTarget) => opening.target.doc_id !== doc_id;
  return new Map(
    [...openings]
      .filter(([, opening]) => other(opening) || opening.snapshot !== null)
      .map(([id, opening]) => [
        id,
        other(opening)
          ? opening
          : { ...opening, target, hit: { ...opening.hit, context_id } },
      ]),
  );
}

export interface SavedBody {
  readonly revisionId: string;
  readonly plainText: () => string;
}

// Số của bài đang trên màn, tính theo từng Doc (thanh trạng thái, phiếu P-E26).
export interface DocCounts {
  readonly words: number;
  readonly characters: number;
  // Đoạn có con trỏ, tính từ 1, và tổng số đoạn.
  readonly paragraph: number;
  readonly paragraphs: number;
}

export interface WritingPoint {
  readonly versionId: EdDocOpenRes["version_id"];
  readonly caret: Caret | null;
}

// Khung và chỗ đang viết mà một lượt dời phải trả lại quyền sửa (P-F89).
export interface WritingSeat {
  readonly frameId: string;
  readonly point: WritingPoint | null;
}

// Lượt giữ phiên viết của một bài, tới khi gọi `release`. `seat` trống: bài không ở khung đang sửa.
export interface DocHold {
  readonly seat: WritingSeat | null;
  readonly release: () => void;
}

export interface DocPaneApi extends EditPane {
  openedDoc(): EdDocOpenRes | null;
  openingLine(): string;
  counts(): DocCounts | null;
  saveState(): "saved" | "editing" | "saving" | "error";
  // Giờ lưu xong gần nhất trong lượt mở này.
  savedAt(): number | null;
  // Lỗi của lượt lưu gần nhất; `null` khi đã lưu được.
  saveError(): AppError | null;
  // Giờ của lượt lỗi đầu tiên khi app còn tự thử lại; `null` khi không lỗi hoặc đã thôi thử.
  retryingSince(): number | null;
  // Lưu lại phần chưa lưu; kết quả đọc ở `saveError`.
  saveAgain(): Promise<void>;
  hasUnsaved(): boolean;
  revisionId(): string | undefined;
  // Trình soạn mà thanh định dạng tác động: khung đang sửa được và đang thấy trên màn; không thì `null`.
  formatEditor(): DocEditor | null;
  // Khung đang thấy trên màn.
  isShown(): boolean;
  // Bài do bản app mới hơn viết: hiện phần đọc được và không sửa (phiếu P-F07).
  isForeign(): boolean;
  // Trình soạn của bài đang hiện, kể cả khung chỉ đọc.
  editor(): Editor | null;
  // Chốt từ đang ghép rồi lưu; trả revision vừa lưu, lỗi thì ném.
  save(): Promise<string>;
  // Phần mép trên khung bị dòng nguyên nhân và thanh tìm che.
  coveredTop(): number;
  // Đóng thanh nổi, không có thì thanh tìm; trả `false` khi không có gì đang mở (Esc khi Tập trung, phiếu P-E87).
  closeTopLayer(): boolean;
  canFind(): boolean;
  find(withReplace: boolean): Promise<void>;
  // Chữ ở thanh tìm đang mở, không có thì chữ đang bôi trong một đoạn; rỗng khi không có cả hai (phiếu P-F39).
  searchText(): string;
  savedBody(): Promise<SavedBody | null>;
  // Con trỏ hiện tại, kể cả khi phiên viết đã khép.
  caret(): Caret | null;
  // Ghi mốc cuối phiên cho bản đã lưu sau cùng, dùng ngay sau khi phiên khép. Lỗi thì ném (phiếu P-E25).
  markSaved(): Promise<void>;
  // Lõi vừa thay chữ trong bài (phiếu P-F21): lượt mở lại kế tiếp đọc bản mới, con trỏ đi theo chữ. Khung chỉ đọc thì
  // đọc lại ngay.
  textReplaced(edits: readonly WikiChangedText[]): void;
  // Lượt nhận quyền kế tiếp mở bản đang viết thay bản chính, giữ con trỏ (phiếu P-E25).
  openWorkingNext(): void;
  // Phiên bản và con trỏ đang viết; `null` khi khung không giữ quyền sửa.
  writingPoint(): WritingPoint | null;
  // Lượt nhận quyền kế tiếp mở đúng chỗ đó, kể cả khi khung vừa được dựng lại vì bài sang ngữ cảnh khác (P-F89).
  continueAt(point: WritingPoint): void;
  // Như trên, nhưng con trỏ về điểm Viết tiếp của bản đang viết.
  openResumeNext(): void;
  // Khung hiện bản chính còn chỗ viết ở bản khác: chỉ đọc tới khi tác giả chọn bản để viết (phiếu P-F46, ca 12c).
  isBehind(): boolean;
  // Chữ đang trên màn, gồm phần chưa lưu và từ đang ghép; không chạm kho (P-E93). `null`: khung chưa có bài.
  screenText(): Promise<string | null>;
  // Mở ô đổi tên trên trang giấy; chỉ khung Chính có ô này (phiếu P-F63).
  rename(): void;
}

// Hồ sơ Wiki ở khung bên (phiếu P-F15); cũng là mã trang hồ sơ của màn Wiki.
export const PROFILE_VIEW = "wiki-profile";
