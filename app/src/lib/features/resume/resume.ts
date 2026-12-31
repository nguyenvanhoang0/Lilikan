// Điểm Viết tiếp: chọn câu của dải dự phòng và dời điểm khi lưu xong (phiếu P-B76). Hàm thuần, không đọc bộ
// mẫu, để phiếu nối lệnh chỉ thay nguồn.
import type { EdResumeGetRes } from "../../types/gen/EdResumeGetRes";

export type ResumeOutcome = Pick<
  EdResumeGetRes,
  | "point_source"
  | "fallback"
  | "reason"
  | "lost_version_id"
  | "lost_archive_item"
>;

export const RESUME_CASES = [
  "lost_position",
  "document_start",
  "archived",
  "lost_version",
  "new_device",
  "lost_doc",
  "lost_doc_gone",
] as const;

export type ResumeCase = (typeof RESUME_CASES)[number];

// Ghép kết quả của lõi thành một ca của dải; `null` là không có dải.
export function resumeNotice({
  point_source: source,
  fallback,
  reason,
  lost_version_id: lostVersion,
}: ResumeOutcome): ResumeCase | null {
  // Không có gì để mở thì không có dải.
  if (source === null) return null;
  // Mất phiên bản thì nói về phiên bản, kể cả khi mở từ khung dự phòng. Ở khung dự phòng mã lỗi nói về Chương của
  // điểm đã lưu, nên không dùng nó để nói phiên bản đang ở Lưu trữ (phiếu P-E26).
  if (lostVersion !== null)
    return source === "saved_point" && reason?.code === "notfound.archived"
      ? "archived"
      : "lost_version";
  // Không dùng điểm đã lưu: hoặc máy chưa có điểm, hoặc cả Chương hay nhánh của điểm đã mất.
  if (source === "main_pane") {
    if (reason === null) return "new_device";
    return reason.code === "notfound.archived" ? "lost_doc" : "lost_doc_gone";
  }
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
  // Phiên bản đang mở. Bản đã mất không có tên: `ver_list` chỉ trả phiên bản đang dùng.
  readonly version: string;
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
    case "archived":
    case "lost_version":
      return { key, params: { main } };
    case "lost_doc":
    case "lost_doc_gone":
      return { key, params: { doc } };
    case "document_start":
      return { key, params: { version } };
  }
}

// Chỗ của điểm trên thẻ Viết tiếp. Không có số đoạn: điểm chỉ giữ ID đoạn (phiếu P-E26).
export type CardPlace =
  | {
      readonly kind: "chapter";
      readonly story: string;
      // `null` khi Chương không được đánh số.
      readonly no: number | null;
      readonly title: string;
      // Đã dịch: bản chính hay bản đang viết.
      readonly version: string;
    }
  | {
      readonly kind: "draft";
      // `null` khi Bản thảo không thuộc Truyện.
      readonly story: string | null;
      readonly title: string;
    };

export function placeMessage(place: CardPlace): NoticeMessage {
  if (place.kind === "draft")
    return place.story === null
      ? { key: "resume.card.place_alone", params: { title: place.title } }
      : {
          key: "resume.card.place_draft",
          params: { story: place.story, title: place.title },
        };
  const { story, no, title: chapter, version } = place;
  return no === null
    ? {
        key: "resume.card.place_unnumbered",
        params: { story, chapter, version },
      }
    : { key: "resume.card.place", params: { story, no, chapter, version } };
}

// Chỉ mở Lưu trữ khi trang đó có hàng để tô: phiên bản đã cất chưa có hàng nào (phiếu P-F20, ca 10).
export const inArchive = ({
  lost_archive_item: item,
}: Pick<ResumeOutcome, "lost_archive_item">): boolean => item !== null;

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
