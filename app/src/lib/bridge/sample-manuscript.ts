// Nhập bản thảo từ tệp của cầu mẫu (phiếu P-F66). Đọc được phần đơn giản của Markdown và văn bản: đề mục `#`, dòng
// «Chương N», đoạn cách nhau bằng dòng trống; đủ để đi hết luồng trên trình duyệt. Bộ đọc thật ở
// `n1_vault/manuscript/`; `app/tests/fixtures/p-f66` giữ hai bên trả giống nhau ở các tệp mẫu.
import { countWords } from "../editor/word-count";
import type { AppError } from "../types/gen/AppError";
import type { FieldError } from "../types/gen/FieldError";
import type { FileImportChapter } from "../types/gen/FileImportChapter";
import type { FileImportJump } from "../types/gen/FileImportJump";
import type { FileImportKind } from "../types/gen/FileImportKind";
import type { FileImportNumbers } from "../types/gen/FileImportNumbers";
import type { FileImportPreview } from "../types/gen/FileImportPreview";
import type { FileImportSplit } from "../types/gen/FileImportSplit";
import type { VaultFileImportPreviewReq } from "../types/gen/VaultFileImportPreviewReq";
import type { VaultFileImportPreviewRes } from "../types/gen/VaultFileImportPreviewRes";
import type { VaultFileImportReq } from "../types/gen/VaultFileImportReq";

// Đường dẫn → chữ của tệp. Chữ có ký tự rỗng là tệp hỏng.
export type SampleManuscripts = Readonly<Record<string, string>>;

const EXCERPT_CHARS = 300;

// Bản thảo có sẵn của hộp chọn mẫu: đủ Chương để danh sách phải cuộn.
export const SAMPLE_MANUSCRIPTS: SampleManuscripts = {
  "D:\\Bản thảo\\Mùa gió chướng.md": Array.from(
    { length: 60 },
    (_, index) =>
      `# Chương ${index + 1}: Bến ${index + 1}\n\nĐò số ${index + 1} ghé cồn Phụng.\n\nNước lên.\n\n`,
  ).join(""),
};

interface Block {
  // Cấp đề mục; 0 là đoạn thường.
  readonly level: number;
  readonly text: string;
}

interface SourceFile {
  readonly stem: string;
  readonly blocks: readonly Block[];
}

interface Part {
  readonly head: Block | null;
  readonly body: Block[];
  readonly volume: boolean;
}

interface SplitPart extends FileImportChapter {
  readonly lines: readonly string[];
}

export interface SampleImportItem {
  readonly volume: number | null;
  readonly title: string;
  readonly kind: FileImportKind;
  readonly lines: readonly string[];
}

const LABEL = /^(Quyển|Chương)\s+(\d+(?:-\d+)?)\s*[:.–-]?\s*(.*)$/u;
const UNNUMBERED = /^(?:mở đầu|lời mở đầu|tiền truyện|vĩ thanh|kết)$/iu;
const OPENING = /^(?:mở đầu|lời mở đầu|tiền truyện)$/iu;

// Dấu băm giả: chỉ cần đổi khi chữ của tệp đổi.
function hashOf(text: string): string {
  let hash = 7;
  for (const character of text)
    hash = (hash * 31 + (character.codePointAt(0) ?? 0)) % 0x1fffffffffffff;
  return hash.toString(16).padStart(64, "0");
}

function readFile(path: string, text: string): SourceFile {
  const name = path.split(/[\\/]/u).at(-1) ?? "";
  const plain = name.endsWith(".txt");
  const lines = text.replace(/\n+$/u, "").split("\n");
  const blank = (line: string | undefined) => (line ?? "").trim() === "";
  // Có hai dòng chữ liền nhau thì mỗi dòng là một đoạn và dòng trống là khoảng nghỉ; không thì dòng trống chỉ để ngăn đoạn.
  const keepsBlank =
    plain && lines.some((line, at) => !blank(line) && !blank(lines[at + 1]));
  return {
    stem: name.replace(/\.[^.]*$/u, ""),
    blocks: lines.flatMap((line, at) => {
      const heading = plain ? null : /^(#{1,6})\s+(.*)$/u.exec(line);
      if (heading)
        return [{ level: heading[1]?.length ?? 0, text: heading[2] ?? "" }];
      if (blank(line) && (!keepsBlank || blank(lines[at - 1]))) return [];
      return [{ level: 0, text: line }];
    }),
  };
}

const digitsAsOne = (text: string) =>
  text.toLocaleLowerCase("vi").replace(/\d+/gu, "0");

function startsChapter(block: Block, split: FileImportSplit): boolean {
  switch (split.by) {
    case "heading":
      return block.level === split.level;
    case "chapter_line":
      return (
        LABEL.exec(block.text)?.[1] === "Chương" ||
        UNNUMBERED.test(block.text.trim())
      );
    case "line_prefix":
      return digitsAsOne(block.text).startsWith(
        digitsAsOne(split.prefix.trim()),
      );
    default:
      return false;
  }
}

function startsVolume(block: Block, split: FileImportSplit): boolean {
  return split.by === "heading"
    ? block.level > 0 && block.level < split.level
    : split.by === "chapter_line" && LABEL.exec(block.text)?.[1] === "Quyển";
}

function partsOf({ blocks }: SourceFile, split: FileImportSplit): Part[] {
  const parts: Part[] = [];
  for (const block of blocks) {
    const volume = startsVolume(block, split);
    if (volume || startsChapter(block, split))
      parts.push({ head: block, body: [], volume });
    else {
      if (parts.length === 0)
        parts.push({ head: null, body: [], volume: false });
      parts.at(-1)?.body.push(block);
    }
  }
  return parts;
}

// Số và tên ở dòng đầu Chương, theo nhãn «Chương N» hoặc chữ đầu dòng tác giả gõ.
function headOf(
  text: string,
  split: FileImportSplit,
): { readonly number: string | null; readonly title: string } {
  const label = LABEL.exec(text);
  if (label) return { number: label[2] ?? null, title: label[3] ?? "" };
  if (split.by !== "line_prefix") return { number: null, title: text };
  const digits = /\d+/u.exec(text.slice(0, split.prefix.trim().length + 1));
  const end = digits
    ? digits.index + digits[0].length
    : split.prefix.trim().length;
  return {
    number: digits?.[0] ?? null,
    title: text.slice(end).replace(/^[\s:.–-]+/u, ""),
  };
}

// Bỏ đoạn trống ở hai đầu Chương, như lõi.
function trimmed(texts: readonly string[]): string[] {
  const first = texts.findIndex((text) => text.trim() !== "");
  const last = texts.findLastIndex((text) => text.trim() !== "");
  return first < 0 ? [] : texts.slice(first, last + 1);
}

const chapterCount = (parts: readonly Part[]) =>
  parts.filter(({ head, volume }) => head !== null && !volume).length;

// Mỗi tệp một cách tách của riêng nó: nhiều tệp thì tệp nào chỉ có một Chương sẽ vào trọn.
function splitFiles(files: readonly SourceFile[], split: FileImportSplit) {
  const batch = files.length > 1;
  const numbersIn = (stem: string) => (stem.match(/\d+/gu) ?? []).map(Number);
  const bare = (stem: string) =>
    LABEL.exec(stem)?.[3] ?? stem.replace(/^\d+\s*[-.]\s*/u, "");
  // Dấu của tệp do Lilikan xuất: `KS-` là Chương không số, `LT-` là Chương ở Lưu trữ.
  const mark = (stem: string) => /^(KS|LT)-/u.exec(stem)?.[1] ?? null;
  const unmarked = (stem: string) => stem.replace(/^(?:KS|LT)-/u, "");
  const place = (name: string) => {
    const stem = unmarked(name);
    if (mark(name) === "LT") return 4;
    return numbersIn(stem).length > 0 && mark(name) === null
      ? 1
      : OPENING.test(stem)
        ? 0
        : UNNUMBERED.test(stem)
          ? 3
          : 2;
  };
  const order = files
    .map((_, index) => index)
    .toSorted((a, b) => {
      const [left, right] = [files[a]?.stem ?? "", files[b]?.stem ?? ""];
      return (
        place(left) - place(right) ||
        (numbersIn(left)[0] ?? 0) - (numbersIn(right)[0] ?? 0) ||
        unmarked(left).localeCompare(unmarked(right), "vi")
      );
    });
  // Chương không số mà tên tệp không nói vị trí, trong lượt có tệp mang số (ca 3e).
  const followsNumbers = files.some(
    ({ stem }) => mark(stem) === null && numbersIn(stem).length > 0,
  );
  const many = files.map(
    (file) => !batch || chapterCount(partsOf(file, split)) >= 2,
  );
  const numbered = files.some(({ stem }) => numbersIn(stem).length > 0);
  const volumes: (string | null)[] = [];
  const chapters: (Omit<SplitPart, "excerpt" | "title_exists"> & {
    texts: string[];
  })[] = [];
  for (const index of order) {
    const file = files[index];
    if (!file) continue;
    const { stem } = file;
    const whole = split.by === "whole" || !many[index];
    const found = whole ? [] : partsOf(file, split);
    // Không có dấu hiệu Chương thì cả tệp là một Chương, trừ khi tác giả tự gõ chữ đầu dòng.
    const single = chapterCount(found) === 0 && split.by !== "line_prefix";
    if (batch && many.every(Boolean) && split.by !== "whole")
      volumes.push(stem);
    // Đề mục mở đầu tệp là tên của Chương duy nhất đó.
    const opening = batch && file.blocks[0]?.level ? file.blocks[0] : null;
    const parts: readonly Part[] = single
      ? [
          {
            head: opening,
            body: file.blocks.slice(opening ? 1 : 0),
            volume: false,
          },
        ]
      : chapterCount(found) === 0
        ? []
        : found;
    for (const { head, body, volume } of parts) {
      const { number, title } = headOf(head?.text ?? "", split);
      if (volume) volumes.push(title || null);
      const front = volume || (head === null && !single);
      const texts = trimmed(body.map(({ text }) => text));
      if (front && texts.length === 0) continue;
      const named = head === null && batch && single;
      const own = named ? bare(unmarked(stem)) : front ? "" : title;
      const unnumbered =
        mark(stem) === "KS" ||
        (batch && single
          ? numbered && UNNUMBERED.test(bare(stem))
          : !front && UNNUMBERED.test(head?.text.trim() ?? ""));
      chapters.push({
        file: index,
        volume: volumes.length > 0 ? volumes.length - 1 : null,
        title: own || null,
        kind: front ? "draft" : unnumbered ? "unnumbered" : "main",
        source_number: front ? null : number,
        words: texts.reduce((sum, text) => sum + countWords(text), 0),
        selected: mark(stem) !== "LT",
        unplaced:
          followsNumbers &&
          unnumbered &&
          mark(stem) === "KS" &&
          place(stem) === 2,
        lines: [],
        texts,
      });
    }
  }
  return { volumes, chapters };
}

// Dòng đầu có chữ, cắt như `first_written_line` của lõi.
const writtenLine = (text: string) =>
  Array.from(text.split("\n").find((line) => line.trim() !== "") ?? "")
    .slice(0, 80)
    .join("");

const spanOf = (text: string | null) =>
  (text ?? "").split("-").map(Number) as [number, number?];

function numbersOf(chapters: readonly FileImportChapter[]) {
  const found: FileImportNumbers[] = [];
  let previous = 0;
  let seen = new Set<number>();
  chapters.forEach(({ volume, source_number }, index) => {
    if (source_number === null) return;
    const [first, last = first] = spanOf(source_number);
    let current = found.at(-1);
    if (current?.volume !== volume || !current) {
      current = { volume, first, last, repeated: [], jumps: [] };
      found.push(current);
      seen = new Set();
    } else {
      current.first = Math.min(current.first, first);
      current.last = Math.max(current.last, last);
      const jump: FileImportJump = {
        chapter: index,
        from: previous,
        to: first,
      };
      if (seen.has(first)) {
        current.repeated.push(index);
        return;
      }
      if (first !== previous + 1) current.jumps.push(jump);
    }
    for (let at = first; at <= last; at += 1) seen.add(at);
    previous = last;
  });
  return found;
}

function optionsOf(files: readonly SourceFile[]): FileImportPreview["options"] {
  const levels = [
    ...new Set(files.flatMap(({ blocks }) => blocks.map(({ level }) => level))),
  ]
    .filter((level) => level > 0)
    .toSorted();
  const choices: FileImportSplit[] = [
    ...levels.map((level) => ({ by: "heading" as const, level })),
    { by: "chapter_line" },
  ];
  const count = (split: FileImportSplit) =>
    splitFiles(files, split).chapters.filter(({ kind }) => kind !== "draft")
      .length;
  return [
    ...choices
      .filter((split) =>
        files.some((file) => chapterCount(partsOf(file, split)) > 0),
      )
      .map((split) => ({ split, chapters: count(split) })),
    { split: { by: "whole" }, chapters: files.length },
  ];
}

function suggested(files: readonly SourceFile[]): FileImportSplit {
  const blocks = files.flatMap((file) => file.blocks);
  const titles = (level: number) =>
    blocks.filter((block) => block.level === level).map(({ text }) => text);
  const volumes = titles(1).some((text) => LABEL.exec(text)?.[1] === "Quyển");
  if (volumes && titles(2).length > 0) return { by: "heading", level: 2 };
  const enough = (split: FileImportSplit) =>
    files.some((file) => chapterCount(partsOf(file, split)) >= 2);
  const heading: FileImportSplit = { by: "heading", level: 1 };
  if (enough(heading)) return heading;
  return enough({ by: "chapter_line" })
    ? { by: "chapter_line" }
    : { by: "whole" };
}

function quoteStyle(text: string): FileImportPreview["quote_style"] {
  const straight = text.split('"').length - 1;
  const curly = text.split(/[“”]/u).length - 1;
  return straight === curly ? null : straight > curly ? "straight" : "curly";
}

interface Host {
  // Các tệp đang có trên máy giả; đọc lại ở mỗi lượt để bộ thử sửa được tệp giữa chừng.
  readonly files: () => SampleManuscripts;
  // Hộp chọn: các đường dẫn, hoặc `null` khi tác giả hủy.
  readonly pick: () => Promise<readonly string[] | null>;
  // Chương của Truyện đích: tên, số, và chữ của bài, mỗi đoạn một dòng.
  readonly chaptersIn: (storyId: string) => readonly {
    readonly title: string;
    readonly chapter_no: number | null;
    readonly text: string;
  }[];
  readonly fail: (
    code: "conflict.stale" | "input.invalid" | "io.unreadable",
    detail?: string,
    fields?: FieldError[],
  ) => never;
}

export function sampleManuscripts({ files, pick, chaptersIn, fail }: Host) {
  function load(paths: readonly string[]) {
    const all = files();
    return paths.map((path, index) => {
      const text = all[path];
      if (text === undefined || text.includes("\0"))
        fail("io.unreadable", JSON.stringify({ reason: "wrong_format" }), [
          { field: `files:${index}`, reason_key: "invalid" },
        ]);
      return { path, text, file: readFile(path, text) };
    });
  }

  function build(
    paths: readonly string[],
    asked: FileImportSplit | null,
    drop: boolean | null,
  ) {
    const sources = load(paths);
    const read = sources.map(({ file }) => file);
    const split = asked ?? suggested(read);
    if (split.by === "line_prefix" && split.prefix.trim() === "")
      fail("input.invalid");
    const { volumes, chapters } = splitFiles(read, split);
    const blankCount = (texts: readonly string[]) =>
      texts.filter((text) => text.trim() === "").length;
    const blanks = chapters.reduce(
      (sum, { texts }) => sum + blankCount(texts),
      0,
    );
    const gaps = chapters.reduce(
      (sum, { texts }) =>
        sum + Math.max(0, texts.length - blankCount(texts) - 1),
      0,
    );
    // Hơn nửa số chỗ ngăn đoạn có dòng trống thì đó là kiểu trình bày, không phải khoảng nghỉ.
    const suggestDrop = blanks * 2 > gaps;
    const dropped = drop ?? suggestDrop;
    return {
      sources,
      split,
      volumes,
      has_blank_paragraphs: blanks > 0,
      suggest_drop_blank: suggestDrop,
      drop_blank_paragraphs: dropped,
      options: optionsOf(read),
      quote_style: quoteStyle(sources.map(({ text }) => text).join("\n")),
      chapters: chapters.map(({ texts: own, ...chapter }) => ({
        ...chapter,
        lines: own.filter((text) => !dropped || text.trim() !== ""),
      })),
    };
  }

  // Lỗi của các tệp vừa chọn ở hộp đi kèm đường dẫn của chúng, như adapter.
  async function preview(
    req: VaultFileImportPreviewReq,
  ): Promise<VaultFileImportPreviewRes> {
    if (req.paths !== null) return ready(req, req.paths);
    const paths = await pick();
    if (paths === null) return { status: "cancelled" };
    try {
      return ready(req, paths);
    } catch (error) {
      if (!isSampleError(error)) throw error;
      return { status: "refused", paths: [...paths], error };
    }
  }

  function ready(
    req: VaultFileImportPreviewReq,
    paths: readonly string[],
  ): VaultFileImportPreviewRes {
    const { sources, chapters, volumes, ...read } = build(
      paths,
      req.split,
      req.drop_blank_paragraphs,
    );
    const { destination } = req;
    const existing =
      destination === null || destination.kind === "new_story"
        ? []
        : chaptersIn(destination.story_id);
    // Cùng tên, hoặc cả hai chưa đặt tên mà cùng số và cùng dòng đầu.
    const known = ({ title, source_number, excerpt }: FileImportChapter) =>
      existing.some((old) =>
        title === null
          ? old.title === "" &&
            old.chapter_no !== null &&
            String(old.chapter_no) === source_number &&
            writtenLine(old.text) !== "" &&
            writtenLine(old.text) === writtenLine(excerpt)
          : old.title.toLocaleLowerCase("vi") === title.toLocaleLowerCase("vi"),
      );
    const takes =
      destination === null ||
      destination.kind === "new_story" ||
      destination.kind === "new_volume";
    const shown = chapters.map(({ lines, ...chapter }) => {
      const excerpt = Array.from(lines.join("\n"))
        .slice(0, EXCERPT_CHARS)
        .join("");
      const read = { ...chapter, excerpt, title_exists: false };
      return { ...read, title_exists: read.kind !== "draft" && known(read) };
    });
    return {
      status: "ready",
      ...read,
      files: sources.map(({ path, text }) => ({ path, sha256: hashOf(text) })),
      volumes,
      volumes_dropped: volumes.length > 0 && (req.skip_volumes || !takes),
      chapters: shown,
      numbers: numbersOf(shown),
      losses: [],
    };
  }

  // Các mục sẽ ghi, sau khi áp phần tác giả chỉnh.
  function prepare(req: VaultFileImportReq): {
    readonly volumes: readonly string[];
    readonly items: readonly SampleImportItem[];
    readonly stem: string;
  } {
    const { split, drop_blank_paragraphs, destination } = req;
    const read = build(
      req.files.map(({ path }) => path),
      split,
      drop_blank_paragraphs,
    );
    if (
      read.sources.some(
        ({ text }, index) => hashOf(text) !== req.files[index]?.sha256,
      )
    )
      fail("conflict.stale");
    const keeps =
      !req.skip_volumes &&
      (destination.kind === "new_story" || destination.kind === "new_volume");
    const order =
      req.order.length > 0 ? req.order : read.chapters.map((_, at) => at);
    const items: (SampleImportItem & { lines: string[] })[] = [];
    for (const index of order) {
      const chapter = read.chapters[index] ?? fail("input.invalid");
      const edit = req.edits.find((item) => item.chapter === index);
      if (!(edit?.selected ?? chapter.selected)) continue;
      if (edit?.merge_into_previous) {
        const previous = items.at(-1) ?? fail("input.invalid");
        previous.lines.push(chapter.title ?? "", ...chapter.lines);
        continue;
      }
      items.push({
        volume: keeps ? chapter.volume : null,
        title: edit?.title ?? chapter.title ?? "",
        kind: edit?.kind ?? chapter.kind,
        lines: [...chapter.lines],
      });
    }
    if (items.length === 0) fail("input.invalid");
    return {
      volumes: keeps
        ? read.volumes.map(
            (title, index) => req.volume_titles[index] ?? title ?? "",
          )
        : [],
      items,
      stem: read.sources.length === 1 ? (read.sources[0]?.file.stem ?? "") : "",
    };
  }

  return { preview, prepare };
}

// Lỗi của việc nền khi lượt ghi bị từ chối.
export const isSampleError = (reason: unknown): reason is AppError =>
  typeof reason === "object" && reason !== null && "code" in reason;
