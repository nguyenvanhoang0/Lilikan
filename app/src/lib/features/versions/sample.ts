// Phiên bản mẫu của Doc «Cầu Bến Gió» (phiếu P-B82), dựng từ `SAMPLE_WORKSPACE` và phần còn thiếu ghi ngay ở đây.
// Trạng thái ở mức mô-đun: cột và cửa sổ lớn là hai bản chạy cùng lúc, trang so sánh cũng đọc lại đúng bản vừa tạo.
// Tải lại trang thì về như đầu.
import { createSubscriber } from "svelte/reactivity";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import { viewState } from "../../shell/view-state";
import type { DocVersionInfo } from "../../types/gen/DocVersionInfo";
import type { RevisionInfo } from "../../types/gen/RevisionInfo";
import type { VerListRes } from "../../types/gen/VerListRes";
import type { JsonValue } from "../../types/gen/serde_json/JsonValue";
import {
  createVersion,
  recordWrite,
  setMain,
  setWorking,
  versionOf,
  type VersionBook,
} from "../../workspace/version-book";

const BRIDGE = "00000000-0000-0000-0000-000000000014";
const MANY = 60;
const HOUR_MS = 3_600_000;

// Lõi chưa có lệnh xem trước, nên hai số này là số mẫu.
export const SAMPLE_IMPACT = { notes: 3, scenes: 1 } as const;

const doc = SAMPLE_WORKSPACE.docs.find((item) => item.doc_id === BRIDGE);
const first = SAMPLE_WORKSPACE.doc_versions.find(
  (item) => item.doc_id === BRIDGE,
);

export const SAMPLE_TITLE = doc?.title ?? "";

const LINES = [
  "Hạnh nghe tiếng mái chèo chạm thành ghe ở Bến Gió.",
  "Nước đang ròng. Dưới chân cầu, mấy hàng cọc lộ ra, hà bám trắng tới ngang gối. Gió đẩy mùi bùn non lên tận đầu dốc.",
  "Ông Sáu ngồi ở mũi đò, lưng quay về phía bến. Ông không ngoái lại, chỉ đưa tay ra dấu là còn sớm.",
  "Hạnh nhìn xuống mặt nước, đợi chuyến đò về. Lá thư trong túi áo cấn vào sườn mỗi lần cô thở mạnh.",
  "«Con tính qua cầu thiệt hả?» Câu hỏi của bà ngoại hồi chiều vẫn còn nguyên trong đầu, cả giọng, cả tiếng quạt lửa.",
  "Cô đếm nhịp ván. Hai mươi mốt tấm, tấm thứ chín đã thay, màu gỗ nhạt hơn mấy tấm còn lại.",
  "Bên kia, đèn chài sáng thành một dãy. Có ngọn chao, có ngọn đứng im như ai cầm chặt.",
  "Thằng Tư chạy tới đầu cầu rồi đứng lại. Nó không gọi, chỉ giơ cái đèn bão lên cao cho chị thấy đường.",
  "Gió lặng đi một chút. Nghe được cả tiếng cá quẫy dưới chân cọc.",
  "Hạnh bước lên tấm ván đầu tiên. Cầu rung nhẹ, rồi quen với sức nặng của cô.",
  "Đi được nửa cầu thì cô dừng. Từ chỗ này nhìn về, nhà bà chỉ còn là một đốm vàng nhỏ bằng hạt bắp.",
  "Ông Sáu chống sào. Con đò lùi khỏi bến, mũi quay chậm về phía dòng.",
  "«Mai con qua sớm nghe, cô Hạnh.» Tiếng ông vọng lại, lẫn trong gió.",
  "Hạnh gấp lá thư lại, bỏ vào túi.",
];

const paragraph = (id: string, text: string, bold = false): JsonValue => ({
  type: "paragraph",
  attrs: { id },
  content: [{ type: "text", text, ...(bold && { marks: [{ type: "bold" }] }) }],
});

const content = (paragraphs: readonly JsonValue[]): JsonValue => ({
  type: "doc",
  content: [...paragraphs],
});

const old = LINES.map((text, index) => paragraph(`p${index + 1}`, text));
const FIRST_CONTENT = content(old);

// Bản viết lại, có đủ mọi kiểu khác: thêm ở đầu, dời kèm sửa (p11), sửa (p4), dời (p9), đổi định dạng (p7), bớt ở
// cuối (p14).
export const WRITTEN_CONTENT = content([
  paragraph("new-1", "Gió chướng về từ nửa đêm. Tới sáng thì cả cây cầu kêu."),
  ...old.slice(0, 2),
  paragraph(
    "p11",
    "Ra tới giữa cầu thì cô dừng. Nhìn về, nhà bà chỉ còn một đốm vàng.",
  ),
  ...old.slice(2, 3),
  paragraph(
    "p4",
    "Hạnh nhìn xuống mặt nước, đợi đèn bến tắt. Lá thư trong túi áo cấn vào sườn mỗi lần cô thở mạnh.",
  ),
  ...old.slice(4, 5),
  ...old.slice(8, 9),
  ...old.slice(5, 6),
  paragraph("p7", LINES[6] ?? "", true),
  ...old.slice(7, 8),
  ...old.slice(9, 10),
  ...old.slice(11, 13),
]);

const sampleId = (kind: string, number: number): string =>
  `${kind}-0000-5000-8000-${String(number).padStart(12, "0")}`;
const versionId = (number: number): string =>
  number === 1 && first ? first.version_id : sampleId("5e820000", number);
const revisionId = (number: number): string => sampleId("4e820000", number);

function buildBook(count: number, mainAuto: boolean): VersionBook {
  const start = first?.created_utc_ms ?? 0;
  const versions: DocVersionInfo[] = [];
  const revisions: RevisionInfo[] = [];
  const contents: Record<string, JsonValue> = {};
  for (let number = 1; number <= count; number += 1) {
    const created_utc_ms = start + (number - 1) * HOUR_MS;
    const parent = number === 1 ? null : revisionId(number - 1);
    versions.push({
      version_id: versionId(number),
      version_no: number,
      label: number === 1 ? (first?.label ?? null) : null,
      source_revision_id: parent,
      tip_revision_id: revisionId(number),
      created_utc_ms,
    });
    revisions.push({
      revision_id: revisionId(number),
      version_id: versionId(number),
      parent_revision_id: parent,
      save_kind: "manual",
      is_content_write: number === 1,
      saved_utc_ms: created_utc_ms,
    });
    contents[revisionId(number)] = FIRST_CONTENT;
  }
  const list: VerListRes = {
    main_version_id: versionId(1),
    main_auto: mainAuto,
    working_revision_id: revisionId(count),
    versions,
    revisions,
    checkpoints: [],
    last_day: { day_points: [], latest_saves: [] },
    before_splits: [],
  };
  return { list, contents };
}

export class SampleVersions {
  #book: VersionBook;
  // Mốc mà lõi không còn, và mốc màn đã biết là không còn.
  readonly #missing: ReadonlySet<string>;
  #gone: ReadonlySet<string> = new Set();
  #written = false;
  #notify: () => void = () => undefined;
  // Báo cho nơi vẽ đọc lại khi sổ đổi, cùng cách với `shell/toast.ts`.
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
    return () => {
      this.#notify = () => undefined;
    };
  });

  constructor(book: VersionBook, missing: readonly string[] = []) {
    this.#book = book;
    this.#missing = new Set(missing);
  }

  get book(): VersionBook {
    this.#subscribe();
    return this.#book;
  }

  get gone(): ReadonlySet<string> {
    this.#subscribe();
    return this.#gone;
  }

  #write(book: VersionBook): void {
    this.#book = book;
    this.#notify();
  }

  // Có mở được phiên bản này không; không thì nhớ lại để hàng của nó báo.
  reach(id: string): boolean {
    if (versionOf(this.#book.list, id) && !this.#missing.has(id)) return true;
    this.#gone = new Set([...this.#gone, id]);
    this.#notify();
    return false;
  }

  create(label: string | null): DocVersionInfo | undefined {
    const version_id = globalThis.crypto.randomUUID();
    this.#write(
      createVersion(this.#book, {
        version_id,
        revision_id: globalThis.crypto.randomUUID(),
        label,
        now: Date.now(),
      }),
    );
    return versionOf(this.#book.list, version_id);
  }

  // Trả bản chính sau khi đặt.
  setMain(id: string | null): DocVersionInfo | undefined {
    this.#write(setMain(this.#book, id));
    return versionOf(this.#book.list, this.#book.list.main_version_id);
  }

  setWorking(id: string): void {
    this.#write(setWorking(this.#book, id));
  }

  // `?case=written` chỉ ghi một lần cho mỗi lượt vào tham số đó: quay lại từ trang so sánh, hay hai bản của bảng cùng
  // chạy, không ghi thêm.
  followCase(value: string | null): void {
    const wanted = value === "written";
    if (wanted && !this.#written)
      this.#write(
        recordWrite(this.#book, {
          revision_id: globalThis.crypto.randomUUID(),
          content: WRITTEN_CONTENT,
          now: Date.now(),
        }),
      );
    this.#written = wanted;
  }
}

const BOOKS = {
  // Tác giả đã tự chọn v1.
  normal: () => new SampleVersions(buildBook(1, false)),
  first: () => new SampleVersions(buildBook(1, true)),
  many: () => new SampleVersions(buildBook(MANY, false)),
  missing: () => new SampleVersions(buildBook(3, false), [versionId(2)]),
};
const opened = new Map<string, SampleVersions>();

// Sổ của tình huống đang xem; đổi giữa Bình thường, Chỉ đọc, Kho bận vẫn là một sổ.
export function sampleVersions(params: URLSearchParams): SampleVersions {
  const state = viewState(params);
  const key =
    params.get("case") === "missing"
      ? "missing"
      : state === "first" || state === "many"
        ? state
        : "normal";
  const known = opened.get(key);
  if (known) return known;
  const created = BOOKS[key]();
  opened.set(key, created);
  return created;
}

// Địa chỉ trang so sánh. Mang theo tình huống và `?case=missing` để trang đó đọc cùng một sổ.
export function compareHref(
  from: URLSearchParams,
  target: Readonly<Record<string, string>>,
): string {
  const next = new URLSearchParams(target);
  const state = viewState(from);
  if (state !== "normal") next.set("state", state);
  if (from.get("case") === "missing") next.set("case", "missing");
  return `#/p/version-compare-sample?${next.toString()}`;
}
