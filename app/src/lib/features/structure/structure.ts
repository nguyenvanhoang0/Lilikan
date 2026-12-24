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
  readonly revision_no: number;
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
  readonly doc_id: DocId;
  readonly word_count: number | null;
  // Chữ phụ dưới tên, ví dụ ngày sửa cuối.
  readonly note: string;
  // Các bản đã lưu của bản chính, cũ trước. Trống là chưa lưu bản nào.
  readonly revisions: readonly SavedRevision[];
  // Tối đa một mốc chưa thu hồi cho mỗi nhãn, như `lib_progress_get`.
  readonly progress: readonly ProgressRow[];
  // Số mốc «độc giả biết» đặt theo thứ tự kể ở Chương này.
  readonly reader_marks: number;
}

export interface Structure {
  // Tăng mỗi khi vị trí kể đổi, để hộp đang mở biết bản xem trước đã cũ.
  readonly rev: number;
  readonly story_title: string;
  readonly branch_title: string;
  // Theo thứ tự Quyển.
  readonly volumes: readonly StructureVolume[];
  // Theo thứ tự kể của cả Truyện, gồm Chương ngoài Quyển.
  readonly chapters: readonly StructureChapter[];
  readonly kinds: readonly ChapterKind[];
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

export interface MoveDone {
  readonly kind: "done";
  // Trả về đúng vị trí cũ, bỏ cả Quyển vừa tạo.
  readonly undo: () => Promise<void>;
}

// `stale`: vị trí kể đã đổi sau bản xem trước, chưa ghi gì.
export type MoveOutcome = MoveDone | { readonly kind: "stale" };
