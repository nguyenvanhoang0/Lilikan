// Dựng dữ liệu của màn nhập gói từ các lệnh thật (phiếu P-E28).
import type { AppCommands } from "../../bridge/app-commands";
import { t } from "../../i18n/translate";
import type { ImportCopyBlock } from "../../types/gen/ImportCopyBlock";
import type { ImportItem as CoreItem } from "../../types/gen/ImportItem";
import type { StoryId } from "../../types/gen/StoryId";
import type { VaultImportReady } from "../../types/gen/VaultImportReady";
import type { JsonValue } from "../../types/gen/serde_json/JsonValue";
import { fieldKindName, kindName, partName } from "./labels";
import {
  importedKinds,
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
  const parent = block.parent_title ?? kindName(block.parent_kind);
  return block.parent_kind === "volume"
    ? t("transfer.import.copy_blocked.volume", { volume: parent })
    : t("transfer.import.copy_blocked.archived", { parent });
}

const TAKE_REASONS = new Set(["body_unlinked", "in_use", "merge_state"]);

function takeReason(item: CoreItem): string | null {
  if (item.take_incoming_allowed || item.identity_conflict) return null;
  const reason = item.take_incoming_blocked ?? "";
  return t(
    `transfer.import.take_blocked.${TAKE_REASONS.has(reason) ? reason : "other"}`,
  );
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
    unsupported: ready.unsupported_codecs.map(partName),
  };
}

interface Leftover {
  readonly key: string;
  readonly identity: boolean;
}

// `unresolved_items` của biên nhận: `{ item_key, outcome: { code, detail? } }`.
function leftovers(receipt: JsonValue | null): Leftover[] {
  const list =
    receipt !== null && typeof receipt === "object" && !Array.isArray(receipt)
      ? receipt.unresolved_items
      : null;
  if (!Array.isArray(list)) return [];
  return list.flatMap((entry) => {
    if (entry === null || typeof entry !== "object" || Array.isArray(entry))
      return [];
    const { item_key: key, outcome } = entry;
    if (typeof key !== "string") return [];
    return [
      { key, identity: JSON.stringify(outcome ?? null).includes('"identity"') },
    ];
  });
}

const UUID = /[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}/giu;

interface Named {
  readonly id: string;
  readonly name: string;
}

// Chương của Truyện trong gói, tra được bằng cả ID Chương lẫn ID Doc: chữ của Chương nằm ở Doc.
async function readChapters(
  app: AppCommands,
  storyId: string,
): Promise<Map<string, Named>> {
  const found = new Map<string, Named>();
  const { chapters } = await app.libChapterList({
    story_id: storyId as StoryId,
    context_id: null,
    scope: "story",
    volume_id: null,
  });
  for (const { chapter_id: id, doc_id, chapter_no, title } of chapters) {
    const name =
      chapter_no === null
        ? title || t("library.chapter.untitled")
        : chapterName(chapter_no, title);
    found.set(id, { id, name });
    if (doc_id !== null) found.set(doc_id, { id, name });
  }
  return found;
}

// Kết quả của việc đã xong. Kho đổi sau khi xem trước thì lõi bỏ lại mục đó; một mục có thể để lại nhiều bản ghi nên
// gom theo mục rồi mới đếm.
export async function importResult(
  app: AppCommands,
  preview: ImportPreview,
  request: ImportRequest,
  receipt: JsonValue | null,
): Promise<ImportResult> {
  const { story } = preview;
  const announced = preview.items.some(({ collides }) => collides);
  const left = leftovers(receipt).filter(
    ({ identity }) => !identity || !announced,
  );
  const known = new Map<string, Named>(
    preview.items.map(({ id, title }) => [id, { id, name: title }]),
  );
  if (left.length > 0 && story !== null) {
    // Không đọc được tên thì vẫn nói còn mục chưa xử lý.
    const chapters = await readChapters(app, story.id).catch(
      () => new Map<string, Named>(),
    );
    for (const [id, named] of chapters)
      known.set(id, known.get(named.id) ?? named);
  }
  const unresolved = new Map<string, string>();
  for (const { key } of left) {
    const ids: readonly string[] = key.toLowerCase().match(UUID) ?? [];
    const owner =
      ids.map((id) => known.get(id)).find((named) => named !== undefined) ??
      (story !== null && ids.includes(story.id)
        ? { id: story.id, name: preview.scope }
        : { id: ids.join() || key, name: t("transfer.kind.unknown") });
    unresolved.set(owner.id, owner.name);
  }
  // Mục tác giả đã bỏ qua thì màn nói trước rồi.
  for (const { id } of preview.items)
    if (request.decisions[id] === undefined) unresolved.delete(id);
  const copied = story !== null && request.decisions[story.id] === "copy";
  return {
    copied: copied ? story.title : null,
    kinds: copied
      ? []
      : importedKinds(preview, request, new Set(unresolved.keys())),
    unresolved: [...unresolved.values()],
  };
}
