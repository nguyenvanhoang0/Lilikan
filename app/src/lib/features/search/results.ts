import type {
  DocResult,
  DraftResults,
  MatchMode,
  ScopeChapter,
  WikiNameMatch,
  WikiProfile,
  WikiResults,
} from "../../bridge/search";
import { t } from "../../i18n/translate";
import { foldVi } from "../../text/fold-vi";
import { draftStandIn } from "../library/draft-text";
import { segmentNumber } from "./passages";
import type { ScopeChoice } from "./scopes";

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
  scope: ScopeChoice;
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
    scope: { kind: "story", key: null },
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
  // `title`: Chương hay nháp khớp ở tên, một dòng riêng không tính vào số đoạn (phiếu P-F43).
  kind: "chapter" | "segment" | "title";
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

/** Mọi chỗ nêu Chương ở màn này ghi như nút quay lại: «Chương 41 · Chương chưa đặt tên» (phiếu P-U04, ca 6). */
export function chapterName({
  title,
  chapterNo,
}: {
  title: string;
  chapterNo?: number | null;
}): string {
  const name = title || t("library.chapter.untitled");
  return typeof chapterNo === "number"
    ? `${t("library.chapter.number", { number: chapterNo })} · ${name}`
    : name;
}

export function docTitle({ hit, kind, chapterNo }: DocResult): string {
  return kind === "chapter"
    ? chapterName({ title: hit.chapter_title ?? "", chapterNo })
    : hit.title || draftStandIn("");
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

/** Tách dòng khớp tên khỏi các đoạn khớp: tên không phải một đoạn, nên không vào số đoạn hay dải mật độ. */
export function splitTitles(data: DraftResults): {
  titles: DocRow[];
  body: DraftResults;
} {
  const isTitle = ({ hit }: DocResult) => hit.segment_key === "";
  return {
    titles: groupChapters(data.rows.filter(isTitle)).map((row) => ({
      ...row,
      kind: "title",
      key: `title:${row.key}`,
    })),
    body: { ...data, rows: data.rows.filter((row) => !isTitle(row)) },
  };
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

// Số đoạn đã đọc được: lõi trả cả dòng khớp tiêu đề (segment_key rỗng) mà không đếm chúng vào counts.segments.
export function readSegments({ rows }: DraftResults): number {
  return rows.filter(({ hit }) => hit.segment_key !== "").length;
}

// Đoạn khớp của một Chương theo thứ tự trong Chương.
export function chapterHits(rows: DocResult[], docId: string): DocResult[] {
  const order = ({ hit }: DocResult) => segmentNumber(hit.segment_key) ?? 0;
  return rows
    .filter(({ hit }) => hit.source_id === docId)
    .sort((a, b) => order(a) - order(b));
}

/** Đưa vào chỗ `{query}` của câu dịch, để `QueryLine` biết câu tìm nằm ở đâu. */
export const QUERY_MARK = "\u001f";

// Bỏ dấu để hiện cho tác giả, giữ hoa thường; so khớp vẫn dùng foldVi.
export function withoutAccents(text: string): string {
  return text
    .normalize("NFD")
    .replace(/\p{Mn}/gu, "")
    .replace(/đ/g, "d")
    .replace(/Đ/g, "D")
    .normalize("NFC");
}

function bestRank(row: DocRow) {
  return row.hits.reduce(
    (rank, { rank: occurrence }) => Math.min(rank, occurrence),
    Infinity,
  );
}

// Một vạch của dải mật độ; `row` trống là Chương không khớp.
export interface DensityBar {
  title: string;
  volumeId: ScopeChapter["volumeId"];
  volumeTitle: string | null;
  row: DocRow | undefined;
}

// Đọc đủ thì vẽ mọi Chương của phạm vi. Chưa đủ thì không biết Chương nào thật sự không khớp, chỉ vẽ Chương đã đọc.
export function densityBars(
  chapters: ScopeChapter[],
  matched: DocRow[],
  complete: boolean,
): DensityBar[] {
  const rows = new Map(matched.map((row) => [row.key, row]));
  const known = new Set<string | null>(chapters.map(({ docId }) => docId));
  if (complete && matched.every(({ key }) => known.has(key)))
    return [...chapters]
      .sort((a, b) => a.position - b.position)
      .map((chapter) => ({
        title: chapterName(chapter),
        volumeId: chapter.volumeId,
        volumeTitle: chapter.volumeTitle,
        row: chapter.docId === null ? undefined : rows.get(chapter.docId),
      }));
  return matched.map((row) => ({
    title: row.title,
    volumeId: row.hits[0].volumeId,
    volumeTitle: row.hits[0].hit.volume_title,
    row,
  }));
}

// Các Chương liền nhau của cùng một Quyển trên dải mật độ.
export interface DensityVolume {
  title: string;
  bars: DensityBar[];
}

export function densityVolumes(bars: DensityBar[]): DensityVolume[] {
  const groups: DensityVolume[] = [];
  let previous: string | null | undefined;
  for (const bar of bars) {
    if (bar.volumeId !== previous || !groups.length)
      groups.push({ title: bar.volumeTitle ?? "", bars: [] });
    groups[groups.length - 1].bars.push(bar);
    previous = bar.volumeId;
  }
  return groups;
}

// Chỗ khớp trong tên hồ sơ; khớp bằng bí danh thì không tô tên.
export function nameRange({ title, name }: WikiRow): [number, number] | null {
  const start = name.role === "primary" ? title.indexOf(name.matched_text) : -1;
  return start < 0 ? null : [start, start + name.matched_text.length];
}
