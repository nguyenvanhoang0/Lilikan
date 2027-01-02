// Ghi chú gắn đoạn của bộ lệnh mẫu (phiếu P-G01), cùng hình dạng trả và mã lỗi với `n3_editor/notes.rs` của lõi. Mẫu không
// giữ lịch sử lần gắn: mỗi lượt đọc tìm lại chỗ từ lần gắn đầu, nên chỉ đúng với các ca thường gặp.
import type { ContextId } from "../types/gen/ContextId";
import type { DocId } from "../types/gen/DocId";
import type { DocNote } from "../types/gen/DocNote";
import type { DocNoteAnchor } from "../types/gen/DocNoteAnchor";
import type { DocNoteBoundary } from "../types/gen/DocNoteBoundary";
import type { DocNotePlace } from "../types/gen/DocNotePlace";
import type { DocTarget } from "../types/gen/DocTarget";
import { PARAMS } from "../types/gen/params";
import type { JsonValue } from "../types/gen/serde_json/JsonValue";
import type { WritingCommands } from "./commands";

interface StoredAnchor {
  readonly anchor_id: string;
  readonly start: DocNoteBoundary;
  readonly end: DocNoteBoundary;
  // `null`: gắn cả đoạn.
  readonly excerpt: string | null;
  // Chữ của đoạn đầu lúc gắn, để nhận ra đoạn vừa nối vào đoạn khác.
  readonly paragraph: string;
}

export interface StoredNote extends Omit<DocNote, "anchor"> {
  context_id: ContextId;
  doc_id: DocId;
  anchor_id: string | null;
}

export interface NoteState {
  rows: StoredNote[];
  anchors: Record<string, StoredAnchor>;
}

interface Host {
  readonly state: () => NoteState;
  // Nội dung đang viết của Doc; Doc không có hay đã cất thì ném như lõi.
  readonly contentOf: (doc: DocTarget) => JsonValue;
  // Nội dung của một bản đã lưu, `undefined` khi không có bản đó.
  readonly revisionOf: (
    doc: DocTarget,
    revisionId: string,
  ) => JsonValue | undefined;
  readonly read: <T>(run: () => T) => Promise<T>;
  readonly write: <T>(opId: string, run: () => T) => Promise<T>;
  readonly fail: (code: "notfound.object" | "conflict.state") => never;
  readonly failField: (field: string) => never;
}

interface Paragraph {
  readonly id: string;
  readonly text: string[];
}

// Đoạn và tiêu đề theo thứ tự, chữ tách theo Unicode scalar như neo của lõi.
function paragraphsOf(content: JsonValue | undefined): Paragraph[] {
  if (typeof content !== "object" || content === null || Array.isArray(content))
    return [];
  const { type, attrs, content: children } = content;
  const inner = Array.isArray(children) ? children : [];
  if (type !== "paragraph" && type !== "heading")
    return inner.flatMap(paragraphsOf);
  const text = inner
    .map((node) =>
      typeof node === "object" && node !== null && !Array.isArray(node)
        ? node.type === "hardBreak"
          ? "\n"
          : typeof node.text === "string"
            ? node.text
            : ""
        : "",
    )
    .join("");
  const id =
    typeof attrs === "object" && attrs !== null && !Array.isArray(attrs)
      ? attrs.id
      : undefined;
  return [
    { id: typeof id === "string" ? id : "", text: Array.from(text) },
    ...inner.flatMap(paragraphsOf),
  ];
}

function excerptAt(
  paragraphs: readonly Paragraph[],
  start: DocNoteBoundary,
  end: DocNoteBoundary,
): string | null {
  const first = paragraphs.findIndex(({ id }) => id === start.paragraph_id);
  const last = paragraphs.findIndex(({ id }) => id === end.paragraph_id);
  if (
    first < 0 ||
    last < first ||
    start.offset > paragraphs[first].text.length ||
    end.offset > paragraphs[last].text.length ||
    (first === last && start.offset > end.offset)
  )
    return null;
  return paragraphs
    .slice(first, last + 1)
    .map(({ text }, at) =>
      text
        .slice(
          at === 0 ? start.offset : 0,
          first + at === last ? end.offset : undefined,
        )
        .join(""),
    )
    .join("\n");
}

// Chỗ duy nhất có đúng chữ trích, tìm trong các đoạn cho trước.
function findOnly(
  paragraphs: readonly Paragraph[],
  excerpt: string,
): Pick<StoredAnchor, "start" | "end"> | null {
  const places = paragraphs.flatMap(({ id, text }) => {
    const whole = text.join("");
    const found: number[] = [];
    for (let at = whole.indexOf(excerpt); at >= 0;) {
      found.push(Array.from(whole.slice(0, at)).length);
      at = whole.indexOf(excerpt, at + 1);
    }
    return found.map((offset) => ({ id, offset }));
  });
  if (places.length !== 1) return null;
  const [{ id, offset }] = places;
  return {
    start: { paragraph_id: id, offset },
    end: { paragraph_id: id, offset: offset + Array.from(excerpt).length },
  };
}

function standing(
  anchor: StoredAnchor,
  paragraphs: readonly Paragraph[],
): DocNoteAnchor {
  const { anchor_id, start, end, excerpt } = anchor;
  const shown = (
    state: DocNoteAnchor["state"],
    place = { start, end },
  ): DocNoteAnchor => ({ anchor_id, state, ...place, excerpt });
  const has = (id: string) => paragraphs.some((found) => found.id === id);
  if (excerpt === null) {
    if (has(start.paragraph_id)) return shown("attached");
    const host = anchor.paragraph.trim()
      ? paragraphs.filter(({ text }) =>
          text.join("").includes(anchor.paragraph),
        )
      : [];
    if (host.length !== 1) return shown("lost");
    const at = { paragraph_id: host[0].id, offset: 0 };
    return shown("attached", { start: at, end: at });
  }
  if (excerptAt(paragraphs, start, end) === excerpt) return shown("attached");
  if (start.paragraph_id === end.paragraph_id) {
    const own = paragraphs.filter(({ id }) => id === start.paragraph_id);
    const place = findOnly(own, excerpt) ?? findOnly(paragraphs, excerpt);
    if (place) return shown("attached", place);
  }
  return shown(
    has(start.paragraph_id) && has(end.paragraph_id) ? "changed" : "lost",
  );
}

export type NoteCommands = Pick<
  WritingCommands,
  | "edNoteList"
  | "edNoteAdd"
  | "edNoteUpdate"
  | "edNoteRemove"
  | "edNoteRestore"
  | "edNoteRelink"
>;

export function sampleNotes(host: Host): NoteCommands {
  const { state, fail, failField } = host;
  const targetOf = ({ context_id, doc_id }: StoredNote): DocTarget => ({
    context_id,
    doc_id,
  });
  const describe = (
    { context_id, doc_id, anchor_id, ...row }: StoredNote,
    paragraphs = paragraphsOf(host.contentOf({ context_id, doc_id })),
  ): DocNote => {
    const anchor = anchor_id === null ? null : state().anchors[anchor_id];
    return { ...row, anchor: anchor && standing(anchor, paragraphs) };
  };
  const noteAt = (note_id: string): StoredNote => {
    const row =
      state().rows.find((found) => found.note_id === note_id) ??
      fail("notfound.object");
    host.contentOf(targetOf(row));
    return row;
  };
  const checkBody = (body: string) => {
    if (
      body.trim() === "" ||
      Array.from(body).length > PARAMS.ghi_chu.chu_toi_da
    )
      failField("body");
  };
  // Neo mới trên một bản đã lưu, hoặc `null` cho cả bài.
  const bind = (
    doc: DocTarget,
    revisionId: string,
    place: DocNotePlace,
    anchor_id: string,
  ): string | null => {
    if (place.kind === "doc") return null;
    const paragraphs = paragraphsOf(
      host.revisionOf(doc, revisionId) ?? failField("revision_id"),
    );
    const start =
      place.kind === "range"
        ? place.start
        : { paragraph_id: place.paragraph_id, offset: 0 };
    const end = place.kind === "range" ? place.end : start;
    const text = excerptAt(paragraphs, start, end) ?? failField("start");
    if (place.kind === "range" && text === "") failField("place");
    state().anchors[anchor_id] = {
      anchor_id,
      start,
      end,
      excerpt: place.kind === "range" ? text : null,
      paragraph:
        paragraphs.find(({ id }) => id === start.paragraph_id)?.text.join("") ??
        "",
    };
    return anchor_id;
  };

  return {
    edNoteList: ({ context_id, doc_id }) =>
      host.read(() => {
        const paragraphs = paragraphsOf(host.contentOf({ context_id, doc_id }));
        return {
          notes: state()
            .rows.filter(
              (row) => row.context_id === context_id && row.doc_id === doc_id,
            )
            .map((row) => describe(row, paragraphs)),
        };
      }),
    edNoteAdd: ({ op_id, context_id, doc_id, revision_id, place, body }) =>
      host.write(op_id, () => {
        checkBody(body);
        const doc = { context_id, doc_id };
        host.contentOf(doc);
        const now = Date.now();
        const row: StoredNote = {
          ...doc,
          note_id: op_id,
          body,
          done: false,
          anchor_id: bind(doc, revision_id, place, crypto.randomUUID()),
          created_utc_ms: now,
          updated_utc_ms: now,
        };
        state().rows.push(row);
        return { note: describe(row) };
      }),
    edNoteUpdate: ({ op_id, note_id, body, done }) =>
      host.write(op_id, () => {
        if (body !== undefined) checkBody(body);
        const row = noteAt(note_id);
        Object.assign(row, {
          ...(body !== undefined && { body }),
          ...(done !== undefined && { done }),
          updated_utc_ms: Date.now(),
        });
        return { note: describe(row) };
      }),
    edNoteRemove: ({ op_id, note_id }) =>
      host.write(op_id, () => {
        const notes = state();
        const row = notes.rows.find((found) => found.note_id === note_id);
        if (!row) return { note: null };
        const note = describe(row);
        notes.rows = notes.rows.filter((found) => found !== row);
        return { note };
      }),
    edNoteRestore: ({ op_id, context_id, doc_id, ...kept }) =>
      host.write(op_id, () => {
        const row: StoredNote = { ...kept, context_id, doc_id };
        const notes = state();
        host.contentOf({ context_id, doc_id });
        if (notes.rows.some((found) => found.note_id === row.note_id))
          fail("conflict.state");
        if (row.anchor_id !== null && !notes.anchors[row.anchor_id])
          failField("anchor_id");
        notes.rows.push(row);
        notes.rows.sort((a, b) => a.created_utc_ms - b.created_utc_ms);
        return { note: describe(row) };
      }),
    edNoteRelink: ({ op_id, note_id, revision_id, place }) =>
      host.write(op_id, () => {
        const row = noteAt(note_id);
        if (place.kind === "doc") failField("place");
        const before =
          row.anchor_id === null ? null : state().anchors[row.anchor_id];
        const isSameKind =
          before !== null &&
          (before.excerpt === null) === (place.kind === "paragraph");
        row.anchor_id = bind(
          targetOf(row),
          revision_id,
          place,
          isSameKind ? before.anchor_id : crypto.randomUUID(),
        );
        row.updated_utc_ms = Date.now();
        return { note: describe(row) };
      }),
  };
}
