// Lưu trữ, xóa và khôi phục trên dữ liệu mẫu (phiếu P-B80). Phiếu nối lệnh chuyển sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import ArchiveSample from "./ArchiveSample.svelte";
import VolumeSample from "./VolumeSample.svelte";

export default [
  {
    id: "archive",
    place: "library",
    titleKey: "archive.title",
    order: 60,
    component: ArchiveSample,
  },
  {
    id: "archive-actions",
    place: "story",
    titleKey: "archive.volume.view_title",
    order: 61,
    component: VolumeSample,
  },
] satisfies readonly FeatureView[];
