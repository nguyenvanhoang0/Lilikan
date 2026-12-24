// Màn mẫu của cột công cụ và bảng Ghi chú (phiếu P-B64). Bảng chạy trên Doc mẫu nên chỉ có ở bản dev; phiếu nối
// vào Soạn thảo thật mới chuyển `notes` sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import NotesPanel from "./NotesPanel.svelte";
import ToolRailSample from "./ToolRailSample.svelte";

export default [
  {
    id: "tool-rail",
    place: "page",
    titleKey: "tool_rail.sample.title",
    order: 110,
    component: ToolRailSample,
  },
  {
    id: "notes",
    place: "tool",
    titleKey: "tool_rail.notes.title",
    order: 20,
    component: NotesPanel,
    iconPath: "M5 4h14v12l-4 4H5zM15 20v-4h4M9 9h6M9 13h4",
  },
] satisfies readonly FeatureView[];
