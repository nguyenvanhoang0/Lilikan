// Một lần đổi công cụ ở hộp xem trước (phiếu P-E04): xem trước, tải lại khi cấu hình đã đổi, áp và gửi lại.
import { newOpId, type WritingCommands } from "../../bridge/commands";
import { isAppError } from "../../bridge/gen/commands";
import type { CfgToolsChangeRes } from "../../types/gen/CfgToolsChangeRes";
import type { OpId } from "../../types/gen/OpId";
import type { ToolsTarget } from "../../types/gen/ToolsTarget";
import { coreEdit, type KitChoice, type ToolEdit } from "./toolset";

export type ToolsetCommands = Pick<
  WritingCommands,
  "cfgToolsGet" | "cfgToolsChange"
>;

// Phạm vi đang hiện, lúc tác giả bấm.
export interface EditPlace {
  readonly target: ToolsTarget;
  readonly kit: KitChoice;
  // Dấu của cấu hình đang hiện trên màn.
  readonly stamp: string;
}

type PreviewRead =
  | { readonly status: "loading" }
  | { readonly status: "failed"; readonly error: unknown }
  | { readonly status: "ready"; readonly result: CfgToolsChangeRes };

export const errorCode = (error: unknown): string | null =>
  isAppError(error) ? error.code : null;

// Không biết lõi đã làm xong chưa: gửi lại phải giữ `op_id` (MHT-06).
export const isUncertain = (error: unknown): boolean =>
  [null, "op.timeout", "internal.bug"].includes(errorCode(error));

export class ToolsetChange {
  open = $state(false);
  edit = $state.raw<ToolEdit>();
  read = $state.raw<PreviewRead>({ status: "loading" });
  // Cấu hình đã đổi ở nơi khác từ lúc màn đọc: phải tải lại rồi mới áp được.
  stale = $state(false);
  applying = $state(false);
  applyError = $state.raw<unknown>(null);
  // Gói vừa thêm có Hành trình viết mà Thư viện đang tắt: bật kèm hay không. `null` là lượt này không hỏi.
  journey = $state<boolean | null>(null);

  readonly #commands: ToolsetCommands;
  #place: EditPlace | undefined;
  // Một `op_id` cho một lần bấm. Lượt bị từ chối vì dấu cũ chưa ghi gì nên dùng tiếp được.
  #opId: OpId = newOpId();
  // Kết quả xem trước về sau lượt mới hơn thì bỏ.
  #turn = 0;
  #uncertain = false;

  constructor(commands: ToolsetCommands) {
    this.#commands = commands;
  }

  ask(edit: ToolEdit, place: EditPlace, journey: boolean | null = null): void {
    this.edit = edit;
    this.journey = journey;
    this.#opId = newOpId();
    this.#uncertain = false;
    this.applyError = null;
    this.open = true;
    void this.preview(place);
  }

  async preview(place = this.#place): Promise<void> {
    const { edit } = this;
    if (!edit || !place) return;
    this.#place = place;
    const turn = ++this.#turn;
    this.read = { status: "loading" };
    this.stale = false;
    this.applyError = null;
    let read: PreviewRead;
    try {
      const result = await this.#commands.cfgToolsChange({
        op_id: this.#opId,
        target: place.target,
        stamp: null,
        action: {
          kind: "preview",
          edit: coreEdit(edit, place.kit, this.journey === true),
        },
      });
      read = { status: "ready", result };
    } catch (error) {
      read = { status: "failed", error };
    }
    if (turn !== this.#turn) return;
    this.read = read;
    this.stale = read.status === "ready" && read.result.stamp !== place.stamp;
  }

  // Đổi dòng Hành trình viết là một yêu cầu khác, nên có mã riêng.
  setJourney(on: boolean): void {
    this.journey = on;
    this.#opId = newOpId();
    void this.preview();
  }

  // Tải lại cấu hình mà lỗi thì chưa có gì để xem trước.
  fail(error: unknown): void {
    this.#turn += 1;
    this.read = { status: "failed", error };
    this.stale = false;
  }

  // Đóng hộp mà không áp. Trả `true` khi một lượt áp trước đó có thể đã ghi, nên màn phải đọc lại.
  cancel(): boolean {
    this.#turn += 1;
    const uncertain = this.#uncertain;
    this.#uncertain = false;
    return uncertain;
  }

  // `settle` chạy khi lõi đã ghi, trước khi hộp đóng, để màn dưới hộp đã là cấu hình mới. Trả lượt đã áp, để
  // hoàn tác.
  async apply(
    settle: () => Promise<void>,
  ): Promise<{ target: ToolsTarget; opId: OpId } | null> {
    const { edit, read } = this;
    const place = this.#place;
    if (this.applying || !edit || !place || read.status !== "ready")
      return null;
    const opId = this.#opId;
    this.applying = true;
    this.applyError = null;
    try {
      await this.#commands.cfgToolsChange({
        op_id: opId,
        target: place.target,
        stamp: read.result.stamp,
        action: {
          kind: "apply",
          edit: coreEdit(edit, place.kit, this.journey === true),
        },
      });
      this.#uncertain = false;
      await settle();
      this.open = false;
      return { target: place.target, opId };
    } catch (error) {
      if (errorCode(error) === "conflict.stale") this.stale = true;
      else this.applyError = error;
      this.#uncertain ||= isUncertain(error);
      return null;
    } finally {
      this.applying = false;
    }
  }
}
