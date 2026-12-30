// Truyện mẫu của Bộ công cụ (phiếu P-B84), cho bản mẫu `#/p/toolset-sample`.
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { StoryId } from "../../types/gen/StoryId";
import type { VolumeOption } from "./labels";

const story = SAMPLE_WORKSPACE.stories[0];
export const SAMPLE_STORY = {
  id: story?.story_id ?? ("" as StoryId),
  title: story?.title ?? "",
};
export const SAMPLE_VOLUMES: readonly VolumeOption[] = SAMPLE_WORKSPACE.volumes
  .filter(({ story_id }) => story_id === story?.story_id)
  .map(({ volume_id, title }) => ({ id: volume_id, title }));
