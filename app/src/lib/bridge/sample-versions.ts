// Phiên bản của bộ lệnh mẫu (phiếu P-E25), theo luật của lõi ở `n4_versions`. Đầu làm việc nằm ở chính Doc mẫu, sổ
// này giữ phần còn lại; Doc chưa có sổ là Doc một phiên bản.
import { compareContents } from "../workspace/compare.sample";
import {
  createVersion,
  recordWrite,
  isUntouched,
  nextVersionNo,
  removeVersion,
  renameVersion,
  setMain,
  setWorking,
  versionOf,
  workingVersionId,
  type VersionBook,
} from "../features/versions/version-book";
import { lastDay } from "./sample-last-day";
import type { BeforeSplitInfo } from "../types/gen/BeforeSplitInfo";
import type { CheckpointInfo } from "../types/gen/CheckpointInfo";
import type { VerCompareRes } from "../types/gen/VerCompareRes";
import type { VerListRes } from "../types/gen/VerListRes";
import type { JsonValue } from "../types/gen/serde_json/JsonValue";

export interface VersionedDoc {
  version_id: string;
  revision_id: string;
  content: JsonValue;
  updated_utc_ms?: number;
  versions?: VersionBook;
}

type Fail = (
  code: "conflict.stale" | "conflict.state" | "notfound.object",
) => never;

// Đầu làm việc luôn đọc ở Doc, để sửa thẳng Doc mẫu (bộ thử dựng kho) không để lại nội dung cũ trong sổ.
function bookOf(doc: VersionedDoc): VersionBook {
  const { version_id, revision_id, content } = doc;
  const book = doc.versions;
  if (book?.list.working_revision_id === revision_id)
    return { ...book, contents: { ...book.contents, [revision_id]: content } };
  const now = doc.updated_utc_ms ?? Date.now();
  return {
    list: {
      main_version_id: version_id,
      main_auto: true,
      working_revision_id: revision_id,
      versions: [
        {
          version_id,
          version_no: 1,
          label: null,
          source_revision_id: null,
          tip_revision_id: revision_id,
          created_utc_ms: now,
        },
      ],
      revisions: [
        {
          revision_id,
          version_id,
          parent_revision_id: null,
          save_kind: "auto",
          is_content_write: true,
          saved_utc_ms: now,
        },
      ],
      checkpoints: [],
      last_day: { day_points: [], latest_saves: [] },
      before_splits: [],
    },
    contents: { [revision_id]: content },
  };
}

// Bản mẫu đã lưu trước P-A99 chưa có danh sách này.
const beforeSplits = (list: VerListRes): BeforeSplitInfo[] =>
  (list as Partial<VerListRes>).before_splits ?? [];

// Bản tự lưu đã qua mà không mốc, nguồn, đầu phiên bản hay luật giữ trong ngày nào trỏ tới thì bỏ, để kho mẫu trong tab không phình.
function prune(book: VersionBook): VersionBook {
  const { list, contents } = book;
  const day = lastDay(list, Date.now());
  const kept = new Set([
    ...[...day.day_points, ...day.latest_saves].map((item) => item.revision_id),
    list.working_revision_id,
    ...list.versions.flatMap((item) => [
      item.tip_revision_id,
      item.source_revision_id,
    ]),
    ...list.checkpoints.map((item) => item.revision_id),
    ...beforeSplits(list).map((item) => item.revision_id),
  ]);
  return {
    list: {
      ...list,
      revisions: list.revisions.filter((item) => kept.has(item.revision_id)),
    },
    contents: Object.fromEntries(
      Object.entries(contents).filter(([id]) => kept.has(id)),
    ),
  };
}

function keep(doc: VersionedDoc, next: VersionBook): void {
  const book = prune(next);
  const { working_revision_id } = book.list;
  doc.versions = book;
  doc.version_id = workingVersionId(book.list) ?? doc.version_id;
  doc.revision_id = working_revision_id;
  doc.content = book.contents[working_revision_id] ?? null;
}

// Các bản của Chương ở Tiến độ, thứ tự như lõi: mốc cũ trước, rồi bản mới nhất của từng phiên bản, bản chính cuối cùng.
export const publishableRevisions = (list: VerListRes) => {
  const main = list.main_version_id;
  const rows = list.versions.flatMap(
    ({ version_id, version_no, tip_revision_id }) =>
      list.revisions
        .filter((item) => item.version_id === version_id)
        .map(({ revision_id }) => ({
          revision_id,
          version_no,
          pickable: revision_id === tip_revision_id,
          main: version_id === main,
        })),
  );
  return rows
    .sort(
      (a, b) =>
        Number(a.pickable) - Number(b.pickable) ||
        Number(a.main) - Number(b.main) ||
        a.version_no - b.version_no,
    )
    .map(({ revision_id, version_no, pickable }) => ({
      revision_id,
      version_no,
      pickable,
    }));
};

export function listVersions(doc: VersionedDoc): VerListRes {
  const { list } = bookOf(doc);
  return {
    ...list,
    last_day: lastDay(list, Date.now()),
    before_splits: beforeSplits(list),
    next_version_no: nextVersionNo(list),
  };
}

// Ghim hoặc gỡ nhãn của mốc ngay trước lúc chia, theo Chương giữ nửa sau.
export function labelSplit(
  doc: VersionedDoc,
  chapter_id: BeforeSplitInfo["chapter_id"],
  revision_id: string | null,
): void {
  const book = bookOf(doc);
  const before_splits = beforeSplits(book.list).filter(
    (item) => item.chapter_id !== chapter_id,
  );
  if (revision_id !== null)
    before_splits.push({ revision_id, chapter_id, is_archived: false });
  keep(doc, { ...book, list: { ...book.list, before_splits } });
}

// Đầu của một phiên bản, `null` là bản chính.
export function versionTip(doc: VersionedDoc, versionId: string | null) {
  const { list, contents } = bookOf(doc);
  const version =
    versionOf(list, versionId ?? list.main_version_id) ??
    versionOf(list, list.main_version_id);
  const revision_id = version?.tip_revision_id ?? doc.revision_id;
  return {
    version_id: version?.version_id ?? doc.version_id,
    revision_id,
    content: contents[revision_id] ?? null,
  };
}

// Mốc mới nhất của bản chính, nơi nhãn tiến độ gắn vào, theo luật của `latest.rs` ở lõi: bản vừa tạo, chưa viết gì
// thì lấy mốc mà nó tách ra.
export function latestMainSave(
  doc: VersionedDoc,
): { revision_id: string; saved_utc_ms: number | null } | undefined {
  const { list } = bookOf(doc);
  const saveOf = (id?: string | null) =>
    list.revisions.find((item) => item.revision_id === id);
  let save = saveOf(versionOf(list, list.main_version_id)?.tip_revision_id);
  while (save && !save.is_content_write)
    save = saveOf(versionOf(list, save.version_id)?.source_revision_id);
  if (!save) return undefined;
  const { revision_id, saved_utc_ms } = save;
  return revision_id === doc.revision_id
    ? { revision_id, saved_utc_ms: doc.updated_utc_ms ?? null }
    : { revision_id, saved_utc_ms };
}

// Lưu lên đầu của một phiên bản; có chữ mới thì đầu làm việc chuyển theo, không thì mọi đầu đứng yên.
export function saveVersion(
  doc: VersionedDoc,
  write: {
    expected_rev: string;
    content: JsonValue;
    session_end: boolean;
  },
  fail: Fail,
): string {
  let book = bookOf(doc);
  const version = book.list.versions.find(
    ({ tip_revision_id }) => tip_revision_id === write.expected_rev,
  );
  if (!version) fail("conflict.stale");
  const now = Date.now();
  let revision_id = write.expected_rev;
  const old = JSON.stringify(book.contents[revision_id]);
  if (old !== JSON.stringify(write.content)) {
    const list = { ...book.list, working_revision_id: revision_id };
    revision_id = crypto.randomUUID();
    book = recordWrite(
      { ...book, list },
      { revision_id, content: write.content, now },
    );
  }
  if (write.session_end)
    book = withCheckpoint(book, version.version_id, revision_id, now);
  keep(doc, book);
  return revision_id;
}

function withCheckpoint(
  book: VersionBook,
  version_id: string,
  revision_id: string,
  now: number,
): VersionBook {
  if (book.list.checkpoints.some((item) => item.revision_id === revision_id))
    return book;
  const checkpoint: CheckpointInfo = {
    checkpoint_id: crypto.randomUUID(),
    revision_id,
    version_id,
    checkpoint_kind: "session_end",
    label: null,
    created_utc_ms: now,
  };
  return {
    ...book,
    list: {
      ...book.list,
      checkpoints: [...book.list.checkpoints, checkpoint],
    },
  };
}

export function createSampleVersion(
  doc: VersionedDoc,
  req: {
    op_id: string;
    expected_rev: string;
    source_revision_id: string | null;
    label: string | null;
  },
  fail: Fail,
) {
  if (doc.revision_id !== req.expected_rev) fail("conflict.stale");
  const source = req.source_revision_id;
  if (source !== null && bookOf(doc).contents[source] === undefined)
    fail("notfound.object");
  keep(
    doc,
    createVersion(bookOf(doc), {
      source,
      version_id: req.op_id,
      revision_id: crypto.randomUUID(),
      label: req.label,
      now: Date.now(),
    }),
  );
  return {
    version_id: req.op_id,
    version_no: versionOf(listVersions(doc), req.op_id)?.version_no ?? 0,
    revision_id: doc.revision_id,
  };
}

export function setSampleMain(
  doc: VersionedDoc,
  req: { expected_rev: string; version_id: string | null },
  fail: Fail,
) {
  const book = bookOf(doc);
  if (req.version_id !== null && !versionOf(book.list, req.version_id))
    fail("notfound.object");
  const next = setMain(book, req.version_id);
  const { main_version_id, main_auto } = next.list;
  const isSet =
    main_version_id === book.list.main_version_id &&
    main_auto === book.list.main_auto;
  if (!isSet) {
    if (doc.revision_id !== req.expected_rev) fail("conflict.stale");
    keep(doc, next);
  }
  return { main_version_id, main_auto };
}

export function setSampleWorking(
  doc: VersionedDoc,
  { expected_rev, version_id }: { expected_rev: string; version_id: string },
  fail: Fail,
) {
  const book = bookOf(doc);
  if (!versionOf(book.list, version_id)) fail("notfound.object");
  if (doc.revision_id === expected_rev) keep(doc, setWorking(book, version_id));
  else if (doc.version_id !== version_id) fail("conflict.stale");
  return { version_id, working_revision_id: doc.revision_id };
}

export function undoSampleVersion(
  doc: VersionedDoc,
  req: { version_id: string; return_revision_id: string },
  fail: Fail,
) {
  const book = bookOf(doc);
  if (versionOf(book.list, req.version_id)) {
    if (!isUntouched(book.list, req.version_id)) fail("conflict.state");
    keep(doc, removeVersion(book, req.version_id, req.return_revision_id));
  }
  return {
    working_revision_id: doc.revision_id,
    working_version_id: doc.version_id,
  };
}

export function renameSampleVersion(
  doc: VersionedDoc,
  req: {
    version_id: string;
    expected_label: string | null;
    label: string | null;
  },
  fail: Fail,
) {
  const book = bookOf(doc);
  const version = versionOf(book.list, req.version_id);
  if (!version) return fail("notfound.object");
  const label = req.label?.trim() || null;
  if (version.label !== label) {
    if (version.label !== req.expected_label) fail("conflict.stale");
    keep(doc, renameVersion(book, req.version_id, label));
  }
  return { version_id: req.version_id, label };
}

export function restoreSample(
  doc: VersionedDoc,
  req: { op_id: string; expected_rev: string; source_revision_id: string },
  fail: Fail,
) {
  if (doc.revision_id !== req.expected_rev) fail("conflict.stale");
  const book = bookOf(doc);
  const content = book.contents[req.source_revision_id];
  if (content === undefined) fail("notfound.object");
  keep(
    doc,
    recordWrite(book, { revision_id: req.op_id, content, now: Date.now() }),
  );
  return { revision_id: doc.revision_id, version_id: doc.version_id };
}

// Nội dung của một bản đã lưu, trống khi bản đó không còn.
export const savedContent = (
  doc: VersionedDoc,
  revisionId: string,
): JsonValue | undefined => bookOf(doc).contents[revisionId];

export function sampleRevision(
  doc: VersionedDoc,
  revisionId: string,
  fail: Fail,
): JsonValue {
  const content = bookOf(doc).contents[revisionId];
  return content === undefined ? fail("notfound.object") : content;
}

export const compareSample = (
  doc: VersionedDoc,
  before: string,
  after: string,
  fail: Fail,
): VerCompareRes =>
  compareContents(
    sampleRevision(doc, before, fail),
    sampleRevision(doc, after, fail),
  );
