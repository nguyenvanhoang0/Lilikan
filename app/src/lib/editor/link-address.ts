// Địa chỉ mà một liên kết được trỏ tới (phiếu P-F07, Bất biến 3). Lõi có cùng luật ở `n1_vault/link_address.rs`.
// Bộ kiểm của gói liên kết cho qua cả `ftp`, `tel`, `sms` nên không dùng.
const WEB = /^https?:\/\/[^\s/?#]/i;
const MAIL = /^mailto:[^\s?]/i;
// Trình duyệt bỏ các ký tự này khi đọc địa chỉ, nên `java\tscript:` thành địa chỉ khác với chữ nhìn thấy.
const CONTROL = /\p{Cc}/u;

// Trả địa chỉ đã bỏ khoảng trắng hai đầu; `null` khi không được phép.
export function linkAddress(value: unknown): string | null {
  if (typeof value !== "string") return null;
  const address = value.trim();
  if (CONTROL.test(address)) return null;
  return WEB.test(address) || MAIL.test(address) ? address : null;
}

// Địa chỉ tác giả gõ trong hộp Liên kết: quen gõ `lilikan.vn` thì thêm `https://` (phiếu P-F88, ca 15). Có sẵn phần
// `…:` ở đầu thì để nguyên cho `linkAddress` xét, nên `javascript:`, `file:` vẫn bị từ chối.
export function completeAddress(typed: string): string {
  const address = typed.trim();
  const bare =
    address.includes(".") &&
    !/[\s@]/.test(address) &&
    !/^[^/?#]*:/.test(address);
  const completed = `https://${address}`;
  return bare && linkAddress(completed) !== null ? completed : address;
}
