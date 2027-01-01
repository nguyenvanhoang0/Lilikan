// Bảng Ghi chú trên ray của Soạn thảo (phiếu P-G01).
import type { FeatureView } from "../../shell/registry";
import LiveNotes from "./LiveNotes.svelte";

export default [
  {
    id: "notes",
    place: "tool",
    titleKey: "tool_rail.notes.title",
    order: 20,
    component: LiveNotes,
    iconPath: "M5 4h14v12l-4 4H5zM15 20v-4h4M9 9h6M9 13h4",
    // Chỉ chạy trên ray của Soạn thảo, mở riêng thì không có nơi đang viết.
    needsParams: true,
  },
] satisfies readonly FeatureView[];
