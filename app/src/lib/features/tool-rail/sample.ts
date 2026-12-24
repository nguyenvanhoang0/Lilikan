// Doc và ghi chú mẫu của màn cột công cụ (phiếu P-B64); không dùng trong app thật.
import type { DocContent } from "../../editor/create-editor";
import type { ViewState } from "../../shell/view-state";
import type { ParagraphNote } from "./notes";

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

// Cố ý không theo thứ tự đoạn, để thấy bảng tự xếp.
const NOTES: readonly ParagraphNote[] = [
  {
    id: "sample-letter",
    paragraphId: paragraphId(9),
    text: "Thằng Tư chưa biết lá thư.",
  },
  {
    id: "sample-tide",
    paragraphId: paragraphId(4),
    text: "Kiểm tra con nước trước cảnh ông Sáu chèo đò.",
  },
  {
    id: "sample-lamp",
    paragraphId: paragraphId(13),
    text: "Bà ngoại biết chuyện từ trước hay không?\n\nNếu biết: thêm một câu ở cảnh nồi nước lá, bà ngừng quạt khi nghe nhắc tới cầu.\n\nNếu không: đổi bóng trên vách thành bóng của Hạnh, để người đọc thấy cô mới là người giữ kín.",
  },
];

const MANY = 100;

// Ghi chú theo tình huống `?state=`: chưa có, nhiều (cận trên của miền hỗ trợ) hoặc bình thường.
export function sampleNotes(state: ViewState): readonly ParagraphNote[] {
  if (state === "first") return [];
  if (state !== "many") return NOTES;
  return Array.from({ length: MANY }, (_, index) => ({
    id: `sample-many-${index + 1}`,
    paragraphId: paragraphId(((index * 7) % LINES.length) + 1),
    text: `${index + 1}. ${NOTES[index % NOTES.length].text}`,
  }));
}
