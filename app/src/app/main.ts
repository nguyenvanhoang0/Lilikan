import { startupAppearance } from "../lib/features/settings-general/live";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { mount } from "svelte";
import "../lib/ui/token/fonts.css";
import "../lib/ui/token/tokens.css";
import {
  applyAppearance,
  applyEditorText,
  applyScrollbar,
  DEFAULT_LAYOUT_STYLE,
  DEFAULT_THEME,
  THEMES,
} from "../lib/ui/token/appearance";
import { TAURI_COMMANDS } from "../lib/bridge/commands";
import { isTauri, onWindowCloseRequested } from "../lib/bridge/runtime";
import {
  sampleCommands,
  sampleOptionsFor,
} from "../lib/bridge/sample-commands";
import { sampleSearchCommands } from "../lib/bridge/sample-search";
import { tauriSearchCommands } from "../lib/bridge/tauri-search";
import { startInLocale } from "../lib/i18n/translate";
import { requestWindowClose } from "../lib/workspace/writing-session";
import App from "./App.svelte";
import { listenForWindowActivation } from "./window-activation";
import { trackClose } from "./window-close";
import { windowFrame } from "./window-frame";

const target = document.getElementById("app");
if (!target) throw new Error("Missing application mount point.");

// Phần khởi động nằm trong `index.html` (P-G42): thử tải lại khi tệp hỏng, gỡ màn chờ khi dựng xong.
const { lilikanStartup: startup } = globalThis as {
  lilikanStartup?: {
    loadFailed: () => void;
    failing: () => boolean;
    ready: () => void;
  };
};

const initialAppearance = startupAppearance();
applyAppearance(initialAppearance.theme, DEFAULT_LAYOUT_STYLE);
applyEditorText(initialAppearance.font, initialAppearance.fontSize);

// Catalog UI chỉ có khi chạy dev (`/#/catalog`); bản phát hành không đóng gói trang này.
const CATALOG_ROUTE = "#/catalog";

const desktop = isTauri();
const params = new URLSearchParams(location.search);
const incident = params.get("incident");
const incidentWindow = desktop
  ? getCurrentWindow().label.startsWith("incident-")
  : import.meta.env.DEV;

if (startup?.failing()) {
  // Một tệp khác của trang đã hỏng: trang sắp tự tải lại, không dựng giao diện thiếu tệp.
} else if (
  incidentWindow &&
  (incident === "crash" || incident === "unresponsive")
) {
  // Hồ sơ WebView riêng không có bản chép chủ đề nên adapter gửi mã qua địa chỉ (P-F28).
  const sent = THEMES.find((theme) => theme === params.get("theme"));
  if (sent) applyAppearance(sent, DEFAULT_LAYOUT_STYLE);
  applyScrollbar(initialAppearance.scrollbar);
  // Trang này cũng không đọc được `ui.lang`, nên ngôn ngữ đi cùng đường với chủ đề (P-U06).
  startInLocale(params.get("lang"));
  try {
    const { default: IncidentWindow } = await import("./IncidentWindow.svelte");
    mount(IncidentWindow, {
      target,
      props: { kind: incident, count: Number(params.get("count")) },
    });
    startup?.ready();
  } catch {
    // Tệp nạp trễ hỏng không ra sự kiện của thẻ `script`.
    startup?.loadFailed();
  }
} else if (import.meta.env.DEV && location.hash === CATALOG_ROUTE) {
  const { default: CatalogPage } =
    await import("../lib/ui/catalog/CatalogPage.svelte");
  mount(CatalogPage, { target });
  startup?.ready();
} else {
  // Dưới 1.024 px vỏ tự dùng kiểu Phẳng; lựa chọn của tác giả (nay là mặc định của danh mục, P10 nối sau)
  // được giữ để áp lại khi cửa sổ rộng ra (quyết định P-B02 05/12, L3 §1). Catalog tự chọn kiểu nên không áp.
  applyScrollbar(initialAppearance.scrollbar);
  const narrowLayout = matchMedia("(width < 1024px)");
  // Chủ đề đang đặt trên `:root` được giữ nguyên: tác giả có thể đã đổi nó ở Cài đặt (phiếu P-B77).
  const applyShellAppearance = () =>
    applyAppearance(
      THEMES.find(
        (theme) => theme === document.documentElement.dataset.chuDe,
      ) ?? DEFAULT_THEME,
      narrowLayout.matches ? "flat" : DEFAULT_LAYOUT_STYLE,
    );
  applyShellAppearance();
  narrowLayout.addEventListener("change", applyShellAppearance);

  // Trong cửa sổ Tauri dùng lõi thật; trên trình duyệt dùng bộ lệnh mẫu cùng kiểu, dữ liệu giữ theo tab.
  const sample = desktop
    ? undefined
    : sampleCommands(sessionStorage, sampleOptionsFor(location.search));
  const commands = sample ?? TAURI_COMMANDS;
  // Mọi đường đóng (Alt+F4, nút Đóng của dải khung, thanh tác vụ) chờ cùng cổng kết phiên; dải khung báo khi
  // cổng chạy lâu (P-B23).
  const closeWindow = trackClose(requestWindowClose);
  if (desktop) {
    // Đóng cửa sổ đi qua cổng kết phiên; lưu lỗi thì cửa sổ ở lại (B05-R2, 17 §5.2).
    void onWindowCloseRequested(closeWindow);
    void listenForWindowActivation();
  } else if (import.meta.env.DEV) {
    // Chỉ khi chạy dev trên trình duyệt: bộ thử gọi đường đóng cửa sổ như sự kiện `onCloseRequested` (trình duyệt
    // không có cửa sổ để hủy), qua móc `lilikanSample` của bộ lệnh mẫu.
    const hook = (
      globalThis as {
        lilikanSample?: { requestClose?: () => Promise<boolean> };
      }
    ).lilikanSample;
    if (hook) hook.requestClose = closeWindow;
  }

  mount(App, {
    target,
    props: {
      commands,
      searchCommands: desktop
        ? tauriSearchCommands()
        : sampleSearchCommands(params),
      backupSample: sample?.backup,
      pickExportFolder: sample?.pickExportFolder,
      initialHash: location.hash,
      frame: windowFrame(closeWindow),
    },
  });
  startup?.ready();
}

// Đổi giữa app và catalog bằng địa chỉ thì dựng lại từ đầu, giữ hai trang tách nhau.
window.addEventListener("hashchange", (event) => {
  const crossed =
    new URL(event.oldURL).hash === CATALOG_ROUTE ||
    new URL(event.newURL).hash === CATALOG_ROUTE;
  if (crossed) location.reload();
});
