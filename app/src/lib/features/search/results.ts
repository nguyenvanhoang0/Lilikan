import type {
  DocResult,
  DraftResults,
  MatchMode,
  ScopeKind,
  WikiNameMatch,
  WikiProfile,
  WikiResults,
} from "../../bridge/search";
import { foldVi } from "../../text/fold-vi";

export const LEVELS = ["basic", "advanced"] as const;
export const UNITS = ["segment", "chapter", "volume"] as const;
export const SORTS = ["story", "rank", "count"] as const;
export const PAGE_SIZES = [25, 50, 100] as const;
export const CONDITIONS = ["source", "doc_kind", "wiki_type"] as const;
export const SOURCES = ["drafts", "wiki"] as const;
export const DOC_KINDS = ["chapter", "draft"] as const;

/** Số lớn có dấu ngăn hàng nghìn, ví dụ «1.000». */
export const formatCount = (value: number) => value.toLocaleString("vi-VN");

export type Unit = (typeof UNITS)[number];
export type Sort = (typeof SORTS)[number];
export type Condition = (typeof CONDITIONS)[number];
export type Filters = Partial<Record<Condition, string[]>>;

export interface SearchPreferences {
  query: string;
  aliasProfile: WikiProfile | null;
  scope: ScopeKind;
  preferCurrentDraft: boolean;
  override: MatchMode | null;
  level: (typeof LEVELS)[number];
  unit: Unit;
  sort: Sort;
  size: number;
  filters: Filters;
}

export function initialSearch(): SearchPreferences {
  return {
    query: "",
    aliasProfile: null,
    scope: "story",
    preferCurrentDraft: false,
    override: null,
    level: "basic",
    unit: "chapter",
    sort: "story",
    size: PAGE_SIZES[0],
    filters: {},
  };
}

interface RowBase {
  key: string;
  title: string;
}

export interface WikiRow extends RowBase {
  kind: "wiki";
  profile: WikiProfile;
  name: WikiNameMatch;
}

export interface DocRow extends RowBase {
  kind: "chapter" | "segment";
  hits: DocResult[];
}

export interface VolumeRow extends RowBase {
  kind: "volume";
  chapters: DocRow[];
  count: number;
  chaptersInScope: number;
}

export type ResultRow = WikiRow | DocRow | VolumeRow;

export function matchMode(text: string): MatchMode {
  return foldVi(text) === text.normalize("NFC").toLowerCase()
    ? "folded"
    : "accented";
}

export function segmentNumber(key: string): number | null {
  const match = /^\/content\/(\d+)(?:\/|$)/.exec(key);
  if (!match) return null;
  const index = Number(match[1]);
  return Number.isSafeInteger(index + 1) ? index + 1 : null;
}

export function groupWiki({ names, profiles }: WikiResults): WikiRow[] {
  const byId = new Map(profiles.map((profile) => [profile.id, profile]));
  const grouped = new Map<string, WikiRow>();
  for (const name of names) {
    const profile = byId.get(name.profile_id);
    if (!profile) continue;
    const previous = grouped.get(profile.id)?.name;
    if (
      previous &&
      ((previous.exact && !name.exact) ||
        (previous.exact === name.exact && previous.role === "primary"))
    )
      continue;
    grouped.set(profile.id, {
      kind: "wiki",
      key: profile.id,
      title: profile.title,
      profile,
      name,
    });
  }
  return [...grouped.values()];
}

export function docTitle({ hit }: DocResult): string {
  return hit.chapter_title ?? hit.title ?? "";
}

export function groupChapters(rows: DocResult[]): DocRow[] {
  const chapters = new Map<string, DocRow>();
  for (const row of rows) {
    const key = row.hit.source_id;
    const title = docTitle(row);
    const existing = chapters.get(key);
    if (existing) existing.hits.push(row);
    else chapters.set(key, { kind: "chapter", key, title, hits: [row] });
  }
  return [...chapters.values()].sort(
    (a, b) => a.hits[0].position - b.hits[0].position,
  );
}

export function draftRows(
  data: DraftResults,
  unit: Unit,
  sort: Sort,
): (DocRow | VolumeRow)[] {
  const chapters = groupChapters(data.rows);
  if (unit === "segment") {
    const rows = chapters.flatMap((chapter) =>
      chapter.hits.map((hit): DocRow => ({
        kind: "segment",
        key: `${chapter.key}:${hit.hit.segment_key}`,
        title: chapter.title,
        hits: [hit],
      })),
    );
    return sort === "rank"
      ? rows.sort((a, b) => a.hits[0].rank - b.hits[0].rank)
      : rows;
  }

  if (unit === "chapter") {
    if (sort === "count")
      return chapters.sort((a, b) => b.hits.length - a.hits.length);
    if (sort === "rank")
      return chapters.sort((a, b) => bestRank(a) - bestRank(b));
    return chapters;
  }

  const coverage = new Map(
    data.volumes.map((volume) => [volume.id, volume.chapters]),
  );
  const volumes = new Map<string | null, VolumeRow>();
  for (const chapter of chapters) {
    const first = chapter.hits[0];
    const id = first.volumeId;
    const volume = volumes.get(id) ?? {
      kind: "volume" as const,
      key: id ?? "unassigned",
      title: first.hit.volume_title ?? "",
      chapters: [],
      count: 0,
      chaptersInScope: coverage.get(id) ?? 0,
    };
    volume.chapters.push(chapter);
    volume.count += chapter.hits.length;
    volumes.set(id, volume);
  }
  const rows = [...volumes.values()];
  return sort === "count" ? rows.sort((a, b) => b.count - a.count) : rows;
}

function bestRank(row: DocRow) {
  return row.hits.reduce(
    (rank, { rank: occurrence }) => Math.min(rank, occurrence),
    Infinity,
  );
}

// Các Chương liền nhau của cùng một Quyển trên dải mật độ; `start` là vị trí của Chương đầu trong cả dải.
export interface DensityVolume {
  title: string;
  start: number;
  chapters: DocRow[];
}

export function densityVolumes(chapters: DocRow[]): DensityVolume[] {
  const groups: DensityVolume[] = [];
  let previous: string | null | undefined;
  for (const [start, chapter] of chapters.entries()) {
    const { volumeId, hit } = chapter.hits[0];
    if (volumeId !== previous || !groups.length)
      groups.push({ title: hit.volume_title ?? "", start, chapters: [] });
    groups[groups.length - 1].chapters.push(chapter);
    previous = volumeId;
  }
  return groups;
}

// Chỗ khớp trong tên hồ sơ; khớp bằng bí danh thì không tô tên.
export function nameRange({ title, name }: WikiRow): [number, number] | null {
  const start = name.role === "primary" ? title.indexOf(name.matched_text) : -1;
  return start < 0 ? null : [start, start + name.matched_text.length];
}
