// Bảng lệnh và Mở nhanh trên dữ liệu mẫu (phiếu P-B83). Phiếu nối lệnh gắn khung và hai phím vào Soạn thảo.
import type { FeatureView } from "../../shell/registry";
import CommandPaletteSample from "./CommandPaletteSample.svelte";

export default [
  {
    id: "command-palette",
    place: "page",
    titleKey: "command_palette.view_title",
    order: 130,
    component: CommandPaletteSample,
  },
] satisfies readonly FeatureView[];
