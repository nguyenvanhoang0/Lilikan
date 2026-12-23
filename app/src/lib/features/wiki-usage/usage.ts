// Kiểu và phép tính của màn đổi tên, gộp, lưu trữ hồ sơ đang dùng (phiếu P-B67). Kiểu sinh từ lõi chưa có xem
// trước chỗ dùng; phiếu nối lệnh thay phần này bằng kiểu sinh.

export const USAGE_KINDS = [
  "link",
  "proposition",
  "relation",
  "record",
] as const;

export type UsageKind = (typeof USAGE_KINDS)[number];

export interface UsagePlace {
  place_id: string;
  profile_id: string;
  kind: UsageKind;
  // Chỗ hiện cho tác giả, ví dụ «Ch. 12 · Cầu Bến Gió».
  label: string;
  // Tên Quyển của liên kết trong chữ; `null` khi Chương ở ngoài Quyển hoặc không phải liên kết.
  volume: string | null;
  // Chữ đang nằm trong bản văn; chỉ liên kết mới có.
  text: string | null;
  confirmed: boolean;
}

export interface UsageGroup {
  kind: UsageKind;
  places: readonly UsagePlace[];
}

export interface UsageProfile {
  profile_id: string;
  title: string;
  type_name: string;
  story_title: string;
  summary: string;
  aliases: readonly string[];
  archived: boolean;
}

export type MergeBlock = "other_story" | "other_type";

export interface MergeCandidate extends UsageProfile {
  usage: readonly UsageGroup[];
  block: MergeBlock | null;
  // Nhận xét về độ giống nhau, chữ của nguồn dữ liệu.
  reason: string;
  // Có thể trùng: đủ giống để nguồn dữ liệu đề xuất gộp.
  likely: boolean;
  // Ít giống nhau: phải hỏi xác nhận lần hai.
  confirm_twice: boolean;
}

// Một lần đọc chỗ dùng. `rev` đổi mỗi khi chỗ dùng đổi; lệnh ghi gửi lại `rev` của bản tác giả đã xem.
export interface UsagePreview {
  rev: number;
  // `null` khi còn đang kiểm.
  usage: readonly UsageGroup[] | null;
  candidates: readonly MergeCandidate[];
}

export interface RenameRequest {
  expected_rev: number;
  title: string;
  keep_alias: boolean;
  replace_text: boolean;
}

export interface MergeRequest {
  expected_rev: number;
  merged_profile_id: string;
}

export interface ArchiveRequest {
  expected_rev: number;
}

export type UndoOutcome =
  { kind: "done" } | { kind: "conflict"; changed: UsageKind };

// `stale`: chỗ dùng đã đổi so với bản đã xem, chưa ghi gì. `busy`: kho đang bận, chưa ghi gì.
export type CommandOutcome =
  | { kind: "done"; undo: () => Promise<UndoOutcome> }
  | { kind: "stale" }
  | { kind: "busy" };

export type DoneOutcome = Extract<CommandOutcome, { kind: "done" }>;

// Phần của hộp mà ba hộp cụ thể gọi tới.
export interface UsageDialogHandle {
  submit: () => Promise<void>;
  focusCancel: () => void;
}

export function usageGroups(
  places: readonly UsagePlace[],
  profileId: string,
): UsageGroup[] {
  return USAGE_KINDS.map((kind) => ({
    kind,
    places: places.filter(
      (place) =>
        place.profile_id === profileId &&
        place.kind === kind &&
        place.confirmed,
    ),
  }));
}

export function placesOf(
  usage: readonly UsageGroup[],
  kind: UsageKind,
): readonly UsagePlace[] {
  return usage.find((group) => group.kind === kind)?.places ?? [];
}

export function countPlaces(usage: readonly UsageGroup[]): number {
  return usage.reduce((total, { places }) => total + places.length, 0);
}

// Giữ thứ tự xuất hiện của Quyển; Chương ngoài Quyển đứng cuối.
export function linkVolumes(
  places: readonly UsagePlace[],
): { volume: string | null; places: UsagePlace[] }[] {
  const volumes = new Map<string | null, UsagePlace[]>();
  for (const place of places) {
    const list = volumes.get(place.volume);
    if (list) list.push(place);
    else volumes.set(place.volume, [place]);
  }
  return [...volumes]
    .map(([volume, list]) => ({ volume, places: list }))
    .sort((a, b) => Number(a.volume === null) - Number(b.volume === null));
}

function nameKey(name: string): string {
  return name.trim().normalize("NFC").toLocaleLowerCase("vi");
}

// Thêm bí danh, bỏ tên lặp và tên đang là tên chính.
export function addAliases(
  aliases: readonly string[],
  added: readonly string[],
  title: string,
): string[] {
  const seen = new Set([nameKey(title)]);
  return [...aliases, ...added].filter((name) => {
    const key = nameKey(name);
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}

export function sameTitle(a: string, b: string): boolean {
  return a.trim().normalize("NFC") === b.trim().normalize("NFC");
}
