// Trí nhớ theo máy của các dòng nhắc ở Thư viện: dòng chỗ đặt kho, dòng bản sao lưu cùng ổ với bản đang viết
// (phiếu P-E78), và dòng kho bản sao có chữ mới (phiếu P-F88). Không đọc hay ghi được `localStorage` thì coi như chưa nhớ gì; app vẫn chạy như thường.
import type { VaultRegistryItem } from "../../types/gen/VaultRegistryItem";

const PLACE_KEY = "lilikan.vault-place-hidden";
const SAME_DRIVE_KEY = "lilikan.same-drive";
const WRITTEN_COPY_KEY = "lilikan.written-copy-hidden";
// Nhắc từ ngày thứ ba mở app với kho này (chủ dự án chốt 30/12).
const NOTICE_DAY = 3;

interface SameDriveMemory {
  // Các ngày đã thấy Kệ của kho, theo giờ máy; đủ `NOTICE_DAY` ngày thì thôi ghi thêm.
  days: string[];
  hidden: boolean;
}

export function isPlaceHidden(): boolean {
  return read(PLACE_KEY) === true;
}

export function rememberPlaceHidden(): void {
  write(PLACE_KEY, true);
}

// Ghi nhận hôm nay có thấy Kệ của kho; `true` khi đã tới ngày nhắc và tác giả chưa ẩn dòng này ở kho đó.
export function sameDriveDue(vaultId: string, now = new Date()): boolean {
  const memory = readSameDrive(vaultId);
  if (memory.hidden) return false;
  const today = [now.getFullYear(), now.getMonth() + 1, now.getDate()].join(
    "-",
  );
  if (memory.days.length < NOTICE_DAY && !memory.days.includes(today)) {
    memory.days.push(today);
    write(sameDriveKey(vaultId), memory);
  }
  return memory.days.length >= NOTICE_DAY;
}

export function hideSameDriveNotice(vaultId: string): void {
  write(sameDriveKey(vaultId), { ...readSameDrive(vaultId), hidden: true });
}

// Kho bản sao của `primary` vừa có chữ mới gần đây nhất mà tác giả chưa ẩn dòng nhắc; `null` khi không có.
export function writtenCopyOf(
  items: readonly VaultRegistryItem[],
  primary: string,
): (VaultRegistryItem & { last_written_utc_ms: number }) | null {
  const written = items.filter(
    (item): item is VaultRegistryItem & { last_written_utc_ms: number } =>
      item.copy_of !== null &&
      item.primary_folder === primary &&
      item.last_written_utc_ms !== null &&
      item.last_written_utc_ms > hiddenWriting(item.vault_folder),
  );
  written.sort((a, b) => b.last_written_utc_ms - a.last_written_utc_ms);
  return written[0] ?? null;
}

// Nhớ tới lượt viết này: viết thêm ở bản sao thì dòng hiện lại.
export function hideWrittenCopy(folder: string, writtenMs: number): void {
  write(writtenCopyKey(folder), writtenMs);
}

function hiddenWriting(folder: string): number {
  const stored = read(writtenCopyKey(folder));
  return typeof stored === "number" ? stored : 0;
}

const writtenCopyKey = (folder: string) => `${WRITTEN_COPY_KEY}.${folder}`;

// Theo mã kho, không theo đường dẫn: dời thư mục kho không làm dòng nhắc hiện lại.
const sameDriveKey = (vaultId: string) => `${SAME_DRIVE_KEY}.${vaultId}`;

function readSameDrive(vaultId: string): SameDriveMemory {
  const stored = read(sameDriveKey(vaultId)) as Partial<SameDriveMemory> | null;
  return {
    days: Array.isArray(stored?.days) ? stored.days : [],
    hidden: stored?.hidden === true,
  };
}

function read(key: string): unknown {
  try {
    return JSON.parse(localStorage.getItem(key) ?? "null");
  } catch {
    return null;
  }
}

function write(key: string, value: unknown): void {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // Không nhớ được thì lần mở app sau hiện lại.
  }
}
