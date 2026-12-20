import type { ChapterId } from "../types/gen/ChapterId";
import type { ContextId } from "../types/gen/ContextId";
import type { DocId } from "../types/gen/DocId";
import type { LibraryId } from "../types/gen/LibraryId";
import type { StoryId } from "../types/gen/StoryId";
import type { VolumeId } from "../types/gen/VolumeId";
import { KIND } from "../types/gen/codes";
import workspace from "./workspace.json";

export interface Story {
  story_id: StoryId;
  context_id: ContextId;
  title: string;
  description: string | null;
  cover_asset_id: string | null;
  genre: string | null;
  word_count: number | null;
}

export interface Volume {
  volume_id: VolumeId;
  story_id: StoryId;
  title: string;
}

export interface Chapter {
  chapter_id: ChapterId;
  story_id: StoryId;
  volume_id: VolumeId | null;
  doc_id: DocId | null;
  title: string;
  position_no: number;
  chapter_no: number | null;
}

export interface ResumePoint {
  doc_id: DocId;
  context_id: ContextId;
  version_id: string;
  revision_id: string;
  caret: { paragraph_id: string; offset: number };
  scroll_ratio: number;
}

export interface Doc {
  doc_id: DocId;
  context_id: ContextId;
  title: string;
  language_tag: string;
  rev: string;
  resume_point: ResumePoint | null;
  content: {
    type: "doc";
    content: {
      type: "paragraph";
      attrs?: { id: string };
      content: { type: "text"; text: string }[];
    }[];
  };
}

export interface Asset {
  asset_id: string;
  display_name: string;
}

export interface SharedRef {
  using_scope_id: StoryId;
  object_id: DocId;
  object_kind: typeof KIND.doc;
}

export interface ReviewItem {
  item_id: string;
  scope_id: StoryId;
  context_id: ContextId;
  source_part: string;
  item_kind: string;
  target_id: string;
  target_kind: typeof KIND.tl_scene;
}

interface Workspace {
  library_id: LibraryId;
  library_context_id: ContextId;
  stories: Story[];
  volumes: Volume[];
  chapters: Chapter[];
  docs: Doc[];
  asset_items: Asset[];
  scope_shared_refs: SharedRef[];
  review_queue: ReviewItem[];
}

// Trình biên dịch đọc chuỗi trong JSON thành string. Kiểm cấu trúc ở đây,
// còn nhãn ID và giá trị phân loại của bộ mẫu được kiểm trong bộ thử.
type FixtureJson<T> = T extends string
  ? string
  : T extends object
    ? { [Field in keyof T]: FixtureJson<T[Field]> }
    : T;

export const SAMPLE_SCOPE_SHARED_REFS = workspace.scope_shared_refs;

// Hợp đồng đọc Thư viện chỉ mang tham chiếu Doc; các mô-đun đọc danh sách đầy đủ ở trên.
const WORKSPACE_JSON = {
  ...workspace,
  scope_shared_refs: SAMPLE_SCOPE_SHARED_REFS.filter(
    ({ object_kind }) => object_kind === KIND.doc,
  ).map(({ using_scope_id, object_id }) => ({
    using_scope_id,
    object_id,
    object_kind: KIND.doc,
  })),
} satisfies FixtureJson<Workspace>;
export const SAMPLE_WORKSPACE = WORKSPACE_JSON as Workspace &
  Omit<typeof workspace, keyof Workspace>;
