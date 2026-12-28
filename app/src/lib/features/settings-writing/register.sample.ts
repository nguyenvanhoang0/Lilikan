// Cài đặt › Soạn thảo và Cài đặt của Truyện trên dữ liệu mẫu (phiếu P-B78). Phiếu nối lệnh chuyển sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import StorySettingsSample from "./StorySettingsSample.svelte";
import WritingSettingsSample from "./WritingSettingsSample.svelte";

export default [
  {
    id: "settings-writing",
    place: "settings",
    titleKey: "settings_writing.title",
    order: 20,
    component: WritingSettingsSample,
  },
  {
    id: "story-settings",
    place: "story",
    titleKey: "settings_writing.story.title",
    order: 40,
    component: StorySettingsSample,
  },
] satisfies readonly FeatureView[];
