// Ngôn ngữ chọn được khi tạo bản dịch hoặc thuật ngữ, và tên hiện cho tác giả (phiếu P-E12).

// Có cả tiếng Việt: màn nào cần hai ngôn ngữ khác nhau thì tự báo khi trùng.
export const TRANSLATION_LANGUAGES: readonly string[] = [
  "en",
  "ja",
  "ko",
  "zh",
  "fr",
  "de",
  "es",
  "th",
  "vi",
];

const NAMES = new Intl.DisplayNames(["vi"], { type: "language" });

// Tên tiếng Việt của mã ngôn ngữ («Tiếng Anh»). Mã lạ mà tác giả đã lưu thì hiện nguyên mã.
export function vietnameseLanguageName(tag: string): string {
  try {
    return NAMES.of(tag) ?? tag;
  } catch {
    return tag;
  }
}
