// Mỗi lần mở ý giữ riêng bản đã đọc và lượt gửi đang chờ. Chỉ thay mốc sau khi lõi xác nhận.
import type { AppCommands } from "../../bridge/app-commands";
import { newOpId } from "../../bridge/commands";
import { isAppError } from "../../bridge/gen/commands";
import type { AppError } from "../../types/gen/AppError";
import type { IdeaGetRes } from "../../types/gen/IdeaGetRes";
import type { IdeaUpdateReq } from "../../types/gen/IdeaUpdateReq";
import { t } from "../../i18n/translate";
import { ERROR_CODE, ERROR_RETRY } from "../../types/gen/codes";
import { TIMED_OUT, withDeadline } from "../../workspace/autosave";

export function message(error: unknown) {
  return t(isAppError(error) ? `loi.${error.code}` : "loi.internal.bug");
}
// Lõi không trả lời trong hạn chờ thì thành `op.timeout`: có câu lỗi, giữ yêu cầu cũ để gửi lại cùng `op_id` (P-E60).
export async function answered<T>(attempt: Promise<T>): Promise<T> {
  const result = await withDeadline(attempt);
  if (result !== TIMED_OUT) return result;
  // eslint-disable-next-line @typescript-eslint/only-throw-error -- AppError của lõi là đối tượng thường.
  throw {
    code: ERROR_CODE["op.timeout"],
    retry: ERROR_RETRY["op.timeout"],
    detail: "idea write gave no result in time",
    fields: null,
  } satisfies AppError;
}
export class IdeaEditor {
  data = $state.raw<IdeaGetRes>()!;
  text = $state("");
  error = $state("");
  conflict = $state(false);
  composing = $state(false);
  private timer?: ReturnType<typeof setTimeout>;
  private pending?: IdeaUpdateReq;
  private saving?: Promise<boolean>;
  private end?: () => void;
  private composition?: Promise<void>;

  constructor(
    private commands: AppCommands,
    data: IdeaGetRes,
    private refresh: () => void,
  ) {
    this.data = data;
    this.text = data.idea.body;
  }
  get dirty() {
    return (
      this.composing || !!this.pending || this.text !== this.data.idea.body
    );
  }
  // Nhận bản vừa đọc lại sau khi ghi nơi dùng hoặc tag. `base` là bản đang mở lúc bắt đầu đọc: đang gõ dở, hoặc
  // chữ đã tự lưu trong lúc đọc, thì giữ nội dung và mốc của mình để lượt lưu sau không bị `conflict.stale`.
  adopt(fresh: IdeaGetRes, base: string | null) {
    const { title, body, revision_id } = this.data.idea;
    if (this.dirty || revision_id !== base) {
      this.data = {
        ...fresh,
        idea: { ...fresh.idea, title, body, revision_id },
      };
      return;
    }
    this.data = fresh;
    this.text = fresh.idea.body;
  }
  begin() {
    clearTimeout(this.timer);
    this.composing = true;
    this.composition ??= new Promise((resolve) => {
      this.end = resolve;
    });
  }
  finish(value: string) {
    this.composing = false;
    this.composition = undefined;
    this.input(value);
    this.end?.();
  }
  input(value: string) {
    this.text = value;
    clearTimeout(this.timer);
    if (this.composing || this.conflict) return;
    this.error = "";
    if (this.dirty) this.timer = setTimeout(() => void this.flush(), 800);
  }
  // Rời màn hay đóng cửa sổ: chốt từ đang ghép rồi lưu, đúng một lượt gửi. Đọc lỗi trước khi bỏ focus, vì bỏ focus đã
  // tự gửi lưu; lỗi có từ trước thì thử lại, lỗi của chính lượt này thì không.
  settle(field: HTMLElement | undefined): Promise<boolean> {
    const failed = !!this.error;
    field?.blur();
    if (this.composing) this.finish(this.text);
    return this.dirty ? this.flush(failed) : Promise.resolve(true);
  }
  async flush(retry = false): Promise<boolean> {
    clearTimeout(this.timer);
    if (this.composition) await this.composition;
    if (this.saving) return this.saving;
    if (this.conflict || (this.error && !retry)) return false;
    if (!this.dirty) return true;
    this.error = "";
    this.saving = this.save();
    try {
      return await this.saving;
    } finally {
      this.saving = undefined;
    }
  }
  private async save() {
    while (this.dirty) {
      if (this.composition) await this.composition;
      const { idea } = this.data;
      if (!idea.revision_id) return false;
      // Nếu mất phản hồi, gửi lại lượt cũ trước khi xét bản nháp mới.
      const draft = this.text;
      if (!this.pending && !draft.trim()) {
        this.error = t("loi.input.invalid");
        return false;
      }
      const req = this.pending ?? {
        idea_id: idea.id,
        op_id: newOpId(),
        expected_rev: idea.revision_id,
        expected_title: idea.title,
        title: idea.title,
        body: this.text,
      };
      this.pending = req;
      try {
        const { revision_id } = await answered(this.commands.ideaUpdate(req));
        this.pending = undefined;
        this.data = {
          ...this.data,
          idea: { ...this.data.idea, body: req.body, revision_id },
        };
        this.refresh();
      } catch (error) {
        const code = isAppError(error) ? error.code : undefined;
        if (code === "module.off") this.commands.features.invalidate();
        this.conflict = code === "conflict.stale" || code === "conflict.state";
        if (code && code !== "op.timeout" && code !== "internal.bug")
          this.pending = undefined;
        if (!this.conflict && this.text !== draft) continue;
        this.error = this.conflict ? t("ideas.live.conflict") : message(error);
        return false;
      }
    }
    return true;
  }
}
