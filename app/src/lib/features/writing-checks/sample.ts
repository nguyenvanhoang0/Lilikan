// Chương 12 và bản thảo mẫu của Kiểm tra (phiếu P-B98). Câu chữ ở đây là dữ liệu nên không qua khóa dịch. Thay đổi
// giữ trong bộ nhớ, tải lại trang thì về như đầu.
import { createSubscriber } from "svelte/reactivity";
import type { DocContent } from "../../editor/create-editor";
import type { ViewState } from "../../shell/view-state";
import { CheckBook } from "./check-book";
import type { CheckParagraph } from "./tokens";
import type { WikiCandidate, WikiEntry, WikiNames } from "./wiki";

export type SampleDoc = "chapter" | "draft" | "english";

export const SAMPLE_GOAL = 2000;
export const SAMPLE_REVIEW_COUNT = 2;
const MANY_WORDS = 20_000;

const CHAPTER = [
  "Hạnh đứng trên Cầu Bến Gió, tay vịn lan can như người đang chờ một chuyến đò đã trễ từ mùa nước trước. Trời chưa tối hẳn.",
  "Dưới chân cầu, nước ròng để lộ mấy cọc gỗ mục. Hà bám trắng từng vòng, vòng nào cũng sắc.",
  "Bên quán, Bà ngoại ngó ra bến như người đang đếm từng chiếc ghe về. Bà không gọi cháu.",
  "Hạnh mở Lá thư gấp tư lần nữa. Nét mực đã nhòe, chỉ còn đọc được tên bến và một ngày tháng.",
  "Sau quán là bụi tre già. Tre cọ vào nhau kẽo kẹt, lá tre rụng kín lối mòn, thêm một gốc tre bật rễ nằm vắt ngang bờ rạch.",
  "Hạnh nhìn con đò, nhìn mái dầm gác trên mui, rồi nhìn xuống đôi tay mình. Chẳng ai nhìn lại.",
  "Người ta kể Sáu lái đò từng chở cha cô sang bên kia đúng đêm nước lên. Nói tới đó thì ai cũng thôi.",
  "Trời sập tối. Gió từ cửa sông mang theo mùi bùn non. Ngọn đèn quán chao một cái trong gió rồi đứng yên. Ông Sáu kéo ghe vào. Rồi gió đổi hướng, tấm bạt trên mui phồng lên như ngực người vừa nín thở.",
  "“Nếu đêm ấy nước không lên, nếu chiếc ghe của cha cháu đừng rời bến trước khi gió trở, thì chắc bây giờ ông đã không phải ngồi đây kể lại cho cháu nghe từng khúc sông, từng tiếng gọi mà tới nay ông vẫn còn nghe.” Lát sau gió lùa qua kẽ ván như ai huýt sáo. Hạnh so vai, đợi gió ngớt. Hỏi xong thấy mình lỡ lời. Ông già lấy bình trà, rót đầy mấy chén sành, đẩy một chén về phía khách. Trà nguội, chát, thoang thoảng mùi khói bếp. Dưới sàn, nước vỗ lõm bõm vào chân cột. Xa hơn, chiếc đuôi tôm lịm dần sau rặng bần. Chiếc radio cũ rè rè đọc bản tin thủy triều, đọc hết tờ này sang tờ khác, giọng đều như người tụng kinh. Hạnh đếm thầm từng con số. Mười hai giờ đêm, đỉnh triều. Ba giờ sáng, nước đứng. Cha đi vào khoảng giữa hai con số ấy, chẳng ai biết chính xác lúc nào, hỏi cả bến cũng chỉ thấy lắc đầu. Trong ngăn kéo quầy hàng còn cuốn sổ nợ bìa xanh, trang cuối ghi tên cha kèm món tiền nhỏ chưa trả. Ông Sáu bảo cứ để vậy. Món nợ còn đó thì người còn đường về.",
  "Cô đứng dậy. Cô bước ra hiên. Cô nghe bỗng có tiếng dầm khua. Cô nín thở. Mặt sông bỗng sáng lên rồi tắt. Con chó già bỗng sủa một tiếng.",
  "Mọi thứ lặng đi. Bờ bên kia chỉ còn một vệt đen dài.",
  "Ông Sáu không trả lời ngay mà cúi xuống nhặt sợi dây neo sũng nước, vắt ráo, quấn từng vòng quanh khuỷu tay, treo lên móc sắt cạnh cửa, rồi mới quay lại nhìn thẳng vào mắt Hạnh: “Cha cháu dặn đừng tìm.” Hạnh lặng người.",
  "Gian quán lặng như đáy giếng. Ngoài kia Gió chướng đã về.",
  "Hạnh gấp Lá thư gấp tư theo nếp cũ, cất vào túi áo. Sáng mai có chuyến đò sớm.",
];

const ENGLISH = [
  "Hanh stood on the bridge and watched the ferry drift. The wind came up the river, turned at the pier, and died.",
  "Then the wind rose again. She pulled her collar close and waited for the wind to pass, but the lamps along the bank were already swinging.",
  "The old man said nothing at first, only bent down to pick up the wet mooring rope, wrung it out, looped it around his elbow, and hung it on the iron hook beside the door.",
];

const DRAFT = [
  "Ghi vội vài dòng về bến. Đò sang sông, đò về bến, đò nằm chờ khách.",
  "Hỏi lại Ông Sáu về mùa nước năm ấy.",
];

const WIKI: readonly WikiEntry[] = [
  { id: "hanh", name: "Hạnh", aliases: [], kind: "Nhân vật" },
  { id: "sau", name: "Ông Sáu", aliases: ["ông già"], kind: "Nhân vật" },
  { id: "ba-ngoai", name: "Bà ngoại", aliases: [], kind: "Nhân vật" },
  { id: "la-thu", name: "Lá thư gấp tư", aliases: [], kind: "Đồ vật" },
  {
    id: "cha-hanh",
    name: "Cha Hạnh",
    aliases: ["cha cô", "cha cháu"],
    kind: "Nhân vật",
  },
  { id: "cau", name: "Cầu Bến Gió", aliases: [], kind: "Địa điểm" },
  { id: "gio-chuong", name: "Gió chướng", aliases: [], kind: "Khái niệm" },
];

const CANDIDATES: readonly WikiCandidate[] = [
  { id: "sau-lai-do", text: "Sáu lái đò", entryId: "sau" },
];

const LINES: Record<SampleDoc, readonly string[]> = {
  chapter: CHAPTER,
  draft: DRAFT,
  english: ENGLISH,
};

export function sampleParagraphs(
  situation: ViewState,
  doc: SampleDoc = "chapter",
): CheckParagraph[] {
  if (situation === "first") return [{ id: `${doc}-1`, text: "" }];
  const lines = LINES[doc];
  const words = lines.join(" ").split(" ").length;
  const copies = situation === "many" ? Math.ceil(MANY_WORDS / words) + 1 : 1;
  return Array.from({ length: copies * lines.length }, (_, index) => ({
    id: `${doc}-${index + 1}`,
    text: lines[index % lines.length],
  }));
}

export function sampleContent(
  situation: ViewState,
  doc: SampleDoc,
): DocContent {
  return {
    type: "doc",
    content: sampleParagraphs(situation, doc).map(({ id, text }) => ({
      type: "paragraph",
      attrs: { id },
      ...(text === "" ? {} : { content: [{ type: "text", text }] }),
    })),
  };
}

export class CheckSample {
  readonly book = new CheckBook();
  #linked: readonly string[] = [];
  #notify: () => void = () => undefined;
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
    return () => {
      this.#notify = () => undefined;
    };
  });

  // Tên đã gắn thành bí danh của hồ sơ, nên không còn chờ xác nhận.
  get wiki(): WikiNames {
    this.#subscribe();
    const linked = CANDIDATES.filter(({ id }) => this.#linked.includes(id));
    return {
      entries: WIKI.map((entry) => ({
        ...entry,
        aliases: [
          ...entry.aliases,
          ...linked
            .filter(({ entryId }) => entryId === entry.id)
            .map(({ text }) => text),
        ],
      })),
      candidates: CANDIDATES.filter((item) => !linked.includes(item)),
    };
  }

  link(id: string): void {
    this.#linked = [...this.#linked, id];
    this.#notify();
  }

  unlink(id: string): void {
    this.#linked = this.#linked.filter((item) => item !== id);
    this.#notify();
  }
}

const samples = new Map<string, CheckSample>();

// Màn công cụ đóng rồi mở lại vẫn giữ điều đã bỏ qua.
export function checkSample(key: string): CheckSample {
  const known = samples.get(key);
  if (known) return known;
  const sample = new CheckSample();
  samples.set(key, sample);
  return sample;
}
