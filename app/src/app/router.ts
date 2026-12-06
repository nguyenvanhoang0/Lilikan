// Định tuyến của vỏ app theo địa chỉ hash (phiếu P-B03, 16 §2): Thư viện → Chi tiết Truyện → Chi tiết Quyển.
// Dùng hash vì cửa sổ Tauri nạp một tệp tĩnh; tự viết vì chỉ có ba tuyến, chưa cần thư viện định tuyến.
import type { StoryId } from "../lib/types/gen/StoryId";
import type { VolumeId } from "../lib/types/gen/VolumeId";

export type Route =
  | { page: "library" }
  | { page: "story"; storyId: StoryId }
  | { page: "volume"; storyId: StoryId; volumeId: VolumeId }
  // Màn thử lệnh `vault_status` của P-B01, giữ cho bộ thử IPC; không có trên thanh điều hướng.
  | { page: "vault_status" }
  | { page: "not_found" };

const VAULT_STATUS_PATH = "vault-status";

// Đọc tuyến từ `location.hash`. Hash rỗng mở Thư viện (16 §2: chưa có Viết tiếp hợp lệ thì vào Thư viện).
export function parseRoute(hash: string): Route {
  const path = hash.replace(/^#\/?/, "");
  if (path === "" || path === "library") return { page: "library" };
  if (path === VAULT_STATUS_PATH) return { page: "vault_status" };

  let parts: string[];
  try {
    parts = path.split("/").map((part) => decodeURIComponent(part));
  } catch {
    // Hash gõ tay không giải mã được (ví dụ `%`): coi như không có trang, giữ đường về Thư viện.
    return { page: "not_found" };
  }
  if (parts[0] === "story" && parts[1]) {
    const storyId = parts[1] as StoryId;
    if (parts.length === 2) return { page: "story", storyId };
    if (parts.length === 4 && parts[2] === "volume" && parts[3]) {
      return { page: "volume", storyId, volumeId: parts[3] as VolumeId };
    }
  }
  return { page: "not_found" };
}

export function routeHref(route: Route): string {
  switch (route.page) {
    case "library":
    case "not_found":
      return "#/library";
    case "story":
      return `#/story/${encodeURIComponent(route.storyId)}`;
    case "volume":
      return `#/story/${encodeURIComponent(route.storyId)}/volume/${encodeURIComponent(route.volumeId)}`;
    case "vault_status":
      return `#/${VAULT_STATUS_PATH}`;
  }
}
