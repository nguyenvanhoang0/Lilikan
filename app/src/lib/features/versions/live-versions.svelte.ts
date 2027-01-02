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
import { contentWords } from "./content-words";
import {
  dayMonth,
  markNames,
  versionLabel,
  versionName,
  versionNumber,
} from "./labels";
import type { PublishedVersion } from "./published";
import type { OpenedRow } from "./return-focus";
import {
  isUntouched,
  sessionMarks,
  versionOf,
  workingVersionId,
} from "./version-book";
import { newOpId } from "../../bridge/commands";
import {
  answered,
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
  readonly opener?: OpenedRow;
}

type WritePane = Pick<
  VersionWriteHost,
  "shownVersionId" | "caret" | "endSession" | "reopen"
>;

export interface LiveVersionsHost {
  readonly commands: WritingCommands;
  readonly readOnly: () => boolean;
  // Khung đang giữ quyền sửa của Doc này; `null` khi khung khác giữ.
  readonly pane: (target: DocTarget) => WritePane | null;
  // Khung đang hiện bản khác với bản đang viết, kể cả khi khung khác giữ quyền sửa.
  readonly behind: (target: DocTarget) => WritePane | null;
  // Giữ mọi thao tác đổi quyền sửa tới khi `run` xong.
  readonly exclusive: <T>(run: () => Promise<T>) => Promise<T>;
  // Lưu phần đang sửa của Doc nếu có khung đang sửa nó; lỗi thì ném.
  readonly save: (target: DocTarget) => Promise<void>;
  readonly openFrame: (target: DocTarget, frame: MarkFrame) => void;
  // Đưa con trỏ về bài đang viết.
  readonly focus: (target: DocTarget) => void;
}

export interface WriteFailure {
  readonly error: AppError;
  // `null`: tác giả làm lại từ đầu.
  readonly retry: (() => void) | null;
}

export interface CreateProblem {
  // Câu đã dịch.
  readonly message: string;
  // Gửi lại đúng lượt cũ, nên tên chưa đổi được.
  readonly resend: boolean;
}

export interface UnsavedName {
  readonly versionId: string;
  readonly name: string;
}

// Một lượt tạo phiên bản từ hộp: lỗi về hộp, hộp còn mở thì gửi lại được (phiếu P-F95, ca 1).
export interface VersionCreation {
  // `null` là đã có phiên bản mới, hộp đóng được. Chưa rõ lượt trước đã ghi chưa thì gọi lại là gửi đúng lượt đó.
  send(
    label: string | null,
    kept: string | null | undefined,
  ): Promise<CreateProblem | null>;
  // Hộp đã đóng hẳn: báo phiên bản vừa tạo; tên của bản giữ lại chưa đổi được thì sửa tiếp ở hàng của nó.
  closed(): void;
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
  // Tên gõ cho bản giữ lại mà lượt tạo chưa ghi được: hàng của bản đó mở sẵn ô đổi tên.
  unsavedName = $state.raw<UnsavedName>();
  #undoable: ToastRequest | undefined;
  // Phiên bản mà Hoàn tác đang chờ sẽ bỏ, và tên cũ của bản được chép.
  #created:
    | {
        readonly versionId: string;
        copied?: {
          readonly versionId: string;
          readonly label: string | null;
          renamed: boolean;
        };
      }
    | undefined;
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

  isBehind(target: DocTarget): boolean {
    return this.#host.behind(target) !== null;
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
    this.#created = undefined;
  }

  // Rời Soạn thảo: lượt đang ghi vẫn chạy nốt, lỗi của nó báo bằng thông báo ngắn vì không còn chỗ khác.
  leave(): void {
    this.#left = true;
    this.dropUndo();
  }

  // Tạo xong mới đặt tên cho bản được chép: lượt tạo lỗi thì không tên nào đổi.
  creation(
    target: DocTarget,
    source?: { readonly revisionId: string; readonly versionId: string },
  ): VersionCreation {
    const before = this.listOf(target);
    const copied = source
      ? before && versionOf(before, source.versionId)
      : this.writesTo(target);
    let retry: (() => Promise<VersionWriteResult>) | null = null;
    let made: { action: VersionAction; undo: VersionAction | null } | null =
      null;
    // Lượt đặt tên cho bản giữ lại, chạy sau khi đã có phiên bản mới.
    let naming: {
      readonly name: string;
      readonly run: (() => Promise<AppError | null>) | null;
      readonly error: AppError | null;
    } | null = null;
    const failed = (message: string, resend: boolean): CreateProblem => {
      if (this.#left) showToast({ message });
      return { message, resend };
    };
    return {
      send: async (label, kept) => {
        const action: VersionAction = {
          kind: "create",
          label,
          ...(source && { sourceRevisionId: source.revisionId }),
        };
        const create = retry ?? this.#runner(target, action);
        const result = create && (await this.#attempt(target, create));
        if (!result) return failed(t("versions.mark.cannot_write"), false);
        if (result.status === "unsaved")
          return failed(t("versions.create.unsaved"), false);
        if (result.status === "failed") {
          retry = result.retry;
          void this.load(target);
          return failed(t(`loi.${result.error.code}`), retry !== null);
        }
        await this.#settled(target, result);
        made = { action, undo: result.undo };
        if (kept === undefined || !copied) return null;
        const run = this.#renamer(target, copied.version_id, kept);
        naming = { name: kept ?? "", run, error: run && (await run()) };
        return null;
      },
      closed: () => {
        const list = this.listOf(target);
        if (!made || !list) return;
        const unsaved = naming !== null && (!naming.run || naming.error);
        if (!this.#left && !unsaved) this.#host.focus(target);
        this.#report(target, made.action, false, before, list, made.undo);
        if (!naming || !copied) return;
        const { version_id: versionId, label } = copied;
        // Hoàn tác phải trả cả tên cũ của bản được chép.
        if (this.#created)
          this.#created.copied = { versionId, label, renamed: !unsaved };
        if (!unsaved) return;
        // Phiên bản đã có rồi: phần còn lại là một lượt đổi tên ở hàng (phiếu P-F95, ca 1d).
        this.unsavedName = { versionId, name: naming.name };
        if (naming.run && naming.error)
          this.#renameFailed(target, versionId, naming.error, naming.run);
      },
    };
  }

  // Tên không nằm trong chữ của bài nên không cần khép phiên viết.
  async rename(
    target: DocTarget,
    versionId: string,
    label: string | null,
  ): Promise<boolean> {
    const run = this.#renamer(target, versionId, label);
    return run !== null && this.#sendName(target, versionId, run);
  }

  async #sendName(
    target: DocTarget,
    versionId: string,
    run: () => Promise<AppError | null>,
  ): Promise<boolean> {
    this.failure = null;
    const error = await run();
    if (error) {
      this.#renameFailed(target, versionId, error, run);
      return false;
    }
    // Tên gõ ở hộp Tạo phiên bản, tới đây mới ghi được.
    if (this.unsavedName?.versionId === versionId) {
      this.unsavedName = undefined;
      const copied = this.#created?.copied;
      if (copied?.versionId === versionId) copied.renamed = true;
    }
    return true;
  }

  #renameFailed(
    target: DocTarget,
    versionId: string,
    error: AppError,
    run: () => Promise<AppError | null>,
  ): void {
    if (this.#left) showToast({ message: t(`loi.${error.code}`) });
    else
      this.failure = {
        error,
        retry: () => void this.#sendName(target, versionId, run),
      };
  }

  // Trả hàm gửi, gọi lại thì gửi đúng yêu cầu đó; `null` khi chưa ghi được.
  #renamer(
    target: DocTarget,
    versionId: string,
    label: string | null,
  ): (() => Promise<AppError | null>) | null {
    const list = this.listOf(target);
    const version = list && versionOf(list, versionId);
    if (this.readOnly || !version) return null;
    const req = {
      op_id: newOpId(),
      context_id: target.context_id,
      doc_id: target.doc_id,
      version_id: versionId,
      expected_label: version.label,
      label,
    };
    return async () => {
      try {
        await answered(this.#host.commands.verRename(req));
        return null;
      } catch (reason) {
        const error = toAppError(reason);
        if (error.code.startsWith("notfound.")) this.gone.add(versionId);
        return error;
      } finally {
        await this.load(target);
      }
    };
  }

  async write(target: DocTarget, action: VersionAction): Promise<boolean> {
    return this.#write(target, action, false);
  }

  async #write(
    target: DocTarget,
    action: VersionAction,
    undoing: boolean,
  ): Promise<boolean> {
    const run = this.#runner(target, action);
    if (!run) return false;
    return this.#settle(target, action, undoing, this.listOf(target), run);
  }

  #runner(
    target: DocTarget,
    action: VersionAction,
  ): (() => Promise<VersionWriteResult>) | null {
    if (this.writing || this.readOnly) return null;
    const pane =
      this.#host.pane(target) ??
      (action.kind === "set_working" ? this.#host.behind(target) : null);
    if (!pane) return null;
    const writer = new VersionWriter({
      commands: this.#host.commands,
      target: { context_id: target.context_id, doc_id: target.doc_id },
      ...pane,
    });
    return () => writer.run(action);
  }

  // `null`: đang có lượt ghi khác.
  async #attempt(
    target: DocTarget,
    run: () => Promise<VersionWriteResult>,
  ): Promise<VersionWriteResult | null> {
    if (this.writing) return null;
    this.writing = true;
    this.failure = null;
    this.dropUndo();
    this.#next(keyOf(target));
    try {
      return await this.#host.exclusive(run);
    } finally {
      this.writing = false;
      this.writes += 1;
    }
  }

  // Danh sách sau một lượt đã ghi xong.
  async #settled(
    target: DocTarget,
    { list: read }: VersionWriteResult & { status: "done" },
  ): Promise<VerListRes | null> {
    const key = keyOf(target);
    this.#next(key);
    const list = read ?? (await this.load(target));
    if (list) this.#keep(key, list);
    return list;
  }

  async #settle(
    target: DocTarget,
    action: VersionAction,
    undoing: boolean,
    before: VerListRes | undefined,
    run: () => Promise<VersionWriteResult>,
  ): Promise<boolean> {
    const result = await this.#attempt(target, run);
    if (!result) return false;
    if (result.status === "done") {
      const list = await this.#settled(target, result);
      if (list)
        this.#report(target, action, undoing, before, list, result.undo);
      return true;
    }
    if (result.status === "unsaved") return false;
    const { error, retry } = result;
    // Đã gõ thêm vào phiên bản vừa tạo thì giữ nó lại, không coi là lỗi.
    if (action.kind === "undo_create" && error.code === "conflict.state") {
      const list = await this.load(target);
      const version = list && versionOf(list, action.versionId);
      if (version)
        showToast({
          message: t("versions.create.in_use", {
            version: versionNumber(version),
          }),
        });
      return false;
    }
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
        ? () => void this.#undo(target, undo)
        : undefined;
    let message: string;
    if (action.kind === "create")
      message = say("versions.create.done", working);
    else if (action.kind === "restore")
      message = undoing
        ? t("versions.restore.back")
        : say("versions.restore.done", working);
    else if (action.kind === "undo_create") {
      const removed = before && versionOf(before, action.versionId);
      message = t("versions.create.undone", {
        version: removed ? versionNumber(removed) : "",
        working: versionNumber(working),
      });
    } else if (action.kind === "set_working")
      message = say(
        main === working
          ? "versions.working.done"
          : "versions.working.done_other",
        working,
      );
    else if (undoing)
      message = say(
        action.versionId === null ? "versions.main.auto" : "versions.main.back",
        main,
      );
    // Đang viết bản khác, hay bản chính do lõi tính: nói cả bản chính lẫn bản đang viết.
    else if (action.versionId === null || main !== working)
      message = say("versions.main.now", working);
    else message = say("versions.main.done", main);
    const toast = showToast({ message, ...(onundo && { onundo }) });
    if (!onundo) return;
    this.#undoable = toast;
    if (undo?.kind === "undo_create")
      this.#created = { versionId: undo.versionId };
  }

  async #undo(target: DocTarget, undo: VersionAction): Promise<void> {
    const copied = this.#created?.copied;
    if (!(await this.#write(target, undo, true)) || !copied) return;
    this.unsavedName = undefined;
    if (copied.renamed)
      await this.rename(target, copied.versionId, copied.label);
  }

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

  async openPublished(
    target: DocTarget,
    versionId: string,
    { revisionId, publishedUtcMs }: PublishedVersion,
  ): Promise<void> {
    const list = this.listOf(target);
    const version = list && versionOf(list, versionId);
    if (version)
      await this.openSaved(target, {
        revisionId,
        versionNo: version.version_no,
        publishedUtcMs,
      });
  }

  // Đúng mốc của một lần đăng hay một mục đã lưu (phiếu P-F46). Mốc không còn thì khung nói rõ; không mở bản khác thay.
  async openSaved(
    target: DocTarget,
    saved: {
      readonly revisionId: string;
      readonly versionNo: number;
      readonly publishedUtcMs: number | null;
    },
  ): Promise<void> {
    const list = this.listOf(target) ?? (await this.load(target));
    const { revisionId, versionNo, publishedUtcMs } = saved;
    const id = list?.revisions.find(
      ({ revision_id }) => revision_id === revisionId,
    )?.version_id;
    const version = list?.versions.find((item) =>
      id === undefined ? item.version_no === versionNo : item.version_id === id,
    );
    const number = t("versions.panel.version", { number: versionNo });
    this.#host.openFrame(target, {
      revisionId,
      compareWith: null,
      name:
        publishedUtcMs === null
          ? number
          : t("versions.published.frame", {
              version: number,
              day: dayMonth(publishedUtcMs),
            }),
      ...(version && {
        opener: { versionId: version.version_id, command: "published" },
      }),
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

  // Một mốc đang đọc với bản đang viết, theo cùng thứ tự với `compare`; cùng một phiên bản thì mốc đứng trước.
  async compareMark(
    target: DocTarget,
    mark: {
      readonly revisionId: string;
      readonly name: string;
      readonly opener: OpenedRow;
    },
  ): Promise<void> {
    const list = await this.#fresh(target);
    const row = list && versionOf(list, mark.opener.versionId);
    const working = list && versionOf(list, workingVersionId(list) ?? "");
    if (!row || !working) return;
    const marked = { id: mark.revisionId, name: mark.name };
    const written = {
      id: working.tip_revision_id,
      name: versionNumber(working),
    };
    const [before, after] =
      row.version_no <= working.version_no
        ? [marked, written]
        : [written, marked];
    this.#host.openFrame(target, {
      revisionId: before.id,
      compareWith: after.id,
      name: t("versions.compare.pair", {
        before: before.name,
        after: after.name,
      }),
      opener: mark.opener,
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
    const created = this.#created?.versionId;
    // Đã gõ vào phiên bản vừa tạo thì không còn Hoàn tác lượt tạo.
    if (
      created !== undefined &&
      versionOf(list, created) &&
      !isUntouched(list, created)
    )
      this.dropUndo();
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
