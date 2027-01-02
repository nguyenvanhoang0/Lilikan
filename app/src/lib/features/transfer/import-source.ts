// Dựng dữ liệu của màn nhập gói từ các lệnh thật (phiếu P-E28).
import { t } from "../../i18n/translate";
import type { ImportCopyBlock } from "../../types/gen/ImportCopyBlock";
import type { ImportItem as CoreItem } from "../../types/gen/ImportItem";
import type { ImportLeftover } from "../../types/gen/ImportLeftover";
import type { VaultImportPackage } from "../../types/gen/VaultImportPackage";
import type { VaultImportReady } from "../../types/gen/VaultImportReady";
import type { JsonValue } from "../../types/gen/serde_json/JsonValue";
import {
  fieldKindName,
  kindName,
  kindNoun,
  partName,
  publishedAt,
} from "./labels";
import {
  importedKinds,
  keptTitles,
  type FoundPackage,
  type ImportItem,
  type ImportPreview,
  type ImportRequest,
  type ImportResult,
} from "./transfer";

function chapterName(number: number, title: string | null): string {
  const name = t("library.chapter.number", { number });
  return title ? t("transfer.export.entry", { name, title }) : name;
}

function itemTitle({ kind, title, chapter_no }: CoreItem): string {
  if (chapter_no !== null) return chapterName(chapter_no, title);
  return title ?? t("transfer.import.untitled", { kind: kindName(kind) });
}

function copyReason(block: ImportCopyBlock | null): string | null {
  if (block === null) return null;
  if (block.reason_key === "pub_readiness")
    return t("transfer.import.copy_blocked.pub_readiness");
  // Lõi trả `conflict.state` khi mục vào Lưu trữ cùng một gốc.
  if (block.reason_key !== "conflict.state")
    return t("transfer.import.copy_blocked.other");
  const parent = block.parent_title ?? kindNoun(block.parent_kind);
  return block.parent_kind === "volume"
    ? t("transfer.import.copy_blocked.volume", { volume: parent })
    : t("transfer.import.copy_blocked.archived", { parent });
}

const TAKE_REASONS = new Set([
  "body_unlinked",
  "chapter_structure",
  "doc_moved",
  "field_conflict",
  "in_use",
  "merge_state",
]);

function takeReason(item: CoreItem): string | null {
  if (item.take_incoming_allowed || item.identity_conflict) return null;
  const reason = item.take_incoming_blocked ?? "";
  return t(
    `transfer.import.take_blocked.${TAKE_REASONS.has(reason) ? reason : "other"}`,
  );
}

const KEPT_MARKS = new Set(["language", "placement", "same_language"]);

// Mỗi phần giữ như máy này một câu; các mã lạ gộp thành một câu chung.
function keptMarks({ kept_local }: CoreItem): string[] {
  const marks = kept_local.map((mark) =>
    t(`transfer.import.kept.${KEPT_MARKS.has(mark) ? mark : "other"}`),
  );
  return [...new Set(marks)];
}

function importItem(item: CoreItem): ImportItem {
  return {
    id: item.id,
    kind: item.kind,
    title: itemTitle(item),
    stories: item.using_stories.map(
      ({ title }) => title || t("library.story.untitled"),
    ),
    collides: item.identity_conflict,
    edited:
      item.local_utc_ms === null || item.incoming_utc_ms === null
        ? null
        : { local: item.local_utc_ms, incoming: item.incoming_utc_ms },
    copy_blocked: copyReason(item.copy_blocked),
    take_blocked: takeReason(item),
    kept: keptMarks(item),
  };
}

export function importPreview(ready: VaultImportReady): ImportPreview {
  const { scope } = ready;
  const title = ready.story_title || t("library.story.untitled");
  return {
    file_name: ready.package_path.split(/[\\/]/u).findLast(Boolean) ?? "",
    scope:
      scope.kind === "story"
        ? t("transfer.import.scope_story", { title })
        : scope.kind === "library"
          ? t("transfer.import.scope_library")
          : t("transfer.import.scope_draft"),
    commit_seq: ready.snapshot_commit_seq,
    created_ms: ready.package_utc_ms,
    missing_links: ready.missing_endpoints.length,
    new_count: ready.new_count,
    same_count: ready.same_count,
    kinds: ready.kind_counts,
    items: ready.items.map(importItem),
    conflicts: ready.conflicts.map((field) => ({
      key: `${field.module}:${field.field_code}`,
      label: field.field_label || field.field_code,
      local: fieldKindName(field.local_kind),
      incoming: fieldKindName(field.incoming_kind),
    })),
    story:
      scope.kind === "story"
        ? { id: scope.id, title, blocked: copyReason(ready.story_copy_blocked) }
        : null,
    other_library: ready.other_library,
    newer_unreadable: ready.newer_unreadable,
    unsupported: ready.unsupported_codecs.map(partName),
  };
}

export function foundPackage({
  path,
  scope,
  story_title,
  published_utc_ms,
  newer_unreadable,
}: VaultImportPackage): FoundPackage {
  return {
    path,
    title:
      scope.kind === "story"
        ? story_title || t("library.story.untitled")
        : scope.kind === "library"
          ? t("transfer.import.found_library")
          : t("transfer.import.scope_draft"),
    published: publishedAt(published_utc_ms),
    newer_unreadable,
  };
}

// Các mục lõi chưa xử lý, đã gom theo mục và kèm tên đọc ở máy (P-G46).
function leftovers(receipt: JsonValue | null): ImportLeftover[] {
  const list =
    receipt !== null && typeof receipt === "object" && !Array.isArray(receipt)
      ? receipt.leftover_items
      : null;
  return Array.isArray(list) ? (list as unknown as ImportLeftover[]) : [];
}

function leftoverName(
  { id, kind, title, chapter_no }: ImportLeftover,
  preview: ImportPreview,
): string {
  if (chapter_no !== null) return chapterName(chapter_no, title);
  if (kind === "story")
    return t("transfer.import.scope_story", {
      title: title ?? t("library.story.untitled"),
    });
  if (title !== null) return title;
  // Mô-đun không đọc được tên ở máy thì dùng tên đã thấy lúc xem trước.
  return (
    preview.items.find((item) => item.id === id)?.title ??
    (kind === "chapter" ? t("library.chapter.untitled") : kindName(kind))
  );
}

// Kết quả của việc đã xong. Kho đổi sau khi xem trước thì lõi bỏ lại mục đó.
export function importResult(
  preview: ImportPreview,
  request: ImportRequest,
  receipt: JsonValue | null,
): ImportResult {
  const { story } = preview;
  const unresolved = new Map(
    leftovers(receipt).map((item) => [item.id, leftoverName(item, preview)]),
  );
  // Mục tác giả đã bỏ qua thì màn nói trước rồi.
  for (const { id } of preview.items)
    if (request.decisions[id] === undefined) unresolved.delete(id);
  const copied = story !== null && request.decisions[story.id] === "copy";
  const skipped = new Set(unresolved.keys());
  return {
    copied: copied ? story.title : null,
    kinds: copied ? [] : importedKinds(preview, request, skipped),
    unresolved: [...unresolved.values()],
    kept: keptTitles(preview, request, skipped),
  };
}
