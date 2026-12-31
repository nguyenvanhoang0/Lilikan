// Điểm Viết tiếp mà vỏ đưa vào đầu trang Thư viện (phiếu P-E73): một dòng dưới tiêu đề và một nút.
interface Failure {
  readonly error: unknown;
  readonly retry: () => void;
}

export type ResumeState =
  | { readonly kind: "loading" }
  // Máy này chưa có gì để viết tiếp.
  | { readonly kind: "none" }
  | ({ readonly kind: "error" } & Failure)
  | {
      readonly kind: "point";
      readonly line: string;
      // Bản và lần lưu, hiện khi rê chuột.
      readonly detail: string;
      // Vì sao đây không phải điểm đã lưu; `null` khi đúng là điểm đã lưu.
      readonly note: string | null;
      // Lượt đọc lại hay lượt mở vừa lỗi; điểm của lần trước vẫn dùng được.
      readonly failed: Failure | null;
    };

export interface ResumeHead {
  readonly state: ResumeState;
  readonly busy: boolean;
  readonly open: () => void;
}
