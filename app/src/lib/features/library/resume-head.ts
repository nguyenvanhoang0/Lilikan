// Điểm Viết tiếp mà vỏ đưa vào đầu trang Thư viện (phiếu P-E73): một dòng dưới tiêu đề và một nút.
// `failed` ở một trạng thái: lượt đọc lại hay lượt mở vừa lỗi, dòng và nút của lần trước vẫn dùng được (phiếu P-E79).
export interface ResumeFailure {
  readonly error: unknown;
  readonly retry: () => void;
}

export type ResumeState =
  | { readonly kind: "loading" }
  // Máy này chưa có gì để viết tiếp.
  | { readonly kind: "none" }
  | ({ readonly kind: "error" } & ResumeFailure)
  // Chỗ viết lần trước đã vào Lưu trữ, không còn gì khác để viết tiếp (phiếu P-F20, ca 8b).
  | {
      readonly kind: "archived";
      readonly line: string;
      readonly view: () => void;
      readonly failed: ResumeFailure | null;
    }
  | {
      readonly kind: "point";
      // Cả dòng là `lead`, `title` rồi `tail`. Hẹp thì `title`, tên Chương hay bản thảo, co trước (phiếu P-F97).
      readonly lead: string;
      readonly title: string;
      readonly tail: string;
      // Cả dòng, rồi bản và lần lưu; hiện khi rê chuột.
      readonly detail: string;
      // Vì sao đây không phải điểm đã lưu; `null` khi đúng là điểm đã lưu.
      readonly note: string | null;
      readonly failed: ResumeFailure | null;
    };

// Ghi chú lúc dừng và cột mốc đã ghim (phiếu P-F49). `open` trống khi chưa có Truyện nào để mở Hành trình viết.
export interface ResumeJourney {
  readonly note: {
    readonly text: string;
    readonly open: (() => void) | null;
    readonly hide: () => void;
  } | null;
  readonly pin: {
    readonly text: string;
    readonly open: (() => void) | null;
  } | null;
}

export interface ResumeHead {
  readonly state: ResumeState;
  // Vắng ở vỏ không nối Hành trình viết.
  readonly journey?: ResumeJourney;
  readonly busy: boolean;
  readonly open: () => void;
}
