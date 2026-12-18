// Định tuyến của vỏ app theo địa chỉ hash (phiếu P-B03, 16 §2): Thư viện → Chi tiết Truyện → Chi tiết Quyển,
// và Studio mở một Doc theo nhánh (phiếu P-B10).
// Dùng hash vì cửa sổ Tauri nạp một tệp tĩnh.
import type { ContextId } from "../lib/types/gen/ContextId";
import type { DocId } from "../lib/types/gen/DocId";
import type { DocTarget } from "../lib/types/gen/DocTarget";
import type { StoryId } from "../lib/types/gen/StoryId";
import type { VolumeId } from "../lib/types/gen/VolumeId";

export type Route =
  | { page: "library" }
  | { page: "search" }
  | { page: "settings" }
  | { page: "story"; storyId: StoryId }
  | { page: "volume"; storyId: StoryId; volumeId: VolumeId }
  | { page: "studio"; target: DocTarget }
  // Màn thử lệnh `vault_status` của P-B01, giữ cho bộ thử IPC; không có trên thanh điều hướng.
  | { page: "vault_status" }
  | { page: "not_found" };

const VAULT_STATUS_PATH = "vault-status";

// Đọc tuyến từ `location.hash`. Hash rỗng mở Thư viện (16 §2: chưa có Viết tiếp hợp lệ thì vào Thư viện).
export function parseRoute(hash: string): Route {
  const path = hash.replace(/^#\/?/, "");
  if (path === "" || path === "library") return { page: "library" };
  if (path === "search") return { page: "search" };
  if (path === "settings/data") return { page: "settings" };
  if (path === VAULT_STATUS_PATH) return { page: "vault_status" };

  let parts: string[];
  try {
    parts = path.split("/").map((part) => decodeURIComponent(part));
  } catch {
    // Hash gõ tay không giải mã được (ví dụ `%`): coi như không có trang, giữ đường về Thư viện.
    return { page: "not_found" };
  }
  if (parts[0] === "studio" && parts.length === 3 && parts[1] && parts[2]) {
    return {
      page: "studio",
      target: { context_id: parts[1] as ContextId, doc_id: parts[2] as DocId },
    };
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

// Sang tuyến mới, có mục trong lịch sử để quay lại.
export function navigate(route: Route): void {
  location.hash = routeHref(route);
}

// Thay tuyến hiện tại mà không thêm mục lịch sử và không phát hashchange (tuyến đầu lúc khởi động).
export function replaceRoute(route: Route): void {
  history.replaceState(null, "", routeHref(route));
}

export function routeHref(route: Route): string {
  switch (route.page) {
    case "library":
    case "not_found":
      return "#/library";
    case "search":
      return "#/search";
    case "settings":
      return "#/settings/data";
    case "story":
      return `#/story/${encodeURIComponent(route.storyId)}`;
    case "volume":
      return `#/story/${encodeURIComponent(route.storyId)}/volume/${encodeURIComponent(route.volumeId)}`;
    case "studio":
      return `#/studio/${encodeURIComponent(route.target.context_id)}/${encodeURIComponent(route.target.doc_id)}`;
    case "vault_status":
      return `#/${VAULT_STATUS_PATH}`;
  }
}
