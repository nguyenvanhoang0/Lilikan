// Dời, gom Chương và thứ tự kể trên dữ liệu mẫu (phiếu P-B79). Phiếu nối lệnh chuyển sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import StorySample from "./StorySample.svelte";
import VolumeSample from "./VolumeSample.svelte";

export default [
  {
    id: "structure-volume",
    place: "story",
    titleKey: "structure.volume_view.title",
    order: 30,
    component: VolumeSample,
  },
  {
    id: "structure-story",
    place: "story",
    titleKey: "structure.story_view.title",
    order: 31,
    component: StorySample,
  },
] satisfies readonly FeatureView[];
