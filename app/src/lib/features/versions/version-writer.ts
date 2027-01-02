// Một lượt ghi phiên bản (phiếu P-E25, P-F46): Tạo, Viết bản này, Khôi phục và Hoàn tác đi chung một thứ tự.
//   1. khép phiên viết; lưu lỗi thì dừng, chưa ghi gì;
//   2. đọc `ver_list`; khôi phục mà bản trên màn khác bản đang viết thì đưa chỗ viết về bản trên màn;
//   3. gửi lệnh ghi;
//   4. dời điểm Viết tiếp sang bản mới;
//   5. mở lại khung, kể cả khi ghi lỗi.
// Đặt làm bản chính không dời chỗ viết, nên không khép phiên: con trỏ, chữ chưa lưu và lượt hoàn tác của trang còn
// nguyên. Thử lại gửi đúng yêu cầu đầu: lượt trước có thể đã ghi xong mà mất phản hồi.
import { newOpId } from "../../bridge/commands";
import type {
  edResumeSet,
  verCreate,
  verCreateUndo,
  verList,
  verRestore,
  verSetMain,
  verSetWorking,
} from "../../bridge/gen/commands";
import type { AppError } from "../../types/gen/AppError";
import { ERROR_RETRY } from "../../types/gen/codes";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { VerCreateReq } from "../../types/gen/VerCreateReq";
import type { VerCreateUndoReq } from "../../types/gen/VerCreateUndoReq";
import type { VerListRes } from "../../types/gen/VerListRes";
import type { VerRestoreReq } from "../../types/gen/VerRestoreReq";
import type { VerSetMainReq } from "../../types/gen/VerSetMainReq";
import type { VerSetWorkingReq } from "../../types/gen/VerSetWorkingReq";
import {
  canResend,
  TIMED_OUT,
  toAppError,
  withDeadline,
} from "../../workspace/autosave";
import type { Caret } from "../../workspace/caret";
import { setResumePoint, WORKSPACE_KEY } from "../../workspace/writing-session";
import { versionOf, workingVersionId } from "../../workspace/version-book";

export type VersionAction =
  // Nguồn trống là bản đang hiện trên màn; tên trống thì là `null`.
  | {
      readonly kind: "create";
      readonly label: string | null;
      readonly sourceRevisionId?: string;
    }
  // `returnRevisionId`: mốc đang viết trước lúc tạo.
  | {
      readonly kind: "undo_create";
      readonly versionId: string;
      readonly returnRevisionId: string;
    }
  // `null` là để bản chính tự động.
  | { readonly kind: "set_main"; readonly versionId: string | null }
  // Dời chỗ viết, bản chính giữ nguyên.
  | { readonly kind: "set_working"; readonly versionId: string }
  | { readonly kind: "restore"; readonly revisionId: string };

export interface VersionWriteCommands {
  readonly verList: typeof verList;
  readonly verCreate: typeof verCreate;
  readonly verCreateUndo: typeof verCreateUndo;
  readonly verSetMain: typeof verSetMain;
  readonly verSetWorking: typeof verSetWorking;
  readonly verRestore: typeof verRestore;
  readonly edResumeSet: typeof edResumeSet;
}

export interface VersionWriteHost {
  readonly commands: VersionWriteCommands;
  readonly target: DocTarget;
  // Phiên bản đang hiện trên màn, và con trỏ ở đó.
  readonly shownVersionId: () => string | undefined;
  readonly caret: () => Caret | null;
  // Chốt từ đang ghép rồi khép phiên viết. `keepMark`: bản vừa chốt phải có trong «Các mốc», kể cả khi chữ đã tự lưu
  // từ trước. `false`: lưu lỗi, khung vẫn gõ được. Ném khi chưa giữ được bản cũ: khung đã tự mở lại, chưa ghi gì, làm
  // lại từ đầu được.
  readonly endSession: (keepMark: boolean) => Promise<boolean>;
  // Mở bản đang viết (`workspace_key: null`) và dựng phiên mới.
  readonly reopen: () => Promise<unknown>;
}

type Request =
  | { readonly kind: "create"; readonly req: VerCreateReq }
  | { readonly kind: "undo_create"; readonly req: VerCreateUndoReq }
  | { readonly kind: "set_main"; readonly req: VerSetMainReq }
  | { readonly kind: "set_working"; readonly req: VerSetWorkingReq }
  | { readonly kind: "restore"; readonly req: VerRestoreReq };

export type VersionWriteResult =
  // `list` là `null` khi ghi xong mà đọc lại danh sách lỗi. `undo` là `null` khi việc không có Hoàn tác.
  | {
      readonly status: "done";
      readonly list: VerListRes | null;
      readonly undo: VersionAction | null;
    }
  // Phần đang viết chưa lưu được; lỗi lưu đã hiện ở khung.
  | { readonly status: "unsaved" }
  // `retry` chỉ có khi chưa biết lệnh ghi đã tới lõi chưa. Lõi đã từ chối, hoặc chưa gửi lệnh nào: làm lại từ đầu.
  | {
      readonly status: "failed";
      readonly error: AppError;
      readonly retry: (() => Promise<VersionWriteResult>) | null;
    };

const appError = (code: "conflict.stale" | "op.timeout"): AppError => ({
  code,
  retry: ERROR_RETRY[code],
  fields: null,
  detail: null,
});

export async function answered<T>(sent: Promise<T>): Promise<T> {
  const result = await withDeadline(sent);
  // eslint-disable-next-line @typescript-eslint/only-throw-error -- Quá hạn đi chung nhánh lỗi với AppError.
  if (result === TIMED_OUT) throw appError("op.timeout");
  return result;
}

function send(
  commands: VersionWriteCommands,
  request: Request,
): Promise<unknown> {
  switch (request.kind) {
    case "create":
      return answered(commands.verCreate(request.req));
    case "undo_create":
      return answered(commands.verCreateUndo(request.req));
    case "set_main":
      return answered(commands.verSetMain(request.req));
    case "set_working":
      return answered(commands.verSetWorking(request.req));
    case "restore":
      return answered(commands.verRestore(request.req));
  }
}

// Lõi lấy `op_id` làm ID của phiên bản mới và của mốc khôi phục, nên danh sách cho biết lượt mất phản hồi đã ghi chưa.
function landed({ kind, req }: Request, list: VerListRes): boolean {
  switch (kind) {
    case "create":
      return versionOf(list, req.op_id) !== undefined;
    case "restore":
      return list.revisions.some(
        ({ revision_id }) => revision_id === req.op_id,
      );
    case "undo_create":
      return versionOf(list, req.version_id) === undefined;
    case "set_main":
      return (
        list.main_auto === (req.version_id === null) &&
        (req.version_id === null || req.version_id === list.main_version_id)
      );
    case "set_working":
      return workingVersionId(list) === req.version_id;
  }
}

function undoOf(request: Request, before: VerListRes): VersionAction | null {
  switch (request.kind) {
    case "create":
      return {
        kind: "undo_create",
        versionId: request.req.op_id,
        returnRevisionId: before.working_revision_id,
      };
    case "set_main":
      // Gửi ID khi trước đó tự động sẽ tắt chế độ tự động.
      return {
        kind: "set_main",
        versionId: before.main_auto ? null : before.main_version_id,
      };
    case "restore":
      return { kind: "restore", revisionId: before.working_revision_id };
    case "undo_create":
    case "set_working":
      return null;
  }
}

function requestOf(
  action: VersionAction,
  { context_id, doc_id }: DocTarget,
  list: VerListRes,
  shown: string | undefined,
): Request {
  const head = { op_id: newOpId(), context_id, doc_id };
  const expected_rev = list.working_revision_id;
  switch (action.kind) {
    case "create": {
      // Mở từ mục lục thì màn hiện bản chính còn chỗ viết ở bản khác: chép đúng bản tác giả đang thấy.
      const seen = shown === workingVersionId(list) ? undefined : shown;
      const source_revision_id =
        action.sourceRevisionId ??
        versionOf(list, seen ?? "")?.tip_revision_id ??
        null;
      return {
        kind: "create",
        req: { ...head, expected_rev, source_revision_id, label: action.label },
      };
    }
    case "undo_create":
      return {
        kind: "undo_create",
        req: {
          ...head,
          version_id: action.versionId,
          return_revision_id: action.returnRevisionId,
        },
      };
    case "set_main":
      return {
        kind: "set_main",
        req: { ...head, expected_rev, version_id: action.versionId },
      };
    case "set_working":
      return {
        kind: "set_working",
        req: { ...head, expected_rev, version_id: action.versionId },
      };
    case "restore":
      return {
        kind: "restore",
        req: { ...head, expected_rev, source_revision_id: action.revisionId },
      };
  }
}

interface Prepared {
  readonly request: Request;
  readonly undo: VersionAction | null;
}

// Tự lưu có thể xen giữa lúc đọc danh sách và lúc đặt bản chính; đọc lại rồi gửi tiếp chừng này lượt.
const MAIN_TRIES = 3;

export class VersionWriter {
  readonly #host: VersionWriteHost;
  #running: Promise<VersionWriteResult> | null = null;

  constructor(host: VersionWriteHost) {
    this.#host = host;
  }

  // Có lượt ghi đang chạy thì trả kết quả của lượt đó, không ghi thêm.
  run(action: VersionAction): Promise<VersionWriteResult> {
    return this.#once(() =>
      action.kind === "set_main"
        ? this.#choose(() => this.#prepare(action))
        : this.#go(action.kind === "restore", () => this.#prepare(action)),
    );
  }

  #once(go: () => Promise<VersionWriteResult>): Promise<VersionWriteResult> {
    this.#running ??= go().finally(() => {
      this.#running = null;
    });
    return this.#running;
  }

  async #prepare(action: VersionAction): Promise<Prepared> {
    const list =
      action.kind === "restore" ? await this.#align() : await this.#list();
    const { target, shownVersionId } = this.#host;
    const request = requestOf(action, target, list, shownVersionId());
    return { request, undo: undoOf(request, list) };
  }

  // Đặt bản chính: phiên viết vẫn mở, khung không dựng lại.
  async #choose(prepare: () => Promise<Prepared>): Promise<VersionWriteResult> {
    for (let left = MAIN_TRIES; ; left -= 1) {
      let ready: Prepared | null = null;
      try {
        ready = await prepare();
        const list = await this.#write(ready.request);
        return { status: "done", list, undo: ready.undo };
      } catch (reason) {
        const error = toAppError(reason);
        if (error.code === "conflict.stale" && left > 1) continue;
        return this.#failed(error, ready, (sent) =>
          this.#choose(() => Promise.resolve(sent)),
        );
      }
    }
  }

  async #go(
    keepMark: boolean,
    prepare: () => Promise<Prepared>,
  ): Promise<VersionWriteResult> {
    const host = this.#host;
    let ready: Prepared | null = null;
    let ended = false;
    try {
      ended = await host.endSession(keepMark);
      if (!ended) return { status: "unsaved" };
      const caret = host.caret();
      ready = await prepare();
      const list = await this.#write(ready.request);
      if (list) await this.#moveResume(list, caret);
      return { status: "done", list, undo: ready.undo };
    } catch (reason) {
      return this.#failed(toAppError(reason), ready, (sent) =>
        this.#go(false, () => Promise.resolve(sent)),
      );
    } finally {
      if (ended) await host.reopen();
    }
  }

  #failed(
    error: AppError,
    ready: Prepared | null,
    again: (sent: Prepared) => Promise<VersionWriteResult>,
  ): VersionWriteResult {
    const sent = canResend(error) ? ready : null;
    return {
      status: "failed",
      error,
      retry: sent && (() => this.#once(() => again(sent))),
    };
  }

  // Trả danh sách sau khi ghi; `null` khi ghi xong mà không đọc lại được.
  async #write(request: Request): Promise<VerListRes | null> {
    try {
      await send(this.#host.commands, request);
    } catch (reason) {
      const list = await this.#list().catch(() => null);
      if (list && landed(request, list)) return list;
      throw reason;
    }
    return this.#list().catch(() => null);
  }

  #list(): Promise<VerListRes> {
    const { commands, target } = this.#host;
    return answered(commands.verList(target));
  }

  // Mở từ mục lục thì màn hiện bản chính còn bản đang viết có thể là bản khác: dời chỗ viết sang bản trên màn, để
  // khôi phục ghi vào bản tác giả đang thấy.
  async #align(): Promise<VerListRes> {
    const { commands, target, shownVersionId } = this.#host;
    const list = await this.#list();
    const shown = shownVersionId();
    if (shown === undefined || shown === workingVersionId(list)) return list;
    await answered(
      commands.verSetWorking({
        op_id: newOpId(),
        context_id: target.context_id,
        doc_id: target.doc_id,
        expected_rev: list.working_revision_id,
        version_id: shown,
      }),
    );
    return this.#list();
  }

  async #moveResume(list: VerListRes, caret: Caret | null): Promise<void> {
    const { commands, target } = this.#host;
    const version_id = workingVersionId(list);
    if (version_id === undefined) return;
    for (const scope of [
      { kind: "doc", target } as const,
      { kind: "space" } as const,
    ]) {
      await setResumePoint(commands, {
        op_id: newOpId(),
        workspace_key: WORKSPACE_KEY,
        scope,
        point: {
          target,
          version_id,
          revision_id: list.working_revision_id,
          caret,
          scroll_ratio: null,
        },
      });
    }
  }
}
