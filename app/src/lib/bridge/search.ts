// Kiểu cho cầu mẫu B5. P-B29 nối DTO do adapter sinh, theo các lệnh đã khai trong hợp đồng.
import type { ContextId } from "../types/gen/ContextId";
import type { DocId } from "../types/gen/DocId";
import type { DocTarget } from "../types/gen/DocTarget";
import type { OpId } from "../types/gen/OpId";
import type { StoryId } from "../types/gen/StoryId";
import type { VolumeId } from "../types/gen/VolumeId";
import {
  searchQuery as query,
  searchStatus as status,
  searchIndexRebuild as rebuild,
  searchTargetResolve as resolve,
} from "./gen/commands";

export type DocKindFilter = "chapter" | "draft";
export type ScopeKind = "story" | "volume" | "doc" | "library";
export type MatchMode = "accented" | "folded";

export interface SearchHint {
  storyId?: StoryId;
  volumeId?: VolumeId;
  target?: DocTarget;
}

export type SearchScope =
  | { kind: "context"; context_id: ContextId }
  | { kind: "volume"; context_id: ContextId; volume_id: VolumeId }
  | { kind: "doc"; context_id: ContextId; doc_id: DocId };

export interface ScopeOption {
  kind: ScopeKind;
  title: string;
  scope: SearchScope;
  storyId?: StoryId;
}

export interface SearchQuery {
  query: string;
  scope: SearchScope;
  limit: number;
  doc_kinds: readonly DocKindFilter[];
}

export interface SearchInput {
  matchMode: MatchMode;
  aliases?: readonly string[];
}

export interface SearchHit {
  source_part: string;
  source_kind: string;
  source_id: DocId;
  context_id: ContextId;
  revision_id: string;
  segment_key: string;
  excerpt: string;
  match_utf16: readonly [number, number] | null;
  title: string;
  volume_title: string | null;
  chapter_title: string | null;
}

export interface SearchCounts {
  segments: number;
  chapters_matched: number;
  chapters_in_scope: number;
  drafts_matched: number;
}

export interface DocResult {
  hit: SearchHit;
  // Chú giải của bản mẫu dùng cho nhóm và thứ tự kể, tách khỏi SearchHit của N5.
  kind: DocKindFilter;
  position: number;
  rank: number;
  volumeId: VolumeId | null;
  match: MatchMode | "alias";
}

export interface VolumeCoverage {
  id: VolumeId | null;
  title: string | null;
  chapters: number;
}

export interface DraftResults {
  rows: DocResult[];
  counts: SearchCounts;
  volumes: VolumeCoverage[];
}

export interface WikiNameMatch {
  profile_id: string;
  matched_text: string;
  role: "primary" | "alias";
  exact: boolean;
}

export interface WikiProfile {
  id: string;
  title: string;
  summary: string;
  typeCode: string;
  aliases: readonly string[];
}

export interface WikiType {
  code: string;
  title?: string;
}

export interface WikiResults {
  names: WikiNameMatch[];
  profiles: WikiProfile[];
}

export interface IndexStatus {
  updating: boolean;
  generation: number | null;
  analyzer_version: number | null;
}

export interface SampleIndexStatus {
  index: IndexStatus;
  rebuilding: boolean;
}

export type TargetVersion = "hit_revision" | "main_tip";
type TargetPosition =
  | { kind: "start" }
  | { kind: "segment"; segment_key: string; offset_utf16: number };

export type TargetResult =
  | {
      status: "khop" | "da_doi";
      doc_id: DocId;
      revision_id: string;
      position: TargetPosition;
    }
  | {
      status: "bi_xoa" | "ban_cu_da_don";
      doc_id: DocId;
      revision_id: null;
      position: null;
    };

export interface SearchCommands {
  searchScopes(hint: SearchHint): Promise<ScopeOption[]>;
  searchQuery(req: SearchQuery & SearchInput): Promise<DraftResults>;
  searchStatus(req: Record<string, never>): Promise<SampleIndexStatus>;
  searchIndexRebuild(req: { op_id: OpId }): Promise<{ job_id: string }>;
  searchTargetResolve(req: {
    hit: SearchHit;
    version: TargetVersion;
  }): Promise<{ target: TargetResult; mainRevision: string | null }>;
  findByName(req: {
    scope_id: StoryId;
    text: string;
    limit: number;
    types: readonly string[];
  }): Promise<WikiResults>;
  wikiTypes(scopeId: StoryId): Promise<WikiType[]>;
}

// P-B29 dùng các wrapper sinh này khi DTO và đăng ký lệnh ở adapter đã có.
export const SEARCH_TAURI_COMMANDS = {
  searchQuery: query,
  searchStatus: status,
  searchIndexRebuild: rebuild,
  searchTargetResolve: resolve,
};
