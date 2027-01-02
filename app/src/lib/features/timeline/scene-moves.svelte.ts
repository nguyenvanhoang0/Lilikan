// Hàng đợi dời cảnh dự kiến (phiếu P-F27, P-F82): bảng đổi ngay lúc bấm, còn lõi nhận từng lượt một theo đúng thứ tự bấm.
// `tl_scene_move` không nhận ra lượt gửi lại, nên chưa rõ kết quả thì đọc lại bảng chứ không gửi lại.
import { t } from "../../i18n/translate";
import type { ToastRequest } from "../../shell/toast";
import type { OpId } from "../../types/gen/OpId";
import type { TlSceneMoveStep } from "../../types/gen/TlSceneMoveStep";
import { canResend, toAppError } from "../../workspace/autosave";
import { send } from "../scene-forms/live";
import { moveError } from "./labels";
import { isPlaced, placeScenes, type Board } from "./timeline";

type Steps = readonly TlSceneMoveStep[];

// Một lượt: một cảnh, hoặc nhiều cảnh cùng đi (phiếu P-F82).
export interface SceneMove {
  readonly op_id: OpId;
  // Cảnh đưa focus về khi đã hoàn tác.
  readonly scene_id: string;
  readonly to: Steps;
  // Chỗ trước khi dời, để Hoàn tác.
  readonly back: Steps;
  // Bước gửi lõi khi khác bước vẽ: chỗ cũ do chính lõi trả, có thể nêu cảnh mà bảng không xếp cùng nhóm.
  readonly sent?: Steps;
  // Câu báo khi xong, đã qua t().
  readonly message: string;
  readonly undo?: boolean;
}

interface MoveHost {
  // Trả chỗ cũ mà lõi đã ghi; null khi lệnh không trả.
  readonly send: (op_id: OpId, steps: Steps) => Promise<Steps | null>;
  // Lõi đã nhận lượt dời: ghi vào bảng đọc từ lõi.
  readonly settle: (move: SceneMove) => void;
  // Đọc lại từ lõi; null khi không đọc được, lúc đó màn tự báo kèm Thử lại.
  readonly reread: () => Promise<Board | null>;
  readonly newOpId: () => OpId;
  readonly onfailed: (cause: unknown) => void;
  readonly notify: (request: ToastRequest) => void;
  // Hoàn tác xong: nút vừa bấm đã mất cùng thông báo, đưa focus về cảnh.
  readonly reveal: (sceneId: string) => void;
}

type Sent = { readonly old: Steps | null } | { readonly failed: unknown };

export class SceneMoves {
  readonly #host: MoveHost;
  #queue = $state.raw<readonly SceneMove[]>([]);
  #running = false;

  constructor(host: MoveHost) {
    this.#host = host;
  }

  // Bảng tác giả thấy: bảng của lõi cộng các lượt còn chờ.
  shown(board: Board): Board {
    return this.#queue.reduce((now, { to }) => placeScenes(now, to), board);
  }

  add(move: SceneMove): void {
    this.#queue = [...this.#queue, move];
    if (!this.#running) void this.#run();
  }

  // Màn đã đóng: lượt đang gửi vẫn tới lõi, các lượt sau cũng phải tới để thứ tự đúng như đã thấy.
  async #run(): Promise<void> {
    this.#running = true;
    let done: SceneMove | null = null;
    let old: Steps | null = null;
    for (;;) {
      const move = this.#queue.at(0);
      if (!move) break;
      const sent = await this.#send(move);
      if ("old" in sent) {
        this.#host.settle(move);
        this.#queue = this.#queue.slice(1);
        done = move;
        old = sent.old;
        continue;
      }
      const { failed } = sent;
      this.#host.onfailed(failed);
      const unsure = canResend(toAppError(failed));
      const board = await this.#host.reread();
      if (unsure && board && isPlaced(board, move.to)) {
        this.#queue = this.#queue.slice(1);
        done = move;
        old = null;
        continue;
      }
      done = null;
      // Bị từ chối, hoặc không đọc lại được: các lượt sau dựa trên bảng đã cũ nên bỏ.
      this.#queue = unsure && board ? this.#queue.slice(1) : [];
      this.#host.notify({
        message: moveError(failed),
        ...(unsure && move.undo ? { onundo: () => this.add(move) } : {}),
      });
    }
    this.#running = false;
    if (done) this.#announce(done, old);
    if (done) await this.#host.reread();
  }

  async #send({ op_id, to, sent }: SceneMove): Promise<Sent> {
    try {
      return { old: await send(this.#host.send(op_id, sent ?? to)) };
    } catch (failed) {
      return { failed };
    }
  }

  #announce(move: SceneMove, old: Steps | null): void {
    const { scene_id, to, back, message, undo } = move;
    if (undo) {
      this.#host.notify({ message });
      this.#host.reveal(scene_id);
      return;
    }
    this.#host.notify({
      message,
      onundo: () => {
        this.add({
          op_id: this.#host.newOpId(),
          scene_id,
          to: back,
          back: to,
          ...(old ? { sent: old } : {}),
          message: t("timeline.toast.undone"),
          undo: true,
        });
      },
    });
  }
}
