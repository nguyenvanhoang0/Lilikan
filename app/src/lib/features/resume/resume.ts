// Điểm Viết tiếp: chọn câu của dải dự phòng và dời điểm khi lưu xong (phiếu P-B76). Hàm thuần, không đọc bộ
// mẫu, để phiếu nối lệnh chỉ thay nguồn.
import type { EdResumeGetRes } from "../../types/gen/EdResumeGetRes";

export type ResumeOutcome = Pick<
  EdResumeGetRes,
  "point_source" | "fallback" | "reason"
>;

export const RESUME_CASES = [
  "lost_position",
  "document_start",
  "archived",
  "lost_version",
  "new_device",
  "lost_doc",
] as const;

export type ResumeCase = (typeof RESUME_CASES)[number];

// Ghép kết quả của lõi thành một ca của dải; `null` là không có dải.
export function resumeNotice({
  point_source: source,
  fallback,
  reason,
}: ResumeOutcome): ResumeCase | null {
  // Không dùng điểm đã lưu: hoặc máy chưa có điểm, hoặc cả Chương hay nhánh của điểm đã mất. Phải xét trước mã
  // lỗi, vì `notfound.archived` ở đây nói về Chương, không phải phiên bản.
  if (source !== "saved_point") return reason ? "lost_doc" : "new_device";
  switch (fallback) {
    case "nearest_paragraph":
      return "lost_position";
    case "document_start":
      return "document_start";
    case "main_version":
      return reason?.code === "notfound.archived" ? "archived" : "lost_version";
    case null:
      return null;
  }
}

// Nhãn cho câu của dải, theo nơi vừa mở tới.
export interface ResumeLabels {
  // Phiên bản của điểm; `null` khi không tra được nhãn của bản đã mất.
  readonly version: string | null;
  readonly main: string;
  readonly doc: string;
  // Đoạn đang đứng, tính từ 1.
  readonly paragraph: number;
}

export interface NoticeMessage {
  readonly key: string;
  readonly params: Readonly<Record<string, string | number>>;
}

export function noticeMessage(
  name: ResumeCase,
  { version, main, doc, paragraph }: ResumeLabels,
): NoticeMessage {
  const key = `resume.notice.${name}`;
  switch (name) {
    case "lost_position":
      return { key, params: { paragraph } };
    case "new_device":
      return { key, params: { main } };
    case "lost_doc":
      return { key, params: { doc } };
    case "document_start":
    case "archived":
    case "lost_version":
      return version === null
        ? { key: "resume.notice.lost_version_unnamed", params: { main } }
        : { key, params: { version, main } };
  }
}

// Chỉ hai ca này còn thứ để xem trong Lưu trữ.
export const inArchive = (name: ResumeCase): boolean =>
  name === "archived" || name === "lost_doc";

export interface WritingPoint {
  readonly docId: string;
  readonly versionId: string;
  // Đoạn vừa sửa, tính từ 1.
  readonly paragraph: number;
  readonly savedAt: number;
}

export interface PointMove {
  readonly point: WritingPoint;
  // Chỉ báo khi điểm rời một bản khác; gõ tiếp ở cùng bản, hay có điểm đầu tiên, thì im lặng.
  readonly announce: boolean;
}

// Gọi sau khi chữ đã lưu xong, không gọi lúc mở, đặt con trỏ hay gõ.
export function movePoint(
  previous: WritingPoint | null,
  saved: WritingPoint,
): PointMove {
  return {
    point: saved,
    announce:
      previous !== null &&
      (previous.docId !== saved.docId ||
        previous.versionId !== saved.versionId),
  };
}
