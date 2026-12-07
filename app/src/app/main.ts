import { mount } from "svelte";
import "../lib/ui/token/tokens.css";
import {
  applyAppearance,
  DEFAULT_LAYOUT_STYLE,
  DEFAULT_THEME,
} from "../lib/ui/token/appearance";
import { sampleLibraryFor } from "../lib/features/library/sample-adapters";
import App from "./App.svelte";

const target = document.getElementById("app");
if (!target) throw new Error("Missing application mount point.");

applyAppearance(DEFAULT_THEME, DEFAULT_LAYOUT_STYLE);

// Catalog UI chỉ có khi chạy dev (`/#/catalog`); bản phát hành không đóng gói trang này.
const CATALOG_ROUTE = "#/catalog";

if (import.meta.env.DEV && location.hash === CATALOG_ROUTE) {
  const { default: CatalogPage } =
    await import("../lib/ui/catalog/CatalogPage.svelte");
  mount(CatalogPage, { target });
} else {
  // Dưới 1.024 px vỏ tự dùng kiểu Phẳng; lựa chọn của tác giả (nay là mặc định của danh mục, P10 nối sau)
  // được giữ để áp lại khi cửa sổ rộng ra (quyết định P-B02 05/12, L3 §1). Catalog tự chọn kiểu nên không áp.
  const narrowLayout = matchMedia("(width < 1024px)");
  const applyShellAppearance = () =>
    applyAppearance(
      DEFAULT_THEME,
      narrowLayout.matches ? "flat" : DEFAULT_LAYOUT_STYLE,
    );
  applyShellAppearance();
  narrowLayout.addEventListener("change", applyShellAppearance);

  mount(App, {
    target,
    props: {
      library: sampleLibraryFor(location.search),
      initialHash: location.hash,
    },
  });
}

// Đổi giữa app và catalog bằng địa chỉ thì dựng lại từ đầu, giữ hai trang tách nhau.
window.addEventListener("hashchange", (event) => {
  const crossed =
    new URL(event.oldURL).hash === CATALOG_ROUTE ||
    new URL(event.newURL).hash === CATALOG_ROUTE;
  if (crossed) location.reload();
});
