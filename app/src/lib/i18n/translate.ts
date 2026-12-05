// Hạ tầng chữ giao diện `t()` (phiếu P-B02, quy ước mã §5).
// Tự viết thay vì dùng thư viện: hiện chỉ cần tra khóa và thay tham số, chưa cần số nhiều hay định dạng ICU.
// Mỗi ngôn ngữ là một tệp `<mã>.json` cạnh tệp này; thêm `en.json` không phải sửa thành phần nào.

export type Messages = Readonly<Record<string, string>>;
export type MessageParams = Readonly<Record<string, string | number>>;

const files = import.meta.glob<Messages>("./*.json", {
  eager: true,
  import: "default",
});

// Bảng chữ theo mã ngôn ngữ, lấy từ tên tệp (`./vi.json` → `vi`).
const CATALOGS: Readonly<Record<string, Messages>> = Object.fromEntries(
  Object.entries(files).map(([path, messages]) => [
    path.slice(2, -".json".length),
    messages,
  ]),
);

// Ngôn ngữ giao diện V1 mặc định là tiếng Việt; bộ đổi ngôn ngữ nối vào đây khi có thiết lập `ui.lang`.
const DEFAULT_LOCALE = "vi";

const PLACEHOLDER = /\{(\w+)\}/g;

// Thay `{name}` bằng tham số cùng tên. Thiếu giá trị thì giữ nguyên `{name}` và cảnh báo khi dev
// (quy ước mã §5, quyết định 05/12).
export function format(
  template: string,
  params?: MessageParams,
  key = template,
): string {
  return template.replace(PLACEHOLDER, (whole, name: string) => {
    if (params && Object.hasOwn(params, name)) return String(params[name]);
    if (import.meta.env.DEV)
      console.warn(`missing i18n param: ${name} in ${key}`);
    return whole;
  });
}

// Tra khóa trong một bảng chữ; khóa thiếu trả chính khóa và cảnh báo khi chạy dev.
export function lookup(
  messages: Messages,
  key: string,
  params?: MessageParams,
): string {
  if (!Object.hasOwn(messages, key)) {
    if (import.meta.env.DEV) console.warn(`missing i18n key: ${key}`);
    return key;
  }
  return format(messages[key], params, key);
}

export function t(key: string, params?: MessageParams): string {
  return lookup(CATALOGS[DEFAULT_LOCALE] ?? {}, key, params);
}
