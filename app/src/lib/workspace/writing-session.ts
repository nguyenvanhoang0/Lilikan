import { hasPendingSaves, sendPendingSaves } from "./pending-saves";
// Phiên viết một Doc ở khung chính (phiếu P-B10, 09 "Mở tài liệu và Viết tiếp"): nối vòng tự lưu của P-B05 và
// ghi điểm Viết tiếp. Đổi Chương, rời trang và đóng cửa sổ đi qua một cổng kết phiên (17 §5.2, bất biến kết phiên):
//   1. khóa vùng viết, lấy vị trí con trỏ, chốt `session_end` và chờ kết quả; chỉ khi thành công mới rời Doc;
//      chữ đã ghi bền mà bản cuối chưa có mốc cuối phiên thì gửi thêm đúng một lượt ghi mốc, lỗi thì bỏ (P-F44);
//   2. lưu lỗi (kể cả lỗi có thể thử): hủy việc rời Doc, mở lại vùng viết, giữ phần đang sửa, báo lỗi;
//   3. vị trí ghi vào điểm lấy cùng lúc với bản nội dung gửi lưu: chụp khi editor giao nội dung cho phiên
//      (`change()`) hoặc khi chỉ đổi vùng chọn lúc không đang soạn (`moveCaret()`); không đọc lại lúc gửi hay lúc
//      kết phiên, vì vị trí của editor có thể đi trước bản đã giao (từ đang soạn qua IME chưa báo; phiếu P-B18);
//   4. điểm cấp Doc ghi khi kết phiên; điểm cấp không gian chỉ khi phiên có lần sửa đã ghi bền;
//   5. lượt ghi điểm chưa có kết quả gửi lại cùng `op_id`; đóng cửa sổ chờ cả mẫu SD-02 đang chờ (kể cả mẫu đã
//      gửi mà chưa có phản hồi);
//   6. ghi điểm một nguồn: chỉ từ kết quả thành công mà vòng lưu đã chấp nhận, kèm neo chụp lúc gửi lượt đó;
//      điểm cấp không gian chỉ khi revision thật sự đổi;
//   7. trạng thái đang đóng ở cấp cửa sổ: từ yêu cầu đóng tới khi cửa sổ bị hủy hoặc thao tác đóng bị hủy, cửa sổ
//      không nhận điều hướng, không mở phiên viết mới, vùng viết khóa; mọi việc chờ của bất biến 5 nằm trong đó.
// Yêu cầu đóng có mã thế hệ (phiếu P-B13): hủy thao tác đóng làm mọi yêu cầu đang chờ mất hiệu lực, cửa sổ chỉ bị
// hủy khi yêu cầu còn hiệu lực; hộp xác nhận đóng đang mở thì yêu cầu mới chỉ đưa focus về hộp.
// Dấu thao tác của editor (phiếu P-B14) gửi qua `cfg_activity_mark` sau khi lượt lưu chứa chúng thành công, theo
// một chuỗi của cửa sổ; cổng đóng chờ chuỗi đó tối đa `[luu] cho_ket_qua_toi_da` (17 §5.2 bất biến 5, B14-Q5).
import type { EditMark } from "../editor/activity-marks";
import { newOpId, type WritingCommands } from "../bridge/commands";
import type { ActivityMark } from "../types/gen/ActivityMark";
import type { AppError } from "../types/gen/AppError";
import type { CfgActivityMarkReq } from "../types/gen/CfgActivityMarkReq";
import type { DocTarget } from "../types/gen/DocTarget";
import type { EdDocOpenRes } from "../types/gen/EdDocOpenRes";
import type { EdResumeGetRes } from "../types/gen/EdResumeGetRes";
import type { EdResumeSetReq } from "../types/gen/EdResumeSetReq";
import type { OpId } from "../types/gen/OpId";
import { PARAMS } from "../types/gen/params";
import type { ResumePoint } from "../types/gen/ResumePoint";
import type { ResumeResult } from "../types/gen/ResumeResult";
import type { ResumeScope } from "../types/gen/ResumeScope";
import type { JsonValue } from "../types/gen/serde_json/JsonValue";
import {
  Autosave,
  canResend,
  type SaveFailure,
  TIMED_OUT,
  toAppError,
  withDeadline,
} from "./autosave";
import { asCaret, type Caret, type CaretPlacement } from "./caret";
import { ResumeMeasure, sendPendingMeasures } from "./diagnostics";

// Nhãn cửa sổ dùng làm `workspace_key` của Viết tiếp; v0 một cửa sổ `main` (quyết định B05-Q7).
export const WORKSPACE_KEY = "main";
// Khung chính của cửa sổ `main`; cùng nhãn với khung chính trong bộ thử adapter P-B05.
export const MAIN_PANE_ID = "main";

type SessionCommands = Pick<
  WritingCommands,
  "edDocSave" | "edResumeSet" | "cfgActivityMark"
>;

export interface WritingSessionOptions {
  readonly commands: SessionCommands;
  readonly target: DocTarget;
  readonly opened: EdDocOpenRes;
  // Con trỏ hiện tại, đọc thẳng từ trạng thái editor lúc gọi. Phiên chỉ đọc lúc mở và ở mỗi `change()` (editor
  // còn sống), để vị trí đi cùng đúng bản nội dung vừa nhận (P-B18). Chỉ đổi vùng chọn thì nơi dùng báo qua
  // `moveCaret()`.
  readonly readCaret: () => Caret | null;
  // Khóa (false) và mở lại (true) vùng viết quanh lượt chốt.
  readonly setEditable: (editable: boolean) => void;
  readonly onSaved?: () => void;
  readonly onError?: (error: AppError) => void;
  // Lần yêu cầu đóng cửa sổ sau một lần đóng đã bị hủy vì lưu lỗi: nơi dùng hỏi tác giả có bỏ phần chưa lưu.
  // Gọi lại khi hộp hỏi đang mở: nơi dùng chỉ đưa focus về hộp (P-B13, bất biến 3).
  readonly onCloseBlocked?: () => void;
}

let activeSession: WritingSession | null = null;
// Phiên đã làm hủy một lần đóng cửa sổ vì lưu lỗi.
let closeRefusedBy: WritingSession | null = null;
// Việc ghi nốt của vỏ lúc đóng, chạy sau khi phiên viết đã khép; tự có hạn giờ và không bao giờ bị từ chối.
let lastWrite: (() => Promise<void>) | null = null;
// Yêu cầu đóng đang xử lý; yêu cầu chồng lên nhận cùng Promise.
let closing: Promise<boolean> | null = null;

// Cửa sổ đang đóng (bất biến 7). Chỉ trở lại `false` khi thao tác đóng bị hủy; đóng xong thì cửa sổ bị hủy.
let windowClosing = false;
// Thế hệ yêu cầu đóng của cửa sổ (P-B13, bất biến 1). Mỗi yêu cầu mang thế hệ lúc nó bắt đầu; hủy thao tác đóng
// sang thế hệ mới nên mọi yêu cầu đang chờ mất hiệu lực (bất biến 2).
let closeGeneration = 0;
// Phiên đang hiện hộp hỏi bỏ phần chưa lưu; khác `null` là hộp xác nhận đóng đang mở.
let discardAskedBy: WritingSession | null = null;
// Hộp hỏi chung của các màn khác đang mở (P-E60); `dropSession` là tác giả đã chọn bỏ ở hộp của Soạn thảo trước đó.
let screensAsked: { readonly dropSession: boolean } | null = null;
// Tác giả đã chọn bỏ phần của các màn khác trong lượt đóng này: không hỏi lại chúng.
let screensDropped = false;
// Việc nền mà đóng cửa sổ sẽ cắt ngang (xuất gói, P-C50). `running` trả `null` khi chắc chắn không có việc nào.
export interface ClosingWork {
  readonly running: () => Promise<boolean> | null;
  // Mở hộp hỏi, hoặc đưa focus về hộp khi nó đang mở.
  readonly ask: () => void;
  readonly stop: () => Promise<void>;
}
let closingWork: ClosingWork | null = null;
// Hộp hỏi dừng việc đang mở; và tác giả đã chọn dừng trong lượt đóng này. Việc chỉ bị dừng ở bước cuối, khi cửa sổ
// chắc chắn đóng.
let workAsked = false;
let stopsWork = false;
// Mở hộp hỏi chung, hoặc đưa focus về hộp khi nó đang mở.
let askAboutScreens: (() => void) | null = null;
// Khung đang giữ quyền viết tiếp sau khi thao tác đóng bị hủy.
let resumeFrame: (() => void) | null = null;
// Gửi dấu lần lượt cho cả cửa sổ, qua các lần đổi Doc: chuỗi gửi lại của một lô xong trước khi lô kế đi
// (MHT-06; duyệt #93 C3). Không bao giờ bị từ chối.
let markChain: Promise<void> = Promise.resolve();

// Trước khi hủy cửa sổ: chờ dấu đang chờ tối đa `[luu] cho_ket_qua_toi_da`, hết hạn thì bỏ (B14-Q5). Lỗi nhật
// ký không chặn việc đóng.
async function sendPendingMarks(): Promise<void> {
  await withDeadline(markChain);
}

export function isWindowClosing(): boolean {
  return windowClosing;
}

// Cổng kết phiên cho đổi tuyến (đổi Chương, rời Studio). Cửa sổ đang đóng thì từ chối; không có phiên thì qua
// ngay; `false` là phải ở lại Doc.
export function endActiveSession(): Promise<boolean> {
  if (windowClosing) return Promise.resolve(false);
  return endSession();
}

// Tác giả đã chọn bỏ phần chưa lưu để rời Doc mà không đóng cửa sổ (P-G11, ca 6c).
export function dropActiveSession(): void {
  activeSession?.dispose();
}

function endSession(): Promise<boolean> {
  return activeSession?.end() ?? Promise.resolve(true);
}

// Có khung đang giữ phiên viết (P-B95: bộ chuyển quyền sửa biết phiên đã khép từ nơi khác hay chưa).
export function hasActiveSession(): boolean {
  return activeSession !== null;
}

// Vỏ app giữ hộp hỏi chung của mọi màn ngoài Soạn thảo.
export function onScreensAsked(ask: () => void): () => void {
  askAboutScreens = ask;
  return () => {
    if (askAboutScreens === ask) askAboutScreens = null;
  };
}

// Màn có việc nền không được cắt ngang đăng ký ở đây.
export function onWorkAsked(work: ClosingWork): () => void {
  closingWork = work;
  return () => {
    if (closingWork === work) closingWork = null;
  };
}

// Bố cục Soạn thảo (P-E68): lỗi ghi không giữ cửa sổ lại, nên không đi qua các màn đã đăng ký lưu.
export function onWindowClosing(write: () => Promise<void>): () => void {
  lastWrite = write;
  return () => {
    if (lastWrite === write) lastWrite = null;
  };
}

// Soạn thảo mở lại khung đang sửa khi cửa sổ ở lại, dù tác giả chọn ở hộp nào.
export function onCloseCancelled(resume: () => void): () => void {
  resumeFrame = resume;
  return () => {
    if (resumeFrame === resume) resumeFrame = null;
  };
}

// Cửa sổ ở lại (Tiếp tục viết, Ở lại, hoặc màn khác chưa lưu xong): hủy thao tác đóng, mở lại điều hướng và vùng viết.
export function cancelWindowClose(): void {
  cancelClose();
  activeSession?.resumeWriting();
  resumeFrame?.();
}

// Hủy thao tác đóng: mọi yêu cầu đóng đang chờ mất hiệu lực, cửa sổ mở lại điều hướng.
function cancelClose(): void {
  closeGeneration += 1;
  discardAskedBy = null;
  screensAsked = null;
  screensDropped = false;
  workAsked = false;
  stopsWork = false;
  windowClosing = false;
}

// Mọi bước của một lượt đóng dùng chung Promise này, để yêu cầu chồng lên không gọi các màn thêm lần nữa.
function runClose(run: () => Promise<boolean>): Promise<boolean> {
  closing ??= run().finally(() => {
    closing = null;
  });
  return closing;
}

// Yêu cầu đóng cửa sổ: qua cổng kết phiên rồi chốt mẫu SD-02 đang chờ. `true` là được hủy cửa sổ. Lần đóng
// trước đã bị hủy vì lưu lỗi và phần đang sửa vẫn chưa lưu được thì hỏi tác giả thay vì chốt lại. Hộp hỏi đang
// mở thì không bắt đầu lượt chờ mới, chỉ đưa focus về hộp (P-B13, bất biến 3).
export function requestWindowClose(): Promise<boolean> {
  if (workAsked) {
    closingWork?.ask();
    return Promise.resolve(false);
  }
  if (screensAsked !== null) {
    askAboutScreens?.();
    return Promise.resolve(false);
  }
  if (discardAskedBy !== null) {
    discardAskedBy.askToDiscard();
    return Promise.resolve(false);
  }
  return runClose(closeWindow);
}

// Tác giả chọn dừng việc nền rồi đóng: đi tiếp lượt đóng, việc dừng ở bước cuối. `true` là được hủy cửa sổ.
export function stopWorkAndClose(): Promise<boolean> {
  if (!workAsked) return Promise.resolve(false);
  workAsked = false;
  stopsWork = true;
  return runClose(closeWindow);
}

// Thứ tự khi đóng (P-E60, bất biến 4): hỏi về việc nền (P-C50), các màn đã đăng ký, hỏi nếu cần, rồi mới khép hoặc bỏ phiên viết.
async function closeWindow(): Promise<boolean> {
  const generation = closeGeneration;
  windowClosing = true;
  const working = stopsWork ? null : (closingWork?.running() ?? null);
  if (working !== null) {
    // Lõi không trả lời thì coi như không có việc: cửa sổ vẫn đóng được, tệp tạm được dọn ở lần mở sau.
    const running = await withDeadline(working);
    if (generation !== closeGeneration) return false;
    if (running === true) {
      workAsked = true;
      closingWork?.ask();
      return false;
    }
  }
  if (hasPendingSaves() && !(await settleScreens(generation, false)))
    return false;
  return endAndMeasure(generation);
}

// Chờ các màn đã đăng ký. `false`: cửa sổ ở lại, hoặc hộp hỏi chung vừa mở; phiên viết chưa bị chạm.
async function settleScreens(
  generation: number,
  dropSession: boolean,
): Promise<boolean> {
  const outcome = await sendPendingSaves(true);
  if (generation !== closeGeneration) return false;
  if (outcome === "done") return true;
  if (outcome === "ask" && askAboutScreens !== null) {
    screensAsked = { dropSession };
    askAboutScreens();
    return false;
  }
  cancelWindowClose();
  return false;
}

async function endAndMeasure(generation: number): Promise<boolean> {
  const session = activeSession;
  if (session !== null && closeRefusedBy === session && session.hasUnsaved) {
    // Vẫn đang đóng cho tới khi tác giả chọn: bỏ phần chưa lưu (hủy cửa sổ) hoặc Tiếp tục viết.
    discardAskedBy = session;
    session.askToDiscard();
    return false;
  }
  if (!(await endSession())) {
    // Lưu lỗi: thao tác đóng bị hủy, cổng đã mở lại vùng viết (bất biến 2).
    closeRefusedBy = session;
    cancelClose();
    return false;
  }
  return measure(generation);
}

function dropAndMeasure(generation: number): Promise<boolean> {
  activeSession?.dispose();
  return measure(generation);
}

async function measure(generation: number): Promise<boolean> {
  await Promise.all([sendPendingMeasures(), sendPendingMarks(), lastWrite?.()]);
  // Quá hạn thì vẫn đóng: tệp tạm còn lại được dọn ở lần mở sau.
  if (stopsWork && closingWork !== null && generation === closeGeneration)
    await withDeadline(closingWork.stop());
  // Giữ trạng thái đang đóng: cửa sổ sắp bị hủy, trừ khi thao tác đóng đã bị hủy trong lúc chờ (P-B13).
  return generation === closeGeneration;
}

// Tác giả chọn bỏ phần chưa lưu ở hộp xác nhận đóng của Soạn thảo: chờ các màn khác, bỏ phiên, chốt mẫu SD-02 đang
// chờ. `true` là được hủy cửa sổ; kiểm lại thế hệ ngay trước khi hủy như mọi yêu cầu đóng (P-B13, bất biến 2).
export function discardAndClose(): Promise<boolean> {
  const generation = closeGeneration;
  discardAskedBy = null;
  return runClose(async () => {
    if (
      hasPendingSaves() &&
      !screensDropped &&
      !(await settleScreens(generation, true))
    )
      return false;
    return dropAndMeasure(generation);
  });
}

// Tác giả chọn bỏ ở hộp hỏi chung: không hỏi lại các màn khác trong lượt này, vẫn kết phiên viết. Phiên lưu lỗi thì
// ở lại theo luật của Soạn thảo.
export function discardScreensAndClose(): Promise<boolean> {
  const asked = screensAsked;
  if (asked === null) return Promise.resolve(false);
  const generation = closeGeneration;
  screensAsked = null;
  screensDropped = true;
  return runClose(() =>
    asked.dropSession ? dropAndMeasure(generation) : endAndMeasure(generation),
  );
}

// Mở phiên viết và đặt nó làm phiên đang mở của cửa sổ. Nơi dùng không mở phiên khi cửa sổ đang đóng.
export function startWriting(options: WritingSessionOptions): WritingSession {
  const session = new WritingSession(options);
  activeSession = session;
  return session;
}

export class WritingSession {
  readonly #options: WritingSessionOptions;
  readonly #autosave: Autosave;
  // Vị trí đi cùng bản nội dung sau cùng mà editor giao cho phiên: chụp ở `change()`, dời theo `moveCaret()`;
  // trước lần sửa đầu là vị trí lúc mở.
  #editCaret: Caret | null;
  // Vị trí của từng yêu cầu lưu, lấy từ `#editCaret` lúc dựng yêu cầu; lượt gửi lại giữ vị trí của lượt đầu.
  readonly #sentCarets = new Map<OpId, Caret | null>();
  // Vị trí đi cùng revision bền sau cùng (`#revision`); kết phiên dùng khi còn nội dung chưa lưu.
  #savedCaret: Caret | null;
  // Revision bền sau cùng mà vòng lưu đã chấp nhận.
  #revision: string;
  // Ghi điểm theo thứ tự lưu, để điểm sau cùng không bị lượt cũ đè.
  #resumeChain: Promise<void> = Promise.resolve();
  // Phiên đã có lần sửa ghi bền: được ghi điểm cấp không gian.
  #durableEdit = false;
  #ending: Promise<boolean> | null = null;

  constructor(options: WritingSessionOptions) {
    this.#options = options;
    this.#revision = options.opened.revision_id;
    this.#editCaret = options.readCaret();
    this.#savedCaret = this.#editCaret;
    this.#autosave = new Autosave({
      target: options.target,
      paneId: MAIN_PANE_ID,
      revision: options.opened.revision_id,
      save: (req) => this.#save(req),
      onSaved: (revision, req) => {
        this.#saved(revision, req.op_id);
        options.onSaved?.();
      },
      onMarks: (revision, marks) => {
        this.#sendMarks(revision, marks);
      },
      onError: options.onError,
    });
  }

  get hasUnsaved(): boolean {
    return this.#autosave.hasUnsaved;
  }

  // Chuỗi lượt lưu lỗi đang kéo dài (P-E93); `null` khi lượt gần nhất không lỗi.
  get saveFailure(): SaveFailure | null {
    return this.#autosave.failure;
  }

  // Revision bền sau cùng mà phiên biết (dùng khi sao chép Markdown theo P-B51).
  get revisionId(): string {
    return this.#revision;
  }

  // Lưu ngay phần đang sửa mà không đóng phiên (P-B51); lỗi lưu sẽ ném AppError và giữ phiên mở.
  flush(): Promise<string> {
    return this.#autosave.flush("manual");
  }

  // Lưu lại ngay, dù vòng lưu đang hẹn thử lại hay đã dừng vì lỗi; lỗi nữa thì ném AppError, chữ vẫn giữ.
  retry(): Promise<string> {
    return this.#autosave.retry();
  }

  change(content: JsonValue, marks: readonly EditMark[] = []): void {
    this.#editCaret = this.#options.readCaret();
    this.#autosave.change(content, marks);
  }

  // Tác giả chỉ đổi vùng chọn và editor không đang soạn (nơi dùng bảo đảm): nội dung không đổi nên vị trí mới vẫn
  // khớp bản sẽ lưu. Không tạo yêu cầu lưu; lượt đã gửi giữ vị trí của nó (quyết định về B10-1, PR #106). Từ lúc
  // cổng kết phiên bắt đầu, vị trí của lượt chốt cố định: bỏ qua mọi lần dời cho tới khi cổng mở lại (P-B18 bất
  // biến 2; duyệt vòng 1 #106, C2).
  moveCaret(caret: Caret | null): void {
    if (this.#ending !== null) return;
    this.#editCaret = caret;
  }

  // Cổng kết phiên; gọi lại khi đang chốt trả cùng một Promise. `false`: lưu lỗi, phiên vẫn mở.
  end(): Promise<boolean> {
    this.#ending ??= this.#end();
    return this.#ending;
  }

  // Hỏi bỏ phần chưa lưu; vùng viết khóa trong lúc hỏi.
  askToDiscard(): void {
    this.#options.setEditable(false);
    this.#options.onCloseBlocked?.();
  }

  // Mở lại vùng viết sau khi thao tác đóng bị hủy; phiên đã khép thì giữ khóa.
  resumeWriting(): void {
    if (activeSession === this && this.#ending === null) {
      this.#options.setEditable(true);
    }
  }

  // Bỏ phiên mà không chốt (tác giả chọn đóng cửa sổ và bỏ phần chưa lưu). Hộp hỏi của phiên này cũng hết.
  dispose(): void {
    this.#autosave.dispose();
    // Khung gỡ sau đó vẫn gọi `end()`: phiên đã bỏ thì không gửi thêm lượt lưu nào.
    this.#ending ??= Promise.resolve(true);
    if (activeSession === this) activeSession = null;
    if (discardAskedBy === this) discardAskedBy = null;
  }

  async #end(): Promise<boolean> {
    const { setEditable, onError } = this.#options;
    setEditable(false);
    let revision: string;
    try {
      revision = await this.#autosave.flush("session_end");
    } catch (error) {
      this.#ending = null;
      setEditable(true);
      onError?.(toAppError(error));
      return false;
    }
    // Đã chốt hết nội dung đã giao: `#editCaret` (kể cả vị trí đã dời) khớp revision vừa chốt. Nội dung tới sau
    // khi lượt chốt đã dựng (IME báo muộn) không được lưu, nên dùng vị trí của revision bền.
    const caret = this.#autosave.hasUnsaved
      ? this.#savedCaret
      : this.#editCaret;
    // Mốc cuối phiên đi cùng lúc với điểm Viết tiếp để khép phiên không lâu hơn (P-F44).
    await Promise.all([
      this.#autosave.markEnd(),
      this.#recordResume(revision, caret, true),
    ]);
    this.dispose();
    return true;
  }

  // Gắn neo vào yêu cầu ở lần gửi đầu. Vòng lưu dựng yêu cầu từ bản nội dung sau cùng đã nhận (lượt lỗi trả nội
  // dung về chỉ khi chưa có bản mới hơn), nên `#editCaret` là vị trí chụp cùng bản đó.
  #save(req: Parameters<SessionCommands["edDocSave"]>[0]) {
    if (!this.#sentCarets.has(req.op_id)) {
      this.#sentCarets.set(req.op_id, this.#editCaret);
    }
    return this.#options.commands.edDocSave(req);
  }

  // Kết quả đã được vòng lưu chấp nhận (mỗi yêu cầu đúng một lần). Lưu không đổi nội dung trả lại revision cũ:
  // không phải lần sửa bền.
  #saved(revision: string, opId: OpId): void {
    const caret = this.#sentCarets.get(opId) ?? null;
    this.#sentCarets.delete(opId);
    if (revision !== this.#revision) this.#durableEdit = true;
    this.#revision = revision;
    this.#savedCaret = caret;
    // Lượt chốt tự ghi điểm sau khi có kết quả; lượt tự lưu có sửa bền ghi ngay để điểm luôn theo revision bền.
    if (this.#ending === null && this.#durableEdit) {
      void this.#recordResume(revision, caret, false);
    }
  }

  // Dấu của một lượt lưu thành công, kèm `revision_id` của lượt đó. Tuổi tính tại từng lượt gọi IPC; lượt gửi
  // lại cùng `op_id` chỉ khác `age_ms` (Hợp đồng giao tiếp §2; duyệt #93 C2). Dấu là dữ liệu tiện ích: hết lượt
  // gửi lại thì bỏ.
  #sendMarks(revision: string, marks: readonly EditMark[]): void {
    const { commands, target } = this.#options;
    const opId = newOpId();
    const request = (): CfgActivityMarkReq => {
      const sentAt = performance.now();
      return {
        op_id: opId,
        doc_id: target.doc_id,
        revision_id: revision,
        marks: marks.map((mark): ActivityMark => ({
          kind: mark.kind,
          age_ms: Math.max(0, Math.round(sentAt - mark.at)),
          added: mark.added,
          removed: mark.removed,
        })),
      };
    };
    // Cửa sổ đang đóng: dấu chỉ đi một lượt, không gửi lại (B14-Q5).
    markChain = markChain.then(() =>
      sendWithResends(
        () => commands.cfgActivityMark(request()),
        () => !windowClosing,
      ),
    );
  }

  #recordResume(
    revision: string,
    caret: Caret | null,
    ending: boolean,
  ): Promise<void> {
    const { commands, target, opened } = this.#options;
    const point: ResumePoint = {
      target,
      version_id: opened.version_id,
      revision_id: revision,
      caret,
      scroll_ratio: null,
    };
    const scopes: ResumeScope[] = [];
    if (ending || this.#durableEdit) scopes.push({ kind: "doc", target });
    if (this.#durableEdit) scopes.push({ kind: "space" });
    const run = this.#resumeChain.then(async () => {
      for (const scope of scopes) {
        await setResumePoint(commands, {
          op_id: newOpId(),
          workspace_key: WORKSPACE_KEY,
          scope,
          point,
        });
      }
    });
    this.#resumeChain = run;
    return run;
  }
}

// Ghi một điểm và chờ kết quả (dữ liệu tiện ích, xem `sendWithResends`). Lượt ghi phiên bản cũng dùng (P-E25).
export function setResumePoint(
  commands: Pick<SessionCommands, "edResumeSet">,
  req: EdResumeSetReq,
): Promise<void> {
  return sendWithResends(() => commands.edResumeSet(req));
}

// Gửi một mutation tiện ích và chờ kết quả. Lượt chưa có kết quả (quá hạn, lỗi IPC, lỗi có thể thử) gửi lại
// cùng `op_id`, tối đa `[luu] gui_lai_toi_da` (MHT-06); `send` dựng yêu cầu ở mỗi lượt gọi. Hết lượt, lỗi khác
// hoặc `mayResend` trả `false` thì bỏ.
async function sendWithResends(
  send: () => Promise<unknown>,
  mayResend: () => boolean = () => true,
): Promise<void> {
  for (let resends = 0; ; resends += 1) {
    try {
      const result = await withDeadline(send());
      if (result !== TIMED_OUT) return;
    } catch (error) {
      if (!canResend(toAppError(error))) return;
    }
    if (resends >= PARAMS.luu.gui_lai_toi_da || !mayResend()) return;
  }
}

// Điểm Viết tiếp cấp không gian lúc khởi động, kèm lượt đo SD-02 tự động.
export interface StartupResume {
  readonly target: DocTarget;
  readonly caret: Caret | null;
  readonly relocated: boolean;
  // Điểm đã lưu mất hiệu lực và lõi trả đích dự phòng (09: Viết tiếp ở cấp không gian).
  readonly fallback: boolean;
  // Để nơi mở tới nói vì sao không về đúng chỗ (dải báo, phiếu P-E26).
  readonly outcome: Pick<
    EdResumeGetRes,
    | "point_source"
    | "fallback"
    | "reason"
    | "lost_version_id"
    | "lost_archive_item"
  >;
  readonly measure: ResumeMeasure;
}

// Đọc điểm của không gian. Đọc thành công mà không có điểm thì về Thư viện và báo lượt thiếu ngữ cảnh; đọc lỗi
// thì báo lượt mở lỗi và trả lỗi để nơi gọi hiện kèm thử lại (17 §5.2, bất biến 5).
export async function findStartupResume(
  commands: Pick<WritingCommands, "edResumeGet" | "cfgDiagMark">,
  entry: "automatic" | "manual" = "automatic",
): Promise<StartupResume | null> {
  const measure = new ResumeMeasure(commands, entry);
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
      // Doc lấy từ khung chính khi không gian thiếu điểm là lượt dự phòng của SD-02 (P-B12).
      fallback: res.point_source === "main_pane",
      outcome: {
        point_source: res.point_source,
        fallback: res.fallback,
        reason: res.reason,
        lost_version_id: res.lost_version_id,
        lost_archive_item: res.lost_archive_item,
      },
      measure,
    };
  } catch (error) {
    measure.settle("open_failed", false);
    throw error;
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
