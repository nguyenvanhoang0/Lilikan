// Nơi «Trở lại vùng viết» dẫn về (phiếu P-E81): tài liệu tác giả sửa hoặc mở bằng Viết tiếp gần nhất trong lần mở app,
// tách khỏi tài liệu mở sau cùng. Chưa có, hoặc tài liệu đó không còn, thì về tài liệu đang mở gần nhất; không còn tài
// liệu nào thì trống.
import { SvelteMap } from "svelte/reactivity";
import type { WritingCommands } from "../lib/bridge/commands";
import { draftStandIn } from "../lib/features/library/draft-text";
import { asAppError } from "../lib/features/settings/backup-text";
import {
  findFrame,
  findMain,
  type Frame,
  type Workspace,
} from "../lib/features/studio-tabs/tabs";
import { t } from "../lib/i18n/translate";
import type { DocId } from "../lib/types/gen/DocId";
import type { DocTarget } from "../lib/types/gen/DocTarget";

export interface DocName {
  // «Chương 80 · Màu mắt», như nhãn khung.
  readonly full: string;
  // «Chương 80» khi Chương có số.
  readonly short: string;
}

const keyOf = (doc: DocTarget) => JSON.stringify([doc.context_id, doc.doc_id]);
export const sameDoc = (a: DocTarget, b: DocTarget) => keyOf(a) === keyOf(b);

// Khung mốc chỉ hiện nội dung cũ nên không phải nơi viết.
const docsIn = (space: Workspace | null): DocTarget[] =>
  (space?.tabs ?? [])
    .flatMap(({ frames }) => frames)
    .filter(({ snapshot }) => !snapshot)
    .flatMap(docOf);

// Khung mốc cũ của Tìm kiếm cũng chỉ đọc: bài của nó chưa phải đang mở để viết (phiếu P-F39, hàng 1b).
export const showsCurrent = ({ snapshot, oldRevision }: Frame) =>
  !snapshot && oldRevision === undefined;

function docOf({ contextId, docId }: Frame): DocTarget[] {
  return contextId === undefined
    ? []
    : [{ context_id: contextId, doc_id: docId as DocId }];
}

// Bài đang viết: bài ở khung giữ quyền sửa, khung Chính hay khung phụ; `null` là chưa khung nào sửa được. Chỉ hỏi ở
// đây: địa chỉ và khung Chính không nói bài nào đang viết (phiếu P-F89).
export function editedDoc(space: Workspace | null): DocTarget | null {
  const id = space?.editFrameId ?? null;
  const frame = space && id !== null && findFrame(space, id)?.frame;
  return (frame && docOf(frame)[0]) || null;
}

const frameCount = (space: Workspace | null) =>
  (space?.tabs ?? []).reduce((count, { frames }) => count + frames.length, 0);

export class WritingPlace {
  readonly #commands: Pick<
    WritingCommands,
    "libDocPlaceGet" | "libChapterList"
  >;
  readonly #space: () => Workspace | null;
  #written = $state.raw<DocTarget | null>(null);
  // Các tài liệu đã mở, gần nhất trước.
  #visited = $state.raw<readonly DocTarget[]>([]);
  // Tài liệu mà lượt hỏi sau cùng báo không còn. Hỏi lại từ đầu mỗi lượt, nên khôi phục xong thì lại dùng được.
  #gone = $state.raw<readonly string[]>([]);
  readonly #names = new SvelteMap<string, DocName>();
  #checks = 0;

  constructor(
    commands: Pick<WritingCommands, "libDocPlaceGet" | "libChapterList">,
    space: () => Workspace | null,
  ) {
    this.#commands = commands;
    this.#space = space;
  }

  readonly #candidates = $derived.by<readonly DocTarget[]>(() => {
    const open = docsIn(this.#space());
    const isOpen = (doc: DocTarget) => open.some((item) => sameDoc(item, doc));
    return [
      ...(this.#written ? [this.#written] : []),
      ...this.#visited.filter(isOpen),
      ...open,
    ];
  });

  readonly target = $derived(
    this.#candidates.find((doc) => !this.#gone.includes(keyOf(doc))) ?? null,
  );

  // Địa chỉ để mở. Khung đang sửa giữ đúng tài liệu đó thì đi bằng địa chỉ của bản chính: Soạn thảo tới khung đang
  // sửa mà không đổi bản chính (P-B95).
  readonly address = $derived.by<DocTarget | null>(() => {
    const { target } = this;
    const space = this.#space();
    const editing = editedDoc(space);
    if (!target || !space || !editing) return target;
    const main = findMain(space)?.frame;
    return (sameDoc(editing, target) && main && docOf(main)[0]) || target;
  });

  readonly name = $derived(
    this.target ? (this.#names.get(keyOf(this.target)) ?? null) : null,
  );

  visit(doc: DocTarget): void {
    this.#visited = [
      doc,
      ...this.#visited.filter((item) => !sameDoc(item, doc)),
    ];
  }

  // Có lượt lưu bền tạo revision mới, cùng điều kiện với điểm Viết tiếp; hoặc vừa mở bằng Viết tiếp, kể cả khi chưa gõ.
  write(doc: DocTarget): void {
    if (!this.#written || !sameDoc(this.#written, doc)) this.#written = doc;
  }

  // Nơi đang viết của lần mở app này, kể cả khi bài khác vừa thay nó khỏi khung.
  get written(): DocTarget | null {
    return this.#written;
  }

  // Bài đang mở ở một khung hiện nội dung hiện hành.
  isOpen(doc: DocTarget): boolean {
    return (this.#space()?.tabs ?? [])
      .flatMap(({ frames }) => frames)
      .filter(showsCurrent)
      .flatMap(docOf)
      .some((open) => sameDoc(open, doc));
  }

  // Tác giả đóng khung hay tab thì số khung giảm; tài liệu bị thay khỏi khung thì số khung giữ nguyên và vẫn được nhớ.
  spaceChanged(before: Workspace | null, after: Workspace): void {
    const written = this.#written;
    if (!written || frameCount(after) >= frameCount(before)) return;
    const isWritten = (doc: DocTarget) => sameDoc(doc, written);
    if (docsIn(before).some(isWritten) && !docsIn(after).some(isWritten))
      this.#written = null;
  }

  // Tài liệu vừa dời sang ngữ cảnh khác.
  rehome(settled: (doc: DocTarget) => DocTarget): void {
    this.#visited = this.#visited.map(settled);
    if (this.#written) this.#written = settled(this.#written);
  }

  // Kho vừa mở lại: chỉ còn tài liệu của địa chỉ.
  reset(doc: DocTarget | null): void {
    this.#checks += 1;
    this.#written = null;
    this.#visited = doc ? [doc] : [];
    this.#gone = [];
    this.#names.clear();
  }

  // Hỏi lần lượt tới tài liệu đầu tiên còn dùng được, và đọc tên hiện hành của nó. Chỉ `notfound.*` là không còn; lỗi
  // khác thì giữ nguyên.
  async check(): Promise<void> {
    const check = ++this.#checks;
    const gone: string[] = [];
    for (const doc of this.#candidates) {
      const key = keyOf(doc);
      if (gone.includes(key)) continue;
      let name: DocName | null = null;
      try {
        name = await this.#read(doc);
      } catch (reason) {
        if (asAppError(reason).code.startsWith("notfound.")) {
          gone.push(key);
          continue;
        }
      }
      if (check !== this.#checks) return;
      if (name) this.#names.set(key, name);
      break;
    }
    if (check === this.#checks) this.#gone = gone;
  }

  async #read(doc: DocTarget): Promise<DocName> {
    const home = await this.#commands.libDocPlaceGet(doc);
    if (home.kind === "draft") {
      const name = home.title || draftStandIn("");
      return { full: name, short: name };
    }
    // Không đọc được danh sách thì chỉ thiếu số Chương.
    const list = await this.#commands
      .libChapterList({
        story_id: home.story_id,
        context_id: doc.context_id,
        scope: "story",
        volume_id: null,
      })
      .catch(() => null);
    const number = list?.chapters.find(
      ({ doc_id }) => doc_id === doc.doc_id,
    )?.chapter_no;
    const title = home.title || t("library.chapter.untitled");
    if (typeof number !== "number") return { full: title, short: title };
    const short = t("library.chapter.number", { number });
    return { full: `${short} · ${title}`, short };
  }
}
