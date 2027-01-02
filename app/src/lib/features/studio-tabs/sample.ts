// Bản mẫu của Soạn thảo nhiều tab (phiếu P-B63); không dùng trong app thật.
import type { DocContent } from "../../editor/create-editor";
import {
  createWorkspace,
  openFrame,
  setLayout,
  setMain,
} from "../../workspace/tabs";
import type { NewFrame, Workspace } from "../../workspace/tabs";

export interface SampleDoc extends NewFrame {
  // Dòng nhỏ trên tên tài liệu, ví dụ «Mùa gió chướng › Quyển 2».
  readonly kicker: string;
  readonly lang: string;
  readonly content: DocContent;
}

function paragraphs(prefix: string, lines: readonly string[]): DocContent {
  return {
    type: "doc",
    content: lines.map((text, index) => ({
      type: "paragraph",
      attrs: { id: `${prefix}${index + 1}` },
      content: [{ type: "text", text }],
    })),
  };
}

export const CHAPTER_12: SampleDoc = {
  docId: "sample-chapter-12",
  title: "Cầu Bến Gió",
  label: "Chương 12 · Cầu Bến Gió",
  kicker: "Mùa gió chướng › Quyển 2",
  role: "side",
  lang: "vi",
  content: paragraphs("c12-", [
    "Hạnh gấp lá thư lại. Bên kia cầu, đèn chài đã sáng. Ông Sáu không nói gì, chỉ chống sào cho con đò lùi khỏi bến.",
    "Gió chướng thổi ngược, mặt sông gợn từng lớp như vảy cá.",
    "«Mai con qua sớm nghe, cô Hạnh.»",
  ]),
};

export const CHAPTER_11: SampleDoc = {
  docId: "sample-chapter-11",
  title: "Bên kia mùa nước lớn",
  label: "Chương 11 · Bên kia mùa nước lớn",
  kicker: "Mùa gió chướng › Quyển 2",
  role: "side",
  lang: "vi",
  content: paragraphs("c11-", [
    "Nước rút khỏi sân từ hôm rằm, để lại một vệt bùn ngang chân vách.",
    "Hạnh nhận ra nét chữ nghiêng của cha trên phong thư đã ố.",
    "Thằng Tư đứng ngoài hiên, hỏi thư của ai. Cô nói không phải của ai hết.",
  ]),
};

// Khung thứ ba để xem đủ Ba cột và tab con; cũng là mẫu của vai trò Tài liệu.
export const NOTES: SampleDoc = {
  docId: "sample-notes",
  title: "Ghi chép về Bến Gió",
  label: "Ghi chép về Bến Gió",
  kicker: "Mùa gió chướng",
  role: "doc",
  lang: "vi",
  content: paragraphs("note-", [
    "Kiểm tra con nước trước cảnh ông Sáu chèo đò.",
    "Thằng Tư chưa biết lá thư.",
  ]),
};

// Bản thứ tư để thử tab đã đủ ba khung (phiếu P-B99).
export const CHAPTER_10: SampleDoc = {
  docId: "sample-chapter-10",
  title: "Con nước rằm",
  label: "Chương 10 · Con nước rằm",
  kicker: "Mùa gió chướng › Quyển 2",
  role: "side",
  lang: "vi",
  content: paragraphs("c10-", [
    "Nước lên từ nửa đêm, liếm qua bậc thềm thứ hai.",
    "Ông Sáu buộc lại đò, không đợi khách.",
  ]),
};

export const SAMPLE_DOCS: readonly SampleDoc[] = [
  CHAPTER_12,
  CHAPTER_11,
  NOTES,
  CHAPTER_10,
];

// Không gian mở đầu: tab viết Một khung, Chương 12 là khung Chính đang sửa.
export function sampleWorkspace(): Workspace {
  const { docId, title, label, role } = CHAPTER_12;
  const space = createWorkspace();
  const opened = openFrame(space, space.activeId, {
    docId,
    title,
    label,
    role,
  });
  const frame = opened.tabs[0]?.frames[0];
  return setLayout(
    frame ? setMain(opened, frame.id) : opened,
    opened.activeId,
    "one",
  );
}
