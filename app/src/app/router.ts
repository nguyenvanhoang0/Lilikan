// Định tuyến của vỏ app theo địa chỉ hash (phiếu P-B03, 16 §2): Thư viện → Chi tiết Truyện → Chi tiết Quyển,
// và Studio mở một Doc theo nhánh (phiếu P-B10).
// Dùng hash vì cửa sổ Tauri nạp một tệp tĩnh.
import type { ContextId } from "../lib/types/gen/ContextId";
import type { DocId } from "../lib/types/gen/DocId";
import type { DocTarget } from "../lib/types/gen/DocTarget";
import type { StoryId } from "../lib/types/gen/StoryId";
import type { VolumeId } from "../lib/types/gen/VolumeId";
import {
  findFeatureView,
  loadSampleViews,
  realFeatureViews,
  previewsAvailable,
  sampleViewsReady,
  storyTabViews,
} from "../lib/shell/registry";
import type { SavedOpening } from "./doc-pane";

export type Route =
  // `params`: tham số của tab mở bằng địa chỉ, gồm cả `tab` là ID màn (phiếu P-F97). Thiếu thì Thư viện tự chọn tab.
  | { page: "library"; params?: URLSearchParams }
  | { page: "search" }
  // `group`: nhóm mở sẵn; thiếu thì giữ nhóm đang chọn.
  | { page: "settings"; group?: SettingsGroup }
  // `tab`: màn đang mở trong hàng tab (phiếu P-F18), thiếu là «Quyển và Chương». `lenient`: tới bằng địa chỉ cũ
  // `#/p/<id>?story=`, Truyện không còn thì về Thư viện thay vì hiện lỗi.
  | { page: "story"; storyId: StoryId; tab?: string; lenient?: true }
  | { page: "volume"; storyId: StoryId; volumeId: VolumeId }
  // `saved`: bản đã lưu cần mở ở khung chỉ đọc, chỉ có lúc vừa tới; `routeHref` bỏ phần này nên Lùi không mở lại.
  | { page: "studio"; target: DocTarget; saved?: SavedOpening }
  // Màn đăng ký theo thư mục (phiếu P-B62). `id` luôn có trong sổ của bản đang chạy.
  | { page: "feature"; id: string; params: URLSearchParams }
  // Danh mục `#/p`, chỉ có ở bản dev trên trình duyệt.
  | { page: "feature_list" }
  // Màn thử lệnh `vault_status` của P-B01, giữ cho bộ thử IPC; không có trên thanh điều hướng.
  | { page: "vault_status" }
  | { page: "not_found" };

// Nhóm của Cài đặt có địa chỉ riêng.
const SETTINGS_GROUPS = ["look", "keys", "data", "help"] as const;
export type SettingsGroup = (typeof SETTINGS_GROUPS)[number];

const VAULT_STATUS_PATH = "vault-status";
const FEATURE_PATH = "p";

// Màn mẫu nạp chạy ngầm để app vẫn dựng xong cùng lúc trang tải xong; chỉ khi mở thẳng một địa chỉ `#/p` mới chờ.
// Không chờ trong `registry.ts`: màn mẫu có thể import ngược tệp đó và hai bên sẽ chờ nhau mãi.
if (import.meta.env.DEV) {
  const loading = loadSampleViews();
  if (awaitsSampleViews(globalThis.location?.hash ?? "")) await loading;
}

// Địa chỉ thuộc `#/p` mà sổ chưa nạp xong màn mẫu thì chưa đọc được tuyến.
export function awaitsSampleViews(hash: string): boolean {
  return !sampleViewsReady() && /^#\/?p(\/|$)/.test(hash);
}

// Đọc tuyến từ `location.hash`. Hash rỗng mở Thư viện (16 §2: chưa có Viết tiếp hợp lệ thì vào Thư viện).
export function parseRoute(hash: string): Route {
  const path = hash.replace(/^#\/?/, "");
  if (path === "" || path === "library") return { page: "library" };
  if (path === "search") return { page: "search" };
  if (path === "settings") return { page: "settings" };
  const settings = SETTINGS_GROUPS.find(
    (group) => path === `settings/${group}`,
  );
  if (settings) return { page: "settings", group: settings };
  if (path === VAULT_STATUS_PATH) return { page: "vault_status" };
  if (path === FEATURE_PATH && previewsAvailable())
    return { page: "feature_list" };
  if (path.startsWith(`${FEATURE_PATH}/`))
    return parseFeature(path.slice(FEATURE_PATH.length + 1));

  // `encodeURIComponent` đổi `?` trong ID thành `%3F`, nên dấu `?` đầu tiên luôn mở phần tham số.
  const mark = path.indexOf("?");
  if (mark >= 0) {
    const place = parseRoute(path.slice(0, mark));
    const query = new URLSearchParams(path.slice(mark + 1));
    if (place.page === "studio") return withSaved(place.target, query);
    const tab = query.get("tab");
    if (place.page === "library")
      return isLibraryTab(tab) ? { ...place, params: query } : place;
    if (place.page !== "story") return { page: "not_found" };
    return isStoryTab(tab) ? { ...place, tab } : place;
  }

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

// Thiếu mã mốc hay số phiên bản thì chỉ mở Chương.
function withSaved(target: DocTarget, query: URLSearchParams): Route {
  const revisionId = query.get("revision");
  const versionNo = Number(query.get("version"));
  const published = query.get("published");
  if (!revisionId || !Number.isInteger(versionNo) || versionNo < 1)
    return { page: "studio", target };
  const publishedUtcMs =
    published !== null && /^\d{1,15}$/.test(published)
      ? Number(published)
      : null;
  return {
    page: "studio",
    target,
    saved: { target, revisionId, versionNo, publishedUtcMs },
  };
}

function isStoryTab(id: string | null): id is string {
  return storyTabViews().some((view) => view.id === id);
}

function isLibraryTab(id: string | null): boolean {
  return realFeatureViews("library").some((view) => view.id === id);
}

// Tab của Thư viện không có trang riêng: mọi lối mở, kể cả địa chỉ cũ `#/p/<id>`, tới Thư viện ở đúng tab.
const libraryTab = (id: string, params = new URLSearchParams()): Route => ({
  page: "library",
  params: new URLSearchParams([["tab", id], ...params]),
});

// `<id>?<tham số>`. Id chỉ gồm a–z, 0–9, gạch nối nên không cần giải mã; id lạ thì như trang không tồn tại.
function parseFeature(address: string): Route {
  const mark = address.indexOf("?");
  const id = mark < 0 ? address : address.slice(0, mark);
  if (findFeatureView(id) === undefined) return { page: "not_found" };
  const params = new URLSearchParams(mark < 0 ? "" : address.slice(mark + 1));
  if (isLibraryTab(id)) return libraryTab(id, params);
  if (!isStoryTab(id)) return { page: "feature", id, params };
  // Màn đã thành tab của trang Truyện.
  const storyId = params.get("story") as StoryId | null;
  return storyId
    ? { page: "story", storyId, tab: id, lenient: true }
    : { page: "library" };
}

// Sang tuyến mới, có mục trong lịch sử để quay lại.
export function navigate(route: Route): void {
  location.hash = routeHref(route);
}

// Thay tuyến hiện tại mà không thêm mục lịch sử và không phát hashchange (tuyến đầu lúc khởi động).
// `trail`: các nơi đã đi qua để tới màn, gần nhất trước. Ghi vào chính mục lịch sử để Lùi, Tiến hay tải lại trang
// về màn vẫn biết đường quay lại.
export function replaceRoute(route: Route, trail?: readonly Route[]): void {
  const state = trail ? { trail: trail.map(routeHref) } : null;
  history.replaceState(state, "", routeHref(route));
}

// Mục lịch sử đang đứng.
export const historyKey = (): string | null =>
  navigation.currentEntry?.key ?? null;

// Đưa lịch sử về mục `key` khi tác giả chọn ở lại màn của mục đó (phiếu P-F95, ca 3). Viết đè địa chỉ cũ lên mục đích
// thì lịch sử có hai mục cùng màn, và lượt Lùi kế tiếp không đi đâu. `false`: mục đó không còn.
export async function returnTo(key: string | null): Promise<boolean> {
  if (key === null || !navigation.entries().some((entry) => entry.key === key))
    return false;
  try {
    await navigation.traverseTo(key).committed;
    return true;
  } catch {
    return false;
  }
}

export function savedTrail(): Route[] | null {
  const state = history.state as { trail?: unknown } | null;
  return Array.isArray(state?.trail)
    ? state.trail.map((href) => parseRoute(String(href)))
    : null;
}

export function routeHref(route: Route): string {
  switch (route.page) {
    case "library":
      return route.params
        ? `#/library?${route.params.toString()}`
        : "#/library";
    case "not_found":
      return "#/library";
    case "search":
      return "#/search";
    case "settings":
      return route.group ? `#/settings/${route.group}` : "#/settings";
    case "story":
      return `#/story/${encodeURIComponent(route.storyId)}${route.tab === undefined ? "" : `?tab=${route.tab}`}`;
    case "volume":
      return `#/story/${encodeURIComponent(route.storyId)}/volume/${encodeURIComponent(route.volumeId)}`;
    case "studio":
      return `#/studio/${encodeURIComponent(route.target.context_id)}/${encodeURIComponent(route.target.doc_id)}`;
    case "feature": {
      if (isLibraryTab(route.id))
        return routeHref(libraryTab(route.id, route.params));
      const query = route.params.toString();
      return `#/${FEATURE_PATH}/${route.id}${query === "" ? "" : `?${query}`}`;
    }
    case "feature_list":
      return `#/${FEATURE_PATH}`;
    case "vault_status":
      return `#/${VAULT_STATUS_PATH}`;
  }
}
