// Cấu trúc Truyện mà hai màn trang Quyển và trang Truyện nhận qua props (phiếu P-B79).
import type { ChapterId } from "../../types/gen/ChapterId";
import type { DocId } from "../../types/gen/DocId";
import type { ProgressRow } from "../../types/gen/ProgressRow";
import type { VolumeId } from "../../types/gen/VolumeId";

export type Numbering = "main_seq" | "own_seq" | "none";

// Cột của `chapter_kinds` mà màn cần.
export interface ChapterKind {
  readonly kind_id: string;
  readonly name: string;
  readonly counts_in_order: boolean;
  readonly numbering: Numbering;
}

export interface SavedRevision {
  readonly revision_id: string;
  // Giờ lưu của bản. Trống khi bản đó không còn.
  readonly saved_utc_ms: number | null;
}

export interface StructureVolume {
  readonly volume_id: VolumeId;
  // Trống thì chỉ hiện «Quyển n».
  readonly title: string;
}

export interface StructureChapter {
  readonly chapter_id: ChapterId;
  readonly volume_id: VolumeId | null;
  readonly kind_id: string;
  readonly title: string;
  // Trống với Chương tạo trước P-A12: chưa có gì để mở.
  readonly doc_id: DocId | null;
  // Trống là màn không đọc số chữ, khác với 0 là chưa viết.
  readonly word_count: number | null;
  // Chữ phụ dưới tên, ví dụ ngày sửa cuối.
  readonly note: string;
  // Các bản đã lưu của bản chính, cũ trước. Trống là chưa lưu bản nào.
  readonly revisions: readonly SavedRevision[];
  // Tối đa một mốc chưa thu hồi cho mỗi nhãn, như `lib_progress_get`.
  readonly progress: readonly ProgressRow[];
  // Còn lần đăng có hiệu lực, hoặc mang mốc Đã đăng; trống khi chưa đọc được.
  readonly published?: boolean;
  // Số mốc «độc giả biết» đặt theo thứ tự kể ở Chương này.
  readonly reader_marks: number;
}

export interface Structure {
  // Tăng mỗi khi vị trí kể đổi, để hộp đang mở biết bản xem trước đã cũ.
  readonly rev: number;
  readonly story_title: string;
  // Trống khi màn không đọc tên nhánh.
  readonly branch_title: string;
  // Theo thứ tự Quyển.
  readonly volumes: readonly StructureVolume[];
  // Theo thứ tự kể của cả Truyện, gồm Chương ngoài Quyển.
  readonly chapters: readonly StructureChapter[];
  readonly kinds: readonly ChapterKind[];
  // Số của Chương đầu tiên trong dãy chính, `LibChapterListRes.first_chapter_no`.
  readonly first_chapter_no: number;
  // Đã đọc mốc tiến độ, đã đọc mốc «độc giả biết». Chưa đọc thì xem trước không nói gì về loại mốc đó.
  readonly progress_read: boolean;
  readonly reader_marks_read: boolean;
}

// Quyển đích: một Quyển đang có, `null` là ngoài Quyển, `new` là tạo trong cùng lượt.
export type TargetVolume = VolumeId | "new" | null;

export interface MoveRequest {
  readonly expected_rev: number;
  readonly volume: TargetVolume;
  // Chạy lần lượt; mỗi bước là một lượt `lib_chapter_move` (`null` là cuối Truyện).
  readonly moves: readonly {
    readonly chapter_id: ChapterId;
    readonly before_chapter_id: ChapterId | null;
  }[];
}

// `volume_removed`, `volume_kept`: lượt đó đã tạo Quyển, nay bỏ được hoặc còn lại. `outdated`: vị trí kể đã đổi sau
// lượt ghi nên không hoàn tác.
export type UndoResult = "done" | "volume_removed" | "volume_kept" | "outdated";

export interface MoveDone {
  readonly kind: "done";
  // Trả về đúng vị trí cũ, bỏ cả Quyển vừa tạo. Ném lỗi thì gọi lại được.
  readonly undo: () => Promise<UndoResult>;
  // Quyển trống có sẵn mà lõi mở lại thay cho Quyển mới.
  readonly reused_volume_id?: VolumeId;
}

export interface MoveFailed {
  readonly kind: "failed";
  readonly error: unknown;
  // Quyển vừa tạo cho lượt này còn lại, chưa có Chương.
  readonly volume_left: boolean;
  // Quyển mà «+ Quyển mới» của hộp này đã tạo hoặc có thể đã tạo; bấm lại thì Chương vào chính Quyển đó.
  readonly new_volume_id?: VolumeId | null;
}

// `stale`: vị trí kể đã đổi sau bản xem trước, chưa ghi gì.
export interface MoveStale {
  readonly kind: "stale";
  readonly new_volume_id?: VolumeId | null;
}

export type MoveOutcome = MoveDone | MoveFailed | MoveStale;
