// Dựng dữ liệu của màn nhập gói từ các lệnh thật (phiếu P-E28).
import type { AppCommands } from "../../bridge/app-commands";
import { t } from "../../i18n/translate";
import type { ContextId } from "../../types/gen/ContextId";
import type { DocId } from "../../types/gen/DocId";
import type { ImportCopyBlock } from "../../types/gen/ImportCopyBlock";
import type { ImportItem as CoreItem } from "../../types/gen/ImportItem";
import type { StoryId } from "../../types/gen/StoryId";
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

interface Leftover {
  readonly key: string;
  readonly identity: boolean;
  // Mọi ID trong khóa, theo thứ tự lõi ghi.
  readonly ids: readonly string[];
  readonly chapter: string | null;
  readonly doc: { readonly id: string; readonly context: string | null } | null;
}

const UUID = /[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}/giu;

// Khóa là `<loại>:<ID>` hoặc `<loại>:{"chapter_id":…,"doc_id":…,"context_id":…}`.
function leftover(key: string, identity: boolean): Leftover {
  const field = (name: string) =>
    new RegExp(`"${name}":"([^"]+)"`, "u").exec(key)?.[1]?.toLowerCase() ??
    null;
  const doc = field("doc_id");
  return {
    key,
    identity,
    ids: key.toLowerCase().match(UUID) ?? [],
    chapter:
      field("chapter_id") ??
      /^chapter:([^{].*)$/u.exec(key)?.[1]?.toLowerCase() ??
      null,
    doc: doc === null ? null : { id: doc, context: field("context_id") },
  };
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
      leftover(key, JSON.stringify(outcome ?? null).includes('"identity"')),
    ];
  });
}

interface Named {
  readonly id: string;
  readonly name: string;
}

// Đọc một lượt để lấy tên; không đọc được thì chỉ thiếu tên, mục vẫn được đếm.
const attempt = <T>(read: Promise<T>): Promise<T | null> =>
  read.catch(() => null);

// Chương của một Truyện, tra được bằng cả ID Chương lẫn ID Doc: chữ của Chương nằm ở Doc.
async function readChapters(
  app: AppCommands,
  storyId: string,
  known: Map<string, Named>,
): Promise<void> {
  const list = await attempt(
    app.libChapterList({
      story_id: storyId as StoryId,
      context_id: null,
      scope: "story",
      volume_id: null,
    }),
  );
  for (const { chapter_id: id, doc_id, chapter_no, title } of list?.chapters ??
    []) {
    const named = known.get(id) ?? {
      id,
      name:
        chapter_no === null
          ? title || t("library.chapter.untitled")
          : chapterName(chapter_no, title),
    };
    known.set(id, named);
    if (doc_id !== null) known.set(doc_id, named);
  }
}

// Truyện trên Kệ, đọc hết mọi trang.
async function readShelf(app: AppCommands): Promise<Map<string, Named>> {
  const stories = new Map<string, Named>();
  for (;;) {
    const page = await attempt(
      app.libShelfList({
        offset: stories.size,
        limit: null,
        title_filter: null,
        sort: null,
      }),
    );
    const before = stories.size;
    for (const { story_id: id, title } of page?.stories ?? [])
      stories.set(id, {
        id,
        name: t("transfer.import.scope_story", {
          title: title || t("library.story.untitled"),
        }),
      });
    if (
      page === null ||
      stories.size === before ||
      stories.size >= page.total_stories
    )
      return stories;
  }
}

interface Owners {
  // Chương, bản thảo và mục đã xem trước, theo ID mục hoặc ID Doc.
  readonly items: ReadonlyMap<string, Named>;
  readonly stories: ReadonlyMap<string, Named>;
}

// Tìm chủ của các bản ghi còn lại. Gói cả Thư viện không nêu Truyện, nên hỏi chỗ của từng Doc trước; chỉ khi còn Chương
// chưa rõ (mới đổi tên) mới lần lượt đọc các Truyện trên Kệ.
async function readOwners(
  app: AppCommands,
  { items, story, scope }: ImportPreview,
  left: readonly Leftover[],
): Promise<Owners> {
  const known = new Map<string, Named>(
    items.map(({ id, title }) => [id, { id, name: title }]),
  );
  if (left.length === 0) return { items: known, stories: new Map() };
  const stories = story
    ? new Map([[story.id, { id: story.id, name: scope }]])
    : await readShelf(app);
  const chapters = new Set(
    left.flatMap(({ chapter }) => (chapter === null ? [] : [chapter])),
  );
  const homes = new Set<string>();
  for (const { doc } of left) {
    if (!doc?.context || known.has(doc.id)) continue;
    const place = await attempt(
      app.libDocPlaceGet({
        context_id: doc.context as ContextId,
        doc_id: doc.id as DocId,
      }),
    );
    if (place?.kind === "chapter") {
      homes.add(place.story_id);
      const { chapter_id: id, title } = place;
      const name = title || t("library.chapter.untitled");
      known.set(doc.id, known.get(id) ?? { id, name });
      chapters.add(id);
    } else if (place?.title)
      known.set(doc.id, { id: doc.id, name: place.title });
  }
  for (const id of new Set([...homes, ...stories.keys()])) {
    if ([...chapters].every((chapter) => known.has(chapter))) break;
    await readChapters(app, id, known);
  }
  return { items: known, stories };
}

function ownerOf(entry: Leftover, { items, stories }: Owners): Named | null {
  for (const source of [items, stories])
    for (const id of entry.ids) {
      const named = source.get(id);
      if (named) return named;
    }
  return null;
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
  const left = leftovers(receipt);
  const owners = await readOwners(app, preview, left);
  const unresolved = new Map<string, string>();
  for (const entry of left) {
    const owner = ownerOf(entry, owners);
    if (owner) unresolved.set(owner.id, owner.name);
    // Không rõ của mục nào thì coi là xung đột định danh đã báo ở bước xem trước, nếu bước đó có báo.
    else if (!entry.identity || !announced)
      unresolved.set(
        entry.doc?.id ?? (entry.ids.join() || entry.key),
        t("transfer.kind.unknown"),
      );
  }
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
