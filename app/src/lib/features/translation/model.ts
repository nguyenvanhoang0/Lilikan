// Dữ liệu và chữ của màn Đối chiếu bản dịch (phiếu P-B86). Trạng thái nguồn do nơi giữ dữ liệu tính như lõi
// (P-M25); ở đây chỉ đọc ra chữ và so ngôn ngữ.
import type { DocContent } from "../../editor/create-editor";
import { t } from "../../i18n/translate";
import type { ActiveSource } from "../../types/gen/ActiveSource";
import type { DocId } from "../../types/gen/DocId";
import type { SourceVersion } from "../../types/gen/SourceVersion";

export interface Revision {
  readonly revisionId: string;
  readonly savedUtcMs: number;
}

export interface OriginalVersion extends SourceVersion {
  // Từ cũ tới mới; mốc cuối là đầu của phiên bản.
  readonly revisions: readonly Revision[];
}

export interface Original {
  readonly docId: DocId;
  readonly title: string;
  readonly kicker: string;
  readonly languageTag: string;
  // Từ cũ tới mới; bản đang viết là bản cuối.
  readonly versions: readonly OriginalVersion[];
}

export interface TranslationVersion extends SourceVersion {
  readonly docId: DocId;
  readonly title: string;
  readonly languageTag: string;
  readonly content: DocContent;
  readonly source: ActiveSource;
  // Nguồn hiện tại do «Đánh dấu đã rà» đặt, không phải lúc liên kết.
  readonly reviewed: boolean;
}

export interface UnlinkedDraft {
  readonly docId: DocId;
  readonly title: string;
  readonly languageTag: string;
}

export interface Comparison {
  readonly original: Original;
  readonly translations: readonly TranslationVersion[];
  readonly drafts: readonly UnlinkedDraft[];
}

// Một mốc của bản gốc kèm phiên bản chứa nó.
export interface SourcePoint {
  readonly version: OriginalVersion;
  readonly revision: Revision;
}

const primarySubtag = (tag: string) => (tag.split("-")[0] ?? tag).toLowerCase();

// Như lõi (`m10_tr/source.rs`): biến thể vùng của cùng ngôn ngữ BCP 47 không tạo thành cặp dịch.
export function sameLanguage(a: string, b: string): boolean {
  return primarySubtag(a) === primarySubtag(b);
}

// Tên ngôn ngữ viết bằng chính ngôn ngữ đó, như bản sao («English», «Tiếng Việt»).
export function languageName(tag: string): string {
  const name =
    new Intl.DisplayNames([tag], { type: "language" }).of(tag) ?? tag;
  return name.charAt(0).toLocaleUpperCase(tag) + name.slice(1);
}

export function shortVersionName(
  languageTag: string,
  { version_no }: Pick<SourceVersion, "version_no">,
): string {
  return t("translation.version.short", {
    language: primarySubtag(languageTag).toUpperCase(),
    number: version_no,
  });
}

// Kèm nhãn khi tác giả đã đặt; nhãn chỉ lặp lại số («v1») thì bỏ.
export function versionName(
  languageTag: string,
  version: SourceVersion,
): string {
  const name = shortVersionName(languageTag, version);
  const { label } = version;
  return label && label !== `v${version.version_no}`
    ? t("translation.version.labelled", { name, label })
    : name;
}

const SAVED_AT = new Intl.DateTimeFormat("vi", {
  hour: "2-digit",
  minute: "2-digit",
  day: "2-digit",
  month: "2-digit",
  hourCycle: "h23",
});

// «11:42 08/12»
export function savedAt(utcMs: number): string {
  const parts = SAVED_AT.formatToParts(utcMs);
  const part = (type: Intl.DateTimeFormatPartTypes) =>
    parts.find((item) => item.type === type)?.value ?? "";
  return `${part("hour")}:${part("minute")} ${part("day")}/${part("month")}`;
}

// Lõi không đánh số mốc, nên mốc đọc bằng tên phiên bản kèm giờ lưu.
export function pointName(languageTag: string, point: SourcePoint): string {
  return t("translation.point", {
    version: shortVersionName(languageTag, point.version),
    time: savedAt(point.revision.savedUtcMs),
  });
}

// Mốc của bản gốc, mới trước.
export function sourcePoints(original: Original): SourcePoint[] {
  return original.versions
    .flatMap((version) =>
      version.revisions.map((revision) => ({ version, revision })),
    )
    .reverse();
}

export function currentPoint(original: Original): SourcePoint | undefined {
  return sourcePoints(original)[0];
}

export function sourceRevisionId(source: ActiveSource): string | null {
  return "revision" in source.reference
    ? source.reference.revision.revision_id
    : null;
}

export function sourcePoint(
  original: Original,
  source: ActiveSource,
): SourcePoint | undefined {
  const id = sourceRevisionId(source);
  return sourcePoints(original).find(
    ({ revision }) => revision.revisionId === id,
  );
}

// Phiên bản mới hơn phiên bản đã dịch. Chỉ là gợi ý, không làm bản dịch thành «Cần rà».
function newerVersion(
  original: Original,
  source: ActiveSource,
): number | undefined {
  const { version } = source;
  const newest = original.versions.at(-1);
  return version && newest && newest.version_no > version.version_no
    ? newest.version_no
    : undefined;
}

export interface SourceNote {
  readonly tone: "ok" | "warn";
  readonly text: string;
  // Gợi ý riêng, hiện được cả khi nguồn đang khớp.
  readonly hint?: string;
}

export function sourceNote(
  original: Original,
  { source, reviewed }: TranslationVersion,
): SourceNote {
  if (source.status === "source_missing" || !source.version)
    return { tone: "warn", text: t("translation.source.missing") };
  const newer = newerVersion(original, source);
  if (source.status === "needs_review") {
    return {
      tone: "warn",
      text:
        newer === undefined
          ? t("translation.source.edited")
          : t("translation.source.newer", { number: newer }),
    };
  }
  const version = shortVersionName(original.languageTag, source.version);
  return {
    tone: "ok",
    text: t(
      reviewed ? "translation.source.reviewed" : "translation.source.current",
      { version },
    ),
    ...(newer !== undefined && {
      hint: t("translation.source.newer_hint", { number: newer }),
    }),
  };
}

// Đã rà đúng mốc hiện tại thì không còn gì để đánh dấu.
export function canMarkReviewed(
  original: Original,
  { source, reviewed }: TranslationVersion,
): boolean {
  return !(
    reviewed &&
    sourceRevisionId(source) === currentPoint(original)?.revision.revisionId
  );
}
