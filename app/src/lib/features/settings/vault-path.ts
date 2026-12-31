// Đường dẫn thư mục kho ở giao diện (phiếu P-G43): tên để hiện và thư mục con cho kho mới. Lõi vẫn kiểm lại đích.

const RESERVED = /^(con|prn|aux|nul|com[1-9]|lpt[1-9])(\..*)?$/i;

// Lõi trả đường dẫn đã chuẩn hóa của Windows, có tiền tố `\\?\` không dành cho người đọc.
export function shownPath(path: string): string {
  return path.replace(/^\\\\\?\\(?!UNC\\)/, "");
}

function lastSeparator(path: string): number {
  return Math.max(path.lastIndexOf("\\"), path.lastIndexOf("/"));
}

export function folderName(path: string): string {
  const trimmed = shownPath(path).replace(/[\\/]+$/, "");
  return trimmed.slice(lastSeparator(trimmed) + 1) || path;
}

// Thư mục chứa `path`; giữ dấu phân cách cuối ở gốc ổ đĩa (`E:\`).
export function parentFolder(path: string): string | null {
  const trimmed = path.replace(/[\\/]+$/, "");
  const at = lastSeparator(trimmed);
  if (at < 0) return null;
  const parent = trimmed.slice(0, at);
  return parent === "" || parent.endsWith(":")
    ? trimmed.slice(0, at + 1)
    : parent;
}

export function joinFolder(parent: string, name: string): string {
  if (/[\\/]$/.test(parent)) return parent + name;
  return `${parent}${parent.includes("\\") ? "\\" : "/"}${name}`;
}

// Tên Windows nhận được: không ký tự cấm, không tên thiết bị, không chấm cuối.
export function validFolderName(name: string): boolean {
  const trimmed = name.trim();
  return (
    trimmed !== "" &&
    !/[\\/:*?"<>|\p{Cc}]/u.test(trimmed) &&
    !trimmed.endsWith(".") &&
    !RESERVED.test(trimmed)
  );
}

// Tên chưa kho nào trên máy dùng: phục hồi hai lần từ cùng một bản thì lần sau thêm « (2)».
export function freeFolderName(base: string, taken: readonly string[]): string {
  const used = new Set(
    taken.map((folder) => folderName(folder).normalize("NFC").toLowerCase()),
  );
  let name = base;
  for (let copy = 2; used.has(name.normalize("NFC").toLowerCase()); copy += 1)
    name = `${base} (${copy})`;
  return name;
}

// Giờ địa phương của bản sao lưu, viết bằng ký tự tên thư mục nhận được.
export function folderStamp(utcMs: number): string {
  const date = new Date(utcMs);
  const two = (value: number) => String(value).padStart(2, "0");
  const day = `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
  return `${day} ${two(date.getHours())}-${two(date.getMinutes())}`;
}
