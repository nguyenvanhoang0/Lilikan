// Đưa Chương, bản thảo và cả Quyển của bộ lệnh mẫu vào Lưu trữ rồi trả lại (phiếu P-E33), theo cùng luật với
// `vault_archive`, `vault_restore`, `vault_archive_preview` và `lib_volume_delete` của lõi. Hàm ném mã lỗi qua `fail`.
import type { ArchiveAttached } from "../types/gen/ArchiveAttached";
import type { Chapter } from "../types/gen/Chapter";
import type { ChapterId } from "../types/gen/ChapterId";
import type { ContextId } from "../types/gen/ContextId";
import type { DocId } from "../types/gen/DocId";
import type { LostArchiveItem } from "../types/gen/LostArchiveItem";
import type { StoryId } from "../types/gen/StoryId";
import type { VaultArchiveItem } from "../types/gen/VaultArchiveItem";
import type { VaultArchivePreviewRes } from "../types/gen/VaultArchivePreviewRes";
import type { Volume } from "../types/gen/Volume";
import type { VolumeId } from "../types/gen/VolumeId";
import { ungathered } from "./sample-structure";

interface RemovableChapter extends Chapter {
  story_id: StoryId;
  // Trống thì Chương chỉ có bài chính với một phiên bản.
  attached?: ArchiveAttached;
}

interface RemovableDoc {
  context_id: ContextId;
  title?: string;
  draft?: { volume_id: VolumeId | null };
  archived?: boolean;
}

interface RemovableStory {
  story: { story_id: StoryId; title: string };
  context_id: ContextId;
  volumes: Volume[];
}

// Phần đã rời Truyện theo gốc của lượt, để trả lại đúng chỗ.
export interface SampleRemoved {
  story_id: StoryId;
  // Thứ tự kể của cả Truyện trước lượt lưu trữ.
  order: ChapterId[];
  chapters: RemovableChapter[];
  docs: DocId[];
  volume: { row: Volume; index: number } | null;
}

interface Host<C extends RemovableChapter> {
  readonly stories: () => RemovableStory[];
  readonly chaptersOf: (storyId: StoryId) => C[];
  readonly place: (storyId: StoryId, chapters: C[]) => void;
  readonly docs: Record<string, RemovableDoc>;
  readonly removed: Record<string, SampleRemoved>;
  readonly rows: () => VaultArchiveItem[];
  readonly fail: typeof import("./sample-commands").fail;
}

const attachedOf = ({ attached, doc_id }: RemovableChapter): ArchiveAttached =>
  attached ?? {
    docs: doc_id === null ? 0 : 1,
    notes: 0,
    versions: doc_id === null ? 0 : 1,
  };

export function sampleRemoval<C extends RemovableChapter>(host: Host<C>) {
  const { docs, removed, fail } = host;

  function locate(id: string) {
    for (const story of host.stories()) {
      const chapters = host.chaptersOf(story.story.story_id);
      const chapter = chapters.find((item) => item.chapter_id === id);
      const index = story.volumes.findIndex((item) => item.volume_id === id);
      const doc = docs[id];
      const draft =
        doc?.draft && !doc.archived && doc.context_id === story.context_id
          ? doc
          : undefined;
      if (chapter || index >= 0 || draft)
        return { story, chapters, chapter, index, draft };
    }
    return null;
  }

  function draftsOf(story: RemovableStory, volumeId: string): DocId[] {
    return Object.keys(docs).filter((id) => {
      const doc = docs[id];
      return (
        doc?.context_id === story.context_id &&
        !doc.archived &&
        doc.draft?.volume_id === volumeId
      );
    }) as DocId[];
  }

  // Mục của Quyển đã ở Lưu trữ riêng: vẫn giữ Quyển khỏi bị xóa hẳn.
  const storedIn = (volumeId: string) =>
    host.rows().some((row) => row.volume?.volume_id === volumeId);

  const find = (id: string) =>
    locate(id) ??
    fail(
      host.rows().some((row) => row.object_id === id)
        ? "notfound.archived"
        : "notfound.object",
    );

  function preview(id: string): VaultArchivePreviewRes {
    const { story, chapters, chapter, index, draft } = find(id);
    if (chapter) {
      const attached = attachedOf(chapter);
      return {
        item_kind: "chapter",
        title: chapter.title,
        number: chapter.chapter_no,
        attached,
        extra: attached.docs > 1 || attached.notes > 0,
      };
    }
    if (draft)
      return { item_kind: "doc", title: draft.title ?? "", versions: 1 };
    const inside = chapters.filter((item) => item.volume_id === id);
    const drafts = draftsOf(story, id).length;
    const sum = (key: keyof ArchiveAttached) =>
      inside.reduce((total, item) => total + attachedOf(item)[key], 0);
    return {
      item_kind: "volume",
      title: story.volumes[index]?.title ?? "",
      chapters: inside.length,
      drafts,
      attached: {
        docs: sum("docs"),
        notes: sum("notes"),
        versions: sum("versions"),
      },
      outcome:
        inside.length + drafts > 0 || storedIn(id) ? "archive" : "delete_empty",
    };
  }

  // Đưa ra khỏi Truyện và trả các hàng của Lưu trữ, gốc đứng đầu. `null`: mục không thuộc Truyện mẫu nào.
  function remove(id: string): VaultArchiveItem[] | null {
    const found = locate(id);
    if (!found) return null;
    const { story, chapters, chapter, index, draft } = found;
    const { story_id, title } = story.story;
    const taken = chapter
      ? [chapter]
      : draft
        ? []
        : chapters.filter((item) => item.volume_id === id);
    const drafts = draft ? [id as DocId] : chapter ? [] : draftsOf(story, id);
    const row = story.volumes[index];
    const volumeOf = (volumeId: VolumeId | null) => {
      const at = story.volumes.findIndex((v) => v.volume_id === volumeId);
      const volume = story.volumes[at];
      return volume
        ? {
            number: at + 1,
            volume_id: volume.volume_id,
            title: volume.title,
            archived: row !== undefined,
          }
        : null;
    };
    const base = {
      scope_id: story_id as string,
      story_id: story_id as string,
      story_title: title,
      archived_utc_ms: Date.now(),
      root_id: id,
      number: null,
      volume: null,
      attached: null,
    };
    const rows: VaultArchiveItem[] = [
      ...(row
        ? [
            {
              ...base,
              object_id: id,
              item_kind: "volume",
              title: row.title,
              number: index + 1,
            },
          ]
        : []),
      ...taken.map((item) => ({
        ...base,
        object_id: item.chapter_id,
        item_kind: "chapter",
        title: item.title,
        number: item.chapter_no,
        volume: volumeOf(item.volume_id),
        attached: attachedOf(item),
      })),
      ...drafts.map((docId) => ({
        ...base,
        object_id: docId,
        item_kind: "doc",
        title: docs[docId]?.title ?? "",
        volume: volumeOf(docs[docId]?.draft?.volume_id ?? null),
      })),
    ];
    removed[id] = {
      story_id,
      order: chapters.map((item) => item.chapter_id),
      chapters: taken,
      docs: drafts,
      volume: row ? { row, index } : null,
    };
    host.place(
      story_id,
      chapters.filter((item) => !taken.includes(item)),
    );
    for (const docId of drafts) {
      const doc = docs[docId];
      if (doc) doc.archived = true;
    }
    if (row) {
      story.volumes.splice(index, 1);
      for (const item of host.rows())
        if (item.volume?.volume_id === id)
          item.volume = { ...item.volume, archived: true };
    }
    return rows;
  }

  function putBack(id: string, outside: boolean): void {
    const back = removed[id];
    if (!back) return;
    const { story_id, order, volume } = back;
    const story = host.stories().find((s) => s.story.story_id === story_id);
    if (!story) return;
    Reflect.deleteProperty(removed, id);
    if (volume) story.volumes.splice(volume.index, 0, volume.row);
    for (const docId of back.docs) {
      const doc = docs[docId];
      if (!doc) continue;
      doc.archived = false;
      if (outside) doc.draft = { volume_id: null };
    }
    const chapters = back.chapters.map((item) =>
      outside ? { ...item, volume_id: null } : item,
    ) as C[];
    host.place(
      story_id,
      ungathered([...host.chaptersOf(story_id), ...chapters], {
        order,
        from: chapters,
        created: null,
        placed: null,
      }),
    );
  }

  // Mục gốc đang giữ một Doc ở Lưu trữ, như `lost_archive_item` của lõi (phiếu P-F20).
  function holding(docId: DocId): LostArchiveItem | null {
    for (const [id, { chapters, docs: drafts, volume }] of Object.entries(
      removed,
    ))
      if (
        drafts.includes(docId) ||
        chapters.some(({ doc_id }) => doc_id === docId)
      )
        return {
          kind: volume ? "volume" : drafts.includes(docId) ? "doc" : "chapter",
          id,
        };
    return null;
  }

  return { preview, remove, putBack, holding };
}
