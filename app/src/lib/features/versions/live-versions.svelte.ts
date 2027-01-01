// Phiên bản của các Doc đang mở trong Soạn thảo (phiếu P-E25): danh sách theo từng Doc, các lượt ghi qua
// `VersionWriter`, và lời báo sau mỗi lượt. Soạn thảo giữ một bản; cột, cửa sổ lớn và khung mốc cùng đọc.
import { getContext, setContext } from "svelte";
import { SvelteMap, SvelteSet } from "svelte/reactivity";
import type { WritingCommands } from "../../bridge/commands";
import { t } from "../../i18n/translate";
import { dismissToast, showToast, type ToastRequest } from "../../shell/toast";
import type { AppError } from "../../types/gen/AppError";
import type { CheckpointInfo } from "../../types/gen/CheckpointInfo";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { DocVersionInfo } from "../../types/gen/DocVersionInfo";
import type { RevisionInfo } from "../../types/gen/RevisionInfo";
import type { VerListRes } from "../../types/gen/VerListRes";
import { TIMED_OUT, toAppError, withDeadline } from "../../workspace/autosave";
import { markNames, versionLabel, versionName, versionNumber } from "./labels";
import { contentWords } from "./content-words";
import type { OpenedRow } from "./return-focus";
import { sessionMarks, versionOf, workingVersionId } from "./version-book";
import {
  VersionWriter,
  type VersionAction,
  type VersionWriteHost,
  type VersionWriteResult,
} from "./version-writer";

// Một mốc, hoặc hai mốc theo thứ tự trước → sau, để mở ở khung chỉ đọc.
export interface MarkFrame {
  readonly revisionId: string;
  readonly compareWith: string | null;
  readonly name: string;
  // Tên tác giả gõ cho phiên bản, đã có ở cuối `name`.
  readonly note?: string;
  // Hàng đã mở khung: đóng khung thì focus về đó.
  readonly opener: OpenedRow;
}

export interface LiveVersionsHost {
  readonly commands: WritingCommands;
  readonly readOnly: () => boolean;
  // Khung đang giữ quyền sửa của Doc này; `null` khi khung khác giữ.
  readonly pane: (
    target: DocTarget,
  ) => Pick<
    VersionWriteHost,
    "shownVersionId" | "caret" | "endSession" | "reopen"
  > | null;
  // Giữ mọi thao tác đổi quyền sửa tới khi `run` xong.
  readonly exclusive: <T>(run: () => Promise<T>) => Promise<T>;
  // Lưu phần đang sửa của Doc nếu có khung đang sửa nó; lỗi thì ném.
  readonly save: (target: DocTarget) => Promise<void>;
  readonly openFrame: (target: DocTarget, frame: MarkFrame) => void;
}

export interface WriteFailure {
  readonly error: AppError;
  // `null`: tác giả làm lại từ đầu.
  readonly retry: (() => void) | null;
}

const keyOf = ({ context_id, doc_id }: DocTarget) =>
  JSON.stringify([context_id, doc_id]);

export class LiveVersions {
  readonly #host: LiveVersionsHost;
  readonly #lists = new SvelteMap<string, VerListRes>();
  readonly #errors = new SvelteMap<string, AppError>();
  // Lượt đọc hay ghi sau cùng của từng Doc; kết quả của lượt cũ thì bỏ.
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Chỉ để so lượt, không vẽ theo.
  readonly #seq = new Map<string, number>();
  // Phiên bản và mốc đã biết là không còn.
  readonly gone = new SvelteSet<string>();
  // Các phiên bản đang mở dòng «Các mốc». Nằm ở đây vì cột bị gỡ khi thu lại trong lúc so sánh.
  readonly expanded = new SvelteSet<string>();
  // Số tiếng của các mốc đã đọc. Mốc bất biến nên đọc một lần.
  readonly words = new SvelteMap<string, number>();
  writing = $state(false);
  // Tăng sau mỗi lượt ghi xong.
  writes = $state(0);
  failure = $state.raw<WriteFailure | null>(null);
  #undoable: ToastRequest | undefined;
  #left = false;

  constructor(host: LiveVersionsHost) {
    this.#host = host;
  }

  get readOnly(): boolean {
    return this.#host.readOnly();
  }

  listOf(target: DocTarget): VerListRes | undefined {
    return this.#lists.get(keyOf(target));
  }

  errorOf(target: DocTarget): AppError | undefined {
    return this.#errors.get(keyOf(target));
  }

  canWrite(target: DocTarget): boolean {
    return !this.readOnly && this.#host.pane(target) !== null;
  }

  // Bản mà lượt ghi kế tiếp sẽ chép hay ghi vào: bản đang hiện ở khung, vì `VersionWriter` dời chỗ viết về đó trước.
  writesTo(target: DocTarget): DocVersionInfo | undefined {
    const list = this.listOf(target);
    const shown = this.#host.pane(target)?.shownVersionId();
    return list && versionOf(list, shown ?? workingVersionId(list) ?? "");
  }

  async load(target: DocTarget): Promise<VerListRes | null> {
    const key = keyOf(target);
    const seq = this.#next(key);
    try {
      const list = await withDeadline(this.#host.commands.verList(target));
      if (list === TIMED_OUT) throw new Error("ver_list timed out");
      if (this.#seq.get(key) === seq) this.#keep(key, list);
      return list;
    } catch (reason) {
      if (this.#seq.get(key) === seq) this.#errors.set(key, toAppError(reason));
      return null;
    }
  }

  // Nút Hoàn tác chỉ đúng khi khung của Doc đó còn giữ quyền sửa.
  dropUndo(): void {
    if (this.#undoable) dismissToast(this.#undoable);
    this.#undoable = undefined;
  }

  // Rời Soạn thảo: lượt đang ghi vẫn chạy nốt, lỗi của nó báo bằng thông báo ngắn vì không còn chỗ khác.
  leave(): void {
    this.#left = true;
    this.dropUndo();
  }

  async write(target: DocTarget, action: VersionAction): Promise<boolean> {
    return this.#write(target, action, false);
  }

  async #write(
    target: DocTarget,
    action: VersionAction,
    undoing: boolean,
  ): Promise<boolean> {
    if (this.writing || !this.canWrite(target)) return false;
    const pane = this.#host.pane(target);
    if (!pane) return false;
    const before = this.listOf(target);
    const writer = new VersionWriter({
      commands: this.#host.commands,
      target: { context_id: target.context_id, doc_id: target.doc_id },
      ...pane,
    });
    return this.#settle(target, action, undoing, before, () =>
      writer.run(action),
    );
  }

  async #settle(
    target: DocTarget,
    action: VersionAction,
    undoing: boolean,
    before: VerListRes | undefined,
    run: () => Promise<VersionWriteResult>,
  ): Promise<boolean> {
    if (this.writing) return false;
    this.writing = true;
    this.failure = null;
    this.dropUndo();
    const key = keyOf(target);
    this.#next(key);
    let result: VersionWriteResult;
    try {
      result = await this.#host.exclusive(run);
    } finally {
      this.writing = false;
      this.writes += 1;
    }
    if (result.status === "done") {
      this.#next(key);
      const list = result.list ?? (await this.load(target));
      if (list) {
        this.#keep(key, list);
        this.#report(target, action, undoing, before, list, result.undo);
      }
      return true;
    }
    if (result.status === "unsaved") return false;
    const { error, retry } = result;
    if (error.code.startsWith("notfound.") && action.kind !== "create") {
      const missing =
        action.kind === "restore" ? action.revisionId : action.versionId;
      if (missing !== null) this.gone.add(missing);
    }
    void this.load(target);
    if (this.#left) {
      showToast({ message: t(`loi.${error.code}`) });
      return false;
    }
    this.failure = {
      error,
      retry: () =>
        void (retry
          ? this.#settle(target, action, undoing, before, retry)
          : this.#write(target, action, undoing)),
    };
    return false;
  }

  #report(
    target: DocTarget,
    action: VersionAction,
    undoing: boolean,
    before: VerListRes | undefined,
    list: VerListRes,
    undo: VersionAction | null,
  ): void {
    const main = versionOf(list, list.main_version_id);
    const working = versionOf(list, workingVersionId(list) ?? "");
    if (!main || !working) return;
    const say = (key: string, version: DocVersionInfo) =>
      t(key, { version: versionNumber(version), main: versionNumber(main) });
    const onundo =
      undo && !undoing && !this.#left
        ? () => void this.#write(target, undo, true)
        : undefined;
    // Trước lượt ghi, chỗ viết ở bản khác bản chính: Hoàn tác đưa cả hai về bản chính (09).
    const apart = (book: VerListRes | undefined) =>
      book !== undefined && workingVersionId(book) !== book.main_version_id;
    let message: string;
    if (action.kind === "create")
      message = say("versions.create.done", working);
    else if (action.kind === "restore")
      message = undoing
        ? t("versions.restore.back")
        : say("versions.restore.done", working);
    else if (undoing)
      message = say(
        action.versionId === null
          ? "versions.main.auto"
          : this.#wroteElsewhere
            ? "versions.main.now"
            : "versions.main.back",
        main,
      );
    // Bản được chọn là do lõi tính, nên nói cả bản chính lẫn bản đang viết.
    else if (action.versionId === null)
      message = say("versions.main.now", working);
    else message = say("versions.main.done", main);
    if (!undoing) this.#wroteElsewhere = apart(before);
    const toast = showToast({ message, ...(onundo && { onundo }) });
    if (onundo) this.#undoable = toast;
  }

  // Lượt đặt bản chính gần nhất chạy khi tác giả đang viết bản khác bản chính.
  #wroteElsewhere = false;

  async openVersion(target: DocTarget, versionId: string): Promise<void> {
    const list = await this.#fresh(target);
    const version = list && this.#reach(list, versionId);
    if (version)
      this.#host.openFrame(target, {
        revisionId: version.tip_revision_id,
        compareWith: null,
        name: versionName(version),
        note: versionLabel(version),
        opener: { versionId, command: "open" },
      });
  }

  // Bản số nhỏ luôn đứng trước: đổi chỗ hai bản thì Thêm và Bớt đảo nghĩa.
  async compare(target: DocTarget, versionId: string): Promise<void> {
    const list = await this.#fresh(target);
    const row = list && this.#reach(list, versionId);
    const working = list && versionOf(list, workingVersionId(list) ?? "");
    if (!row || !working) return;
    const [before, after] =
      row.version_no < working.version_no ? [row, working] : [working, row];
    this.#host.openFrame(target, {
      revisionId: before.tip_revision_id,
      compareWith: after.tip_revision_id,
      name: t("versions.compare.pair", {
        before: versionNumber(before),
        after: versionNumber(after),
      }),
      opener: { versionId, command: "compare" },
    });
  }

  openMark(target: DocTarget, mark: CheckpointInfo): void {
    const list = this.listOf(target);
    const version = list && versionOf(list, mark.version_id);
    if (version)
      this.#host.openFrame(target, {
        revisionId: mark.revision_id,
        compareWith: null,
        name:
          markNames(version, sessionMarks(list, mark.version_id)).get(
            mark.checkpoint_id,
          ) ?? versionNumber(version),
        opener: { versionId: mark.version_id, command: mark.checkpoint_id },
      });
  }

  openRevision(
    target: DocTarget,
    mark: RevisionInfo,
    name: string,
    command: string,
  ): void {
    this.#host.openFrame(target, {
      revisionId: mark.revision_id,
      compareWith: null,
      name,
      opener: { versionId: mark.version_id, command },
    });
  }

  // Lỗi thì ném. Mốc vừa bị dọn thì đọc lại danh sách để hàng của nó biến mất.
  async countWords(target: DocTarget, revisionId: string): Promise<void> {
    try {
      const res = await withDeadline(
        this.#host.commands.verRevisionGet({
          context_id: target.context_id,
          doc_id: target.doc_id,
          revision_id: revisionId,
        }),
      );
      if (res === TIMED_OUT) throw new Error("ver_revision_get timed out");
      this.words.set(revisionId, contentWords(res.content));
    } catch (reason) {
      if (toAppError(reason).code === "notfound.object") {
        this.gone.add(revisionId);
        void this.load(target);
      }
      throw reason;
    }
  }

  #reach(list: VerListRes, versionId: string): DocVersionInfo | undefined {
    const version = versionOf(list, versionId);
    if (!version) this.gone.add(versionId);
    return version;
  }

  // Phần vừa gõ phải có trong bản mở ra. Lưu lỗi thì khung đã báo, chưa mở gì.
  async #fresh(target: DocTarget): Promise<VerListRes | null> {
    try {
      await this.#host.save(target);
    } catch {
      return null;
    }
    return this.load(target);
  }

  #next(key: string): number {
    const seq = (this.#seq.get(key) ?? 0) + 1;
    this.#seq.set(key, seq);
    return seq;
  }

  #keep(key: string, list: VerListRes): void {
    this.#lists.set(key, list);
    this.#errors.delete(key);
  }
}

const LIVE_VERSIONS = Symbol("live-versions");

export const provideLiveVersions = (book: LiveVersions) =>
  setContext(LIVE_VERSIONS, book);

export function liveVersions(): LiveVersions {
  const book = getContext<LiveVersions | undefined>(LIVE_VERSIONS);
  if (book === undefined)
    throw new Error("liveVersions() needs provideLiveVersions() in a parent.");
  return book;
}
