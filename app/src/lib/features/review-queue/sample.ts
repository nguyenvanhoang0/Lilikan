// Kho mẫu chung của Cần xử lý và màn đưa việc về (phiếu P-B81). Câu chữ của từng việc là dữ liệu của nguồn nên
// nằm ở đây, không qua khóa dịch.
import { createSubscriber } from "svelte/reactivity";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import {
  findExisting,
  type RelinkResult,
  type RelinkTarget,
  type ReviewFinding,
  type ReviewItem,
  type ReviewSource,
  type ReviewState,
} from "./queue";

const MANY_COUNT = 100;
const SCENE = SAMPLE_WORKSPACE.review_queue[0]?.target_id ?? "scene";
const CHAPTER = "Chương 12 · Cầu Bến Gió";

export const SAMPLE_STORY = SAMPLE_WORKSPACE.stories[0]?.title ?? "";

const WHARF_PARAGRAPHS = [
  "Chiều xuống, nước bắt đầu ròng. Con đò của ông Sáu nằm nghiêng bên chân cầu.",
  "Hạnh đứng trên bậc đá, tay giữ lá thư gấp tư.",
  "Con đò qua sông lúc gió vừa nổi, mái chèo khua chậm dưới bến.",
  "Ông Sáu bước lên đầu cầu, nheo mắt nhìn con đò vừa cập bến.",
  "Gió thổi giạt tiếng mái chèo.",
  "Người đàn bà bán trầu gom mẹt, ngó lên trời rồi giục cháu về.",
  "«Bữa nay còn chuyến nào không ông?» Hạnh hỏi.",
  "Ông Sáu không trả lời ngay. Ông cột lại sợi dây neo, thử hai lần cho chắc.",
  "Bên kia sông, ngọn đèn đầu tiên đã thắp.",
  "Nước rút để lại một vệt bùn dài dưới chân cầu.",
];

const WHARF_RELINK: RelinkTarget = {
  name: "Đoạn ở bến gió",
  chapter: CHAPTER,
  origin_label: "bản 2.3",
  origin_text:
    "…con đò qua sông lúc gió lên, ông Sáu đứng ở đầu cầu nhìn theo cho tới khi mái chèo khuất hẳn…",
  paragraphs: WHARF_PARAGRAPHS.map((text, index) => ({
    paragraph_id: `wharf-${index + 1}`,
    text,
  })),
};

// Sáu nguồn của bảng «Cần xử lý: nguồn và việc làm tiếp» ở A26, mỗi nguồn một việc.
const FINDINGS: readonly ReviewFinding[] = [
  {
    source_part: "kt",
    dedupe_key: "dup:ong-sau",
    title: "Hai hồ sơ cùng tên Ông Sáu",
    subject: "Hồ sơ Wiki · Quyển 2",
    source_label: "Kiểm tra · Có thể trùng",
    need: "review",
    action: "So hồ sơ",
    place: "Kiểm tra › Có thể trùng",
    guide: "Ông Sáu · Mùa gió chướng. Mở lượt so hai hồ sơ đang đề xuất.",
  },
  {
    source_part: "wt",
    dedupe_key: "mark:ong-sau-roi-ben",
    title: "Mốc ông Sáu rời bến không khớp",
    subject: "Mốc · Chương 12",
    source_label: "Wiki × Timeline",
    need: "review",
    action: "Xem mâu thuẫn",
    place: "Wiki × Timeline › Tại mốc",
    guide:
      "Mở ô mâu thuẫn ở lần ông Sáu rời bến, giữ góc nhìn và mốc của căn cứ.",
  },
  {
    source_part: "gl",
    dedupe_key: "anchor:ben-gio",
    title: "Đoạn ở bến gió đã mất chỗ gắn",
    subject: "Chương · Chương 12",
    source_label: "Gắn lại · Chương 12",
    need: "relink",
    action: "Gắn lại đoạn",
    place: "Chương 12 › Gắn lại đoạn",
    guide: "Chọn đoạn theo căn cứ cũ «đò qua sông lúc gió lên».",
    relink: WHARF_RELINK,
  },
  {
    source_part: "tl",
    dedupe_key: `scene:${SCENE}`,
    title: "Cảnh đợi đò chưa có giờ kết thúc",
    subject: "Cảnh · Chương 12",
    source_label: "Timeline · Cầu Bến Gió",
    need: "time",
    action: "Gắn thời gian",
    place: "Timeline › Gắn thời gian vào cảnh",
    guide:
      "Điền giờ kết thúc của cảnh đợi đò. Nếu vẫn để Chưa biết, việc tiếp tục mở.",
  },
  {
    source_part: "xh",
    dedupe_key: "purge:nguoi-giu-den",
    title: "12 liên kết trỏ tới «Hồ sơ đã xóa»",
    subject: "Hồ sơ Wiki · Người giữ đèn",
    source_label: "Xóa hồ sơ · 19/12",
    need: "review",
    action: "Xem chỗ trỏ",
    place: "Cần xử lý › Lượt xóa «Người giữ đèn»",
    guide:
      "12 chỗ ở Chương 3, 7, 12. Sửa từng chỗ hoặc gỡ liên kết; việc đóng khi hết chỗ trỏ.",
  },
  {
    source_part: "lq",
    dedupe_key: "archive:quyen-3",
    title: "2 mốc trỏ tới Quyển 3 đã lưu trữ",
    subject: "Mốc · Quyển 3",
    source_label: "Lưu trữ Quyển · 30/11",
    need: "review",
    action: "Xem chỗ trỏ",
    place: "Timeline › Mốc trỏ tới Quyển 3",
    guide:
      "Hai mốc «Ra cửa sông» còn trỏ tới Chương trong Quyển 3. Khôi phục Quyển ở Lưu trữ hoặc gỡ mốc.",
  },
];

// Nguồn tự đặt tình trạng này: hồ sơ được so đã sửa sau khi việc vào danh sách.
const STALE_FINDING: ReviewFinding = {
  source_part: "kt",
  dedupe_key: "dup:sau-lai-do",
  title: "Hai hồ sơ có thể trùng: Ông Sáu và Sáu lái đò",
  subject: "Hồ sơ Wiki · Quyển 2",
  source_label: "Kiểm tra · Có thể trùng",
  need: "review",
  action: "So hồ sơ",
  place: "Kiểm tra › Có thể trùng",
  guide: "Hồ sơ Sáu lái đò đã được sửa sau khi việc này vào danh sách.",
};

// Phát hiện của màn `review-source`: việc đầu đã có trong danh sách, hai việc sau thì chưa.
export const SAMPLE_FINDINGS: readonly ReviewFinding[] = [
  ...FINDINGS.slice(0, 1),
  {
    source_part: "wt",
    dedupe_key: "mark:hanh-nhan-thu",
    title: "Mốc Hạnh nhận thư không khớp",
    subject: "Mốc · Chương 14",
    source_label: "Wiki × Timeline",
    need: "review",
    action: "Xem mâu thuẫn",
    place: "Wiki × Timeline › Tại mốc",
    guide:
      "Mở ô mâu thuẫn ở lần Hạnh nhận thư, giữ góc nhìn và mốc của căn cứ.",
  },
  {
    source_part: "tl",
    dedupe_key: "scene:qua-song",
    title: "Cảnh qua sông chưa có giờ bắt đầu",
    subject: "Cảnh · Chương 14",
    source_label: "Timeline · Ngọn đèn dầu",
    need: "time",
    action: "Gắn thời gian",
    place: "Timeline › Gắn thời gian vào cảnh",
    guide:
      "Điền giờ bắt đầu của cảnh qua sông. Nếu vẫn để Chưa biết, việc tiếp tục mở.",
  },
];

// Wiki × Timeline tắt ở tình huống `off`.
export function sampleHiddenSources(
  situation: ViewState,
): readonly ReviewSource[] {
  return situation === "off" ? ["wt"] : [];
}

function toItem(finding: ReviewFinding, state: ReviewState): ReviewItem {
  return {
    ...finding,
    item_id: `${finding.source_part}/${finding.dedupe_key}`,
    item_kind: null,
    state,
  };
}

function initialItems(situation: ViewState): ReviewItem[] {
  if (situation === "first") return [];
  const findings = [...FINDINGS];
  if (situation === "many")
    for (let number = FINDINGS.length + 1; number <= MANY_COUNT; number++) {
      const base = FINDINGS[number % FINDINGS.length];
      if (base)
        findings.push({
          ...base,
          title: `${base.title} · ${number}`,
          dedupe_key: `${base.dedupe_key}:${number}`,
        });
    }
  return [
    ...findings.map((finding) => toItem(finding, "open")),
    toItem(STALE_FINDING, "stale"),
  ];
}

export class ReviewStore {
  #items: readonly ReviewItem[];
  #situation: ViewState;
  #paragraphChanges: boolean;
  #notify: () => void = () => undefined;
  #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  constructor(situation: ViewState, paragraphChanges: boolean) {
    this.#items = initialItems(situation);
    this.#situation = situation;
    this.#paragraphChanges = paragraphChanges;
  }

  get items(): readonly ReviewItem[] {
    this.#subscribe();
    return this.#items;
  }

  get situation(): ViewState {
    this.#subscribe();
    return this.#situation;
  }

  // «Thử lại» và «Mở lại»: lần sau đọc được kho.
  retry(): void {
    this.#situation = "normal";
    this.#notify();
  }

  add(finding: ReviewFinding): void {
    if (findExisting(this.#items, finding)) return;
    this.#set([...this.#items, toItem(finding, "open")]);
  }

  remove(finding: ReviewFinding): void {
    const existing = findExisting(this.#items, finding);
    this.#set(this.#items.filter((item) => item !== existing));
  }

  setState(id: string, state: ReviewState): void {
    this.#patch(id, { state });
  }

  relink(id: string, paragraphId: string): RelinkResult {
    const target = this.#items.find((item) => item.item_id === id)?.relink;
    if (this.#paragraphChanges && target) {
      this.#paragraphChanges = false;
      this.#patch(id, {
        relink: {
          ...target,
          paragraphs: target.paragraphs.map((paragraph) =>
            paragraph.paragraph_id === paragraphId
              ? { ...paragraph, text: `${paragraph.text} Trời sẫm dần.` }
              : paragraph,
          ),
        },
      });
      return "para_changed";
    }
    this.setState(id, "done");
    return "saved";
  }

  #patch(id: string, change: Partial<ReviewItem>): void {
    this.#set(
      this.#items.map((item) =>
        item.item_id === id ? { ...item, ...change } : item,
      ),
    );
  }

  #set(items: readonly ReviewItem[]): void {
    this.#items = items;
    this.#notify();
  }
}

const stores = new Map<string, ReviewStore>();

// Mỗi tình huống một kho riêng, hai màn cùng tình huống dùng chung, giữ tới khi tải lại trang.
export function sampleStore(
  situation: ViewState,
  sampleCase: string | null,
): ReviewStore {
  const paragraphChanges = sampleCase === "para_changed";
  const key = `${situation}/${paragraphChanges}`;
  let store = stores.get(key);
  if (!store) {
    store = new ReviewStore(situation, paragraphChanges);
    stores.set(key, store);
  }
  return store;
}
