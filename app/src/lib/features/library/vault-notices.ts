// Trí nhớ theo máy của hai dòng nhắc ở Thư viện (phiếu P-E78): dòng chỗ đặt kho, và dòng bản sao lưu cùng ổ với
// bản đang viết. Không đọc hay ghi được `localStorage` thì coi như chưa nhớ gì; app vẫn chạy như thường.
const PLACE_KEY = "lilikan.vault-place-hidden";
const SAME_DRIVE_KEY = "lilikan.same-drive";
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
