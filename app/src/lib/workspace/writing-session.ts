// Phiên viết một Doc ở khung chính (phiếu P-B10, 09 "Mở tài liệu và Viết tiếp"): nối vòng tự lưu của P-B05,
// ghi điểm Viết tiếp cho Doc và cho không gian sau mỗi lần lưu bền, và chốt `session_end` khi rời Doc
// (đổi đích, rời trang, đóng cửa sổ). Điểm Viết tiếp chỉ trỏ revision đã ghi bền.
import { newOpId, type WritingCommands } from "../bridge/commands";
import type { AppError } from "../types/gen/AppError";
import type { DocTarget } from "../types/gen/DocTarget";
import type { EdDocOpenRes } from "../types/gen/EdDocOpenRes";
import type { ResumePoint } from "../types/gen/ResumePoint";
import type { ResumeResult } from "../types/gen/ResumeResult";
import type { ResumeScope } from "../types/gen/ResumeScope";
import type { JsonValue } from "../types/gen/serde_json/JsonValue";
import { Autosave } from "./autosave";
import { asCaret, type Caret, type CaretPlacement } from "./caret";
import { ResumeMeasure } from "./diagnostics";

// Nhãn cửa sổ dùng làm `workspace_key` của Viết tiếp; v0 một cửa sổ `main` (quyết định B05-Q7).
export const WORKSPACE_KEY = "main";
// Khung chính của cửa sổ `main`; cùng nhãn với khung chính trong bộ thử adapter P-B05.
export const MAIN_PANE_ID = "main";

type SessionCommands = Pick<WritingCommands, "edDocSave" | "edResumeSet">;

export interface WritingSessionOptions {
  readonly commands: SessionCommands;
  readonly target: DocTarget;
  readonly opened: EdDocOpenRes;
  // Con trỏ sau cùng đã quan sát; nơi dùng giữ bản sao để vẫn đọc được khi editor đã tháo.
  readonly readCaret: () => Caret | null;
  readonly onSaved?: () => void;
  readonly onError?: (error: AppError) => void;
}

let activeSession: WritingSession | null = null;

// Chốt phiên đang mở (sự kiện đóng cửa sổ). Không có phiên thì xong ngay.
export function endActiveSession(): Promise<void> {
  return activeSession?.end() ?? Promise.resolve();
}

// Mở phiên viết và đặt nó làm phiên đang mở của cửa sổ.
export function startWriting(options: WritingSessionOptions): WritingSession {
  const session = new WritingSession(options);
  activeSession = session;
  return session;
}

export class WritingSession {
  readonly #options: WritingSessionOptions;
  readonly #autosave: Autosave;
  // Ghi điểm theo thứ tự lưu, để điểm sau cùng không bị lượt cũ đè.
  #resumeChain: Promise<void> = Promise.resolve();
  #ended: Promise<void> | null = null;

  constructor(options: WritingSessionOptions) {
    this.#options = options;
    this.#autosave = new Autosave({
      target: options.target,
      paneId: MAIN_PANE_ID,
      revision: options.opened.revision_id,
      save: options.commands.edDocSave,
      onSaved: (revision) => {
        void this.#recordResume(revision, options.readCaret());
        options.onSaved?.();
      },
      onError: options.onError,
    });
  }

  get hasUnsaved(): boolean {
    return this.#autosave.hasUnsaved;
  }

  change(content: JsonValue): void {
    if (this.#ended === null) this.#autosave.change(content);
  }

  // Chốt `session_end` rồi ghi điểm Viết tiếp tại revision bền sau cùng; gọi lại trả cùng một Promise.
  // Lưu không được thì điểm trỏ revision bền trước đó; chữ chưa lưu vẫn ở vòng lưu cho tới khi bỏ phiên.
  end(): Promise<void> {
    if (this.#ended !== null) return this.#ended;
    const caret = this.#options.readCaret();
    this.#ended = this.#autosave
      .flush("session_end")
      .catch(() => this.#autosave.revision)
      .then((revision) => this.#recordResume(revision, caret))
      .finally(() => {
        this.#autosave.dispose();
        if (activeSession === this) activeSession = null;
      });
    return this.#ended;
  }

  #recordResume(revision: string, caret: Caret | null): Promise<void> {
    const { commands, target, opened } = this.#options;
    const point: ResumePoint = {
      target,
      version_id: opened.version_id,
      revision_id: revision,
      caret,
      scroll_ratio: null,
    };
    const scopes: ResumeScope[] = [{ kind: "doc", target }, { kind: "space" }];
    const run = this.#resumeChain.then(async () => {
      for (const scope of scopes) {
        // Điểm là dữ liệu tiện ích trên máy: lỗi không chặn viết, lần lưu kế ghi điểm mới hơn.
        await commands
          .edResumeSet({
            op_id: newOpId(),
            workspace_key: WORKSPACE_KEY,
            scope,
            point,
          })
          .catch(() => undefined);
      }
    });
    this.#resumeChain = run;
    return run;
  }
}

// Điểm Viết tiếp cấp không gian lúc khởi động, kèm lượt đo SD-02 tự động.
export interface StartupResume {
  readonly target: DocTarget;
  readonly caret: Caret | null;
  readonly relocated: boolean;
  // Điểm đã lưu mất hiệu lực và lõi trả đích dự phòng (09: Viết tiếp ở cấp không gian).
  readonly fallback: boolean;
  readonly measure: ResumeMeasure;
}

// Đọc điểm của không gian. Không có điểm (kể cả khi đọc lỗi) thì về Thư viện và báo lượt thiếu ngữ cảnh.
export async function findStartupResume(
  commands: Pick<WritingCommands, "edResumeGet" | "cfgDiagMark">,
): Promise<StartupResume | null> {
  const measure = new ResumeMeasure(commands, "automatic");
  try {
    const res = await commands.edResumeGet({
      workspace_key: WORKSPACE_KEY,
      scope: { kind: "space" },
    });
    if (res.point === null) {
      measure.settle("missing_context", false);
      return null;
    }
    return {
      target: res.point.target,
      caret: asCaret(res.point.caret),
      relocated: res.resume_relocated,
      fallback: res.reason !== null,
      measure,
    };
  } catch {
    measure.settle("open_failed", false);
    return null;
  }
}

// Kết quả SD-02 sau khi đã mở đúng Doc của điểm và đặt lại con trỏ.
export function resumeResult(
  resume: StartupResume,
  placement: CaretPlacement | null,
): ResumeResult {
  if (resume.fallback) return "fallback_doc";
  if (placement === null) {
    // Lõi dò lại mà mất đoạn thì trả vị trí rỗng: về đầu Doc (Bàn giao P-A09).
    return resume.relocated
      ? "right_doc_default_position"
      : "right_doc_no_anchor";
  }
  switch (placement) {
    case "exact":
      return "right_doc_right_position";
    case "clamped":
      return "right_doc_wrong_position";
    case "missing":
      return "right_doc_default_position";
  }
}
