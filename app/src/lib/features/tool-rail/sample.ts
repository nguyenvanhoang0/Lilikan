// Doc và ghi chú mẫu của màn cột công cụ (phiếu P-B64); không dùng trong app thật.
import type { DocContent } from "../../editor/create-editor";
import type { ViewState } from "../../shell/view-state";
import { NoteBook, type NoteStore } from "./note-book";
import type { Note } from "./notes";

const LINES = [
  "Gió chướng về sớm hơn mọi năm. Từ hiên nhà, Hạnh nghe tiếng tre gõ vào nhau, khô khốc, như ai đang đếm một thứ không muốn nói thành lời.",
  "Bà ngoại ngồi trên bậc cửa, quạt lửa cho nồi nước lá. Khói bay ngang sân rồi tan vào hàng dừa nước bên kia mương.",
  "«Con tính qua cầu thiệt hả?» Bà hỏi mà không ngẩng lên.",
  "Hạnh gấp lá thư lại. Bên kia cầu, đèn chài đã sáng. Ông Sáu không nói gì, chỉ chống sào cho con đò lùi khỏi bến.",
  "Gió thổi ngược, mặt sông gợn từng lớp như vảy cá. Nước đang ròng, để lộ chân cọc bám đầy hà.",
  "Cô nhớ hồi nhỏ cha hay cõng cô ra đây coi ghe hàng bông. Mỗi chiếc ghe có một tiếng máy riêng, cha nghe là biết của ai.",
  "Bây giờ chỉ còn tiếng máy của chiếc đò, đều đều, lẫn trong gió.",
  "«Mai con qua sớm nghe, cô Hạnh.» Ông Sáu nói vọng lại khi mũi đò đã quay ra giữa dòng.",
  "Thằng Tư đứng ở đầu cầu, tay còn cầm cái cần câu. Nó nhìn lá thư trong tay cô rồi nhìn đi chỗ khác.",
  "Hạnh cất thư vào túi áo. Giấy đã mềm vì mở ra gấp lại nhiều lần.",
  "Trên đường về, hai chị em không ai nói với ai câu nào. Bụi tre cuối xóm vẫn gõ, nhịp chậm hơn lúc chiều.",
  "Tới cổng, thằng Tư mới hỏi: «Thư của cha phải không chị?»",
  "Cô đứng lại. Trong nhà, bà ngoại đã thắp đèn, bóng bà in lên vách lá, lớn hơn người thật rất nhiều.",
  "«Vô ăn cơm đi,» cô nói. Rồi cô đi vòng ra sau hè, ngồi xuống cạnh lu nước, đợi cho tới khi gió dịu hẳn.",
  "Đêm đó nước lên tới bậc thềm thứ hai. Không ai trong nhà ngủ, nhưng cũng không ai lên tiếng.",
  "Gần sáng, Hạnh nghe tiếng sào chạm vào cầu ván. Ông Sáu tới sớm hơn đã hẹn.",
];

const paragraphId = (number: number) => `sample-p${number}`;

export const SAMPLE_PARAGRAPH_IDS = LINES.map((_, index) =>
  paragraphId(index + 1),
);

export const SAMPLE_CONTENT: DocContent = {
  type: "doc",
  content: LINES.map((text, index) => ({
    type: "paragraph",
    attrs: { id: paragraphId(index + 1) },
    content: [{ type: "text", text }],
  })),
};

const noteAt = (id: string, number: number, text: string): Note => {
  const start = { paragraph_id: paragraphId(number), offset: 0 };
  return {
    id,
    text,
    done: false,
    anchor: { id, state: "attached", start, end: start, excerpt: null },
    createdUtcMs: 0,
    updatedUtcMs: 0,
  };
};

// Cố ý không theo thứ tự đoạn, để thấy bảng tự xếp.
const NOTES: readonly Note[] = [
  noteAt("sample-letter", 9, "Thằng Tư chưa biết lá thư."),
  noteAt("sample-tide", 4, "Kiểm tra con nước trước cảnh ông Sáu chèo đò."),
  noteAt(
    "sample-lamp",
    13,
    "Bà ngoại biết chuyện từ trước hay không?\n\nNếu biết: thêm một câu ở cảnh nồi nước lá, bà ngừng quạt khi nghe nhắc tới cầu.\n\nNếu không: đổi bóng trên vách thành bóng của Hạnh, để người đọc thấy cô mới là người giữ kín.",
  ),
];

const MANY = 100;

// Ghi chú theo tình huống `?state=`: chưa có, nhiều (cận trên của miền hỗ trợ) hoặc bình thường.
function sampleNotes(state: ViewState): readonly Note[] {
  if (state === "first") return [];
  if (state !== "many") return NOTES;
  return Array.from({ length: MANY }, (_, index) =>
    noteAt(
      `sample-many-${index + 1}`,
      ((index * 7) % LINES.length) + 1,
      `${index + 1}. ${NOTES[index % NOTES.length].text}`,
    ),
  );
}

// Sổ giữ trong bộ nhớ của màn mẫu, không gọi lệnh nào.
export function sampleBook(state: ViewState): NoteBook {
  let rows = sampleNotes(state);
  let made = 0;
  const change = (id: string, next: Partial<Note>): Promise<Note> => {
    const note = rows.find((row) => row.id === id);
    if (!note) return Promise.reject(new Error(`No sample note ${id}`));
    const changed = { ...note, ...next };
    rows = rows.map((row) => (row.id === id ? changed : row));
    return Promise.resolve(changed);
  };
  const keep = (note: Note): Promise<Note> => {
    rows = [...rows, note];
    return Promise.resolve(note);
  };
  const anchorOf = ({
    place,
  }: Parameters<NoteStore["add"]>[2]): Note["anchor"] => {
    if (place.kind === "doc") return null;
    const start =
      place.kind === "range"
        ? place.start
        : { paragraph_id: place.paragraph_id, offset: 0 };
    return {
      id: `anchor-${(made += 1)}`,
      state: "attached",
      start,
      end: start,
      excerpt: null,
    };
  };
  return new NoteBook(
    {
      newOpId: () => `added-${(made += 1)}`,
      add: (id, text, target) =>
        keep({
          id,
          text,
          done: false,
          anchor: anchorOf(target),
          createdUtcMs: made,
          updatedUtcMs: made,
        }),
      update: (_, id, next) => change(id, next),
      remove: (_, id) => {
        rows = rows.filter((row) => row.id !== id);
        return Promise.resolve();
      },
      restore: (_, note) => keep(note),
      relink: (_, id, target) => change(id, { anchor: anchorOf(target) }),
      canResend: () => false,
    },
    rows,
  );
}
