// Tên của một nơi trong app, cho nút quay lại ghi đúng nơi sẽ về (phiếu P-F43).
import { t } from "../lib/i18n/translate";
import { findFeatureView } from "../lib/shell/registry";
import type { Route } from "./router";

/**
 * `path` là đường dẫn mà trang Truyện, trang Quyển hay Soạn thảo đang báo; `null` khi trang chưa đọc xong tên, hoặc khi
 * `route` không phải trang đang mở. Trả `null` khi không biết tên.
 */
export function placeName(
  route: Route,
  path: readonly string[] | null,
): string | null {
  switch (route.page) {
    case "library":
      return t("shell.nav.library");
    case "settings":
      return t("shell.nav.settings");
    case "feature": {
      const view = findFeatureView(route.id);
      return view ? t(view.titleKey) : null;
    }
    case "story":
    case "volume":
    case "studio":
      return path?.at(-1) ?? null;
    default:
      return null;
  }
}
