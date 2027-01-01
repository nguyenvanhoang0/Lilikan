// Kiểu trình bày của màn B5 và các wrapper lệnh sinh từ hợp đồng.
import type { ContextId } from "../types/gen/ContextId";
import type { DocId } from "../types/gen/DocId";
import type { SearchOpenPosition } from "../types/gen/SearchOpenPosition";
import type { SearchOpenVersion } from "../types/gen/SearchOpenVersion";
import type { SearchCounts } from "../types/gen/SearchCounts";
import type { SearchScope } from "../types/gen/SearchScope";
import type { SearchDocKind } from "../types/gen/SearchDocKind";
import type { SearchStatusRes } from "../types/gen/SearchStatusRes";
import type { EdDocOpenRes } from "../types/gen/EdDocOpenRes";
import type { DocTarget } from "../types/gen/DocTarget";
import type { OpId } from "../types/gen/OpId";
import type { StoryId } from "../types/gen/StoryId";
import type { ScopeTarget } from "../types/gen/ScopeTarget";
import type { VerRevisionGetReq } from "../types/gen/VerRevisionGetReq";
import type { VerRevisionGetRes } from "../types/gen/VerRevisionGetRes";
import type { VolumeId } from "../types/gen/VolumeId";
import type { WikiProfileMatch } from "../types/gen/WikiProfileMatch";
import type { WikiProfileSearchRes } from "../types/gen/WikiProfileSearchRes";
import {
  searchQuery as query,
  searchStatus as status,
  searchIndexRebuild as rebuild,
  searchTargetResolve as resolve,
  verRevisionGet as revision,
} from "./gen/commands";

export type DocKindFilter = SearchDocKind;
export type ScopeKind = "story" | "volume" | "doc" | "draft" | "library";
export type MatchMode = "accented" | "folded";

export interface SearchHint {
  storyId?: StoryId;
  volumeId?: VolumeId;
  target?: DocTarget;
}

export type { SearchScope };

export interface ScopeOption {
  // Khóa duy nhất trong danh sách «Trong»: nhiều Truyện, nhiều Quyển có cùng `kind` (phiếu P-F43).
  key: string;
  kind: ScopeKind;
  title: string;
  scope: SearchScope;
  // Nơi giữ bộ công cụ của phạm vi; trống khi kho chưa có Thư viện.
  owner: ScopeTarget | null;
  // Truyện, Quyển, Chương đang mở lúc vào Tìm kiếm.
  current?: boolean;
  // Có khi tìm được hồ sơ Wiki theo tên ở phạm vi này.
  storyId?: StoryId;
}

type ScopePlace = Pick<ScopeOption, "title" | "owner" | "storyId"> & {
  current?: boolean;
};

export function contextOption(
  kind: "story" | "library",
  context_id: ContextId,
  place: ScopePlace,
): ScopeOption {
  return {
    ...place,
    key: `${kind}:${context_id}`,
    kind,
    scope: { kind: "context", context_id },
  };
}

export function volumeOption(
  context_id: ContextId,
  volume_id: VolumeId,
  place: ScopePlace,
): ScopeOption {
  return {
    ...place,
    key: `volume:${volume_id}`,
    kind: "volume",
    scope: { kind: "volume", context_id, volume_id },
  };
}

export function docOption(
  kind: "doc" | "draft",
  { context_id, doc_id }: DocTarget,
  place: ScopePlace,
): ScopeOption {
  return {
    ...place,
    key: `${kind}:${doc_id}`,
    kind,
    scope: { kind: "doc", context_id, doc_id },
  };
}

const isStoryPart = ({ kind }: ScopeOption) =>
  kind === "volume" || kind === "doc";

/** Đặt các phần của một Truyện ngay dưới Truyện đó, thay phần của Truyện chọn trước. */
export function withStoryScopes(
  options: readonly ScopeOption[],
  storyId: StoryId,
  parts: readonly ScopeOption[],
): ScopeOption[] {
  return options
    .filter((option) => !isStoryPart(option))
    .flatMap((option) =>
      option.kind === "story" && option.owner?.id === storyId
        ? [option, ...parts]
        : [option],
    );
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
  title: string | null;
  volume_title: string | null;
  chapter_title: string | null;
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

// Mọi Chương của phạm vi, kể cả Chương không khớp, để dải mật độ vẽ đủ (phiếu P-F32).
export interface ScopeChapter {
  docId: DocId | null;
  title: string;
  position: number;
  volumeId: VolumeId | null;
  volumeTitle: string | null;
}

export interface DraftResults {
  rows: DocResult[];
  counts: SearchCounts;
  // Còn nhiều đoạn hơn counts.segments; lúc đó số Chương và số nháp khớp chưa đếm.
  counts_capped: boolean;
  volumes: VolumeCoverage[];
  chapters: ScopeChapter[];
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
  // Loại tác giả đã ẩn: không mời lọc, nhưng hồ sơ còn mang nó thì vẫn hiện tên.
  hidden?: boolean;
}

/** Một hồ sơ có đủ mọi từ, kèm chỗ cho thấy vì sao nó ra (phiếu P-K19). */
export interface WikiFound {
  profile: WikiProfile;
  match: WikiProfileMatch;
}

export interface WikiResults {
  found: WikiFound[];
  // Số hồ sơ khớp trước khi cắt theo `limit`.
  total: number;
}

export const wikiResults = ({
  matches,
  total,
}: WikiProfileSearchRes): WikiResults => ({
  total,
  found: matches.flatMap((match) =>
    match.profile
      ? [
          {
            match,
            profile: {
              id: match.profile_id,
              title: match.profile.title,
              summary: match.profile.summary ?? match.profile.body_line ?? "",
              typeCode: match.profile.types[0] ?? "",
              aliases: match.profile.other_names.map(({ text }) => text),
            },
          },
        ]
      : [],
  ),
});

export type IndexStatus = SearchStatusRes;

export interface SampleIndexStatus {
  index: IndexStatus;
  rebuilding: boolean;
}

export type TargetVersion = SearchOpenVersion;
type TargetPosition = SearchOpenPosition;

export interface SearchOpenTarget {
  target: DocTarget;
  hit: SearchHit;
  status: "khop" | "da_doi";
  revision: string;
  position: TargetPosition;
  snapshot: EdDocOpenRes | null;
}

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
  // Bản thảo đang mở, mọi Truyện (viết gần nhất trước), Thư viện. Dưới Truyện `chosen`, không có thì dưới Truyện
  // đang mở hay Truyện đầu, kèm sẵn các phần của `searchStoryScopes`; đang mở bản thảo của Thư viện thì chưa kèm.
  searchScopes(hint: SearchHint & { chosen?: StoryId }): Promise<ScopeOption[]>;
  // Các Quyển của một Truyện, và Chương đang mở nếu thuộc Truyện đó.
  searchStoryScopes(req: {
    story_id: StoryId;
    hint: SearchHint;
  }): Promise<ScopeOption[]>;
  searchQuery(req: SearchQuery & SearchInput): Promise<DraftResults>;
  searchStatus(req: Record<string, never>): Promise<SampleIndexStatus>;
  searchIndexRebuild?(
    this: void,
    req: { op_id: OpId },
  ): Promise<{ job_id: string }>;
  searchTargetResolve(req: {
    hit: SearchHit;
    version: TargetVersion;
  }): Promise<{
    target: TargetResult;
    mainRevision: string | null;
    open?: SearchOpenTarget;
  }>;
  // Nội dung của mốc trong kết quả, để Xem nhanh hiện đoạn trước và sau.
  verRevisionGet(
    this: void,
    req: VerRevisionGetReq,
  ): Promise<VerRevisionGetRes>;
  // Hồ sơ Wiki theo tên và nội dung trong một Truyện; `null` khi Truyện tắt Wiki.
  searchProfiles?(
    this: void,
    req: {
      scope_id: StoryId;
      text: string;
      matchMode: MatchMode;
      limit: number;
      types: readonly string[];
    },
  ): Promise<WikiResults | null>;
  // `searchQuery` nhận `aliases`. Lõi chưa nhận tới khi có phiếu P-G08.
  readonly searchesAliases?: boolean;
  // Hồ sơ ra được thì mở được ở trang hồ sơ.
  readonly opensProfiles?: boolean;
  wikiTypes?(this: void, scopeId: StoryId): Promise<WikiType[]>;
}

export const SEARCH_TAURI_COMMANDS = {
  searchQuery: query,
  searchStatus: status,
  searchIndexRebuild: rebuild,
  searchTargetResolve: resolve,
  verRevisionGet: revision,
};
