// Hàng đợi dời cảnh dự kiến (phiếu P-F27): bảng đổi ngay lúc bấm, còn lõi nhận từng lượt một theo đúng thứ tự bấm.
// `tl_scene_move` không nhận ra lượt gửi lại, nên chưa rõ kết quả thì đọc lại bảng chứ không gửi lại.
import { t } from "../../i18n/translate";
import type { ToastRequest } from "../../shell/toast";
import type { TlScenePosition } from "../../types/gen/TlScenePosition";
import { canResend, toAppError } from "../../workspace/autosave";
import { answered } from "../../bridge/deadline";
import { moveError } from "./labels";
import { placeOfScene, placeScene, samePlace, type Board } from "./timeline";

export interface SceneMove {
  readonly scene_id: string;
  readonly to: TlScenePosition;
  // Chỗ trước khi dời, để Hoàn tác.
  readonly back: TlScenePosition;
  // Câu báo khi xong, đã qua t().
  readonly message: string;
  readonly undo?: boolean;
}

interface MoveHost {
  readonly send: (move: SceneMove) => Promise<unknown>;
  // Lõi đã nhận lượt dời: ghi vào bảng đọc từ lõi.
  readonly settle: (move: SceneMove) => void;
  // Đọc lại từ lõi; null khi không đọc được, lúc đó màn tự báo kèm Thử lại.
  readonly reread: () => Promise<Board | null>;
  readonly onfailed: (cause: unknown) => void;
  readonly notify: (request: ToastRequest) => void;
  // Hoàn tác xong: nút vừa bấm đã mất cùng thông báo, đưa focus về cảnh.
  readonly reveal: (sceneId: string) => void;
}

export class SceneMoves {
  readonly #host: MoveHost;
  #queue = $state.raw<readonly SceneMove[]>([]);
  #running = false;

  constructor(host: MoveHost) {
    this.#host = host;
  }

  // Bảng tác giả thấy: bảng của lõi cộng các lượt còn chờ.
  shown(board: Board): Board {
    return this.#queue.reduce(
      (now, { scene_id, to }) => placeScene(now, scene_id, to) ?? now,
      board,
    );
  }

  add(move: SceneMove): void {
    this.#queue = [...this.#queue, move];
    if (!this.#running) void this.#run();
  }

  // Màn đã đóng: lượt đang gửi vẫn tới lõi, các lượt sau cũng phải tới để thứ tự đúng như đã thấy.
  async #run(): Promise<void> {
    this.#running = true;
    let done: SceneMove | null = null;
    for (;;) {
      const move = this.#queue.at(0);
      if (!move) break;
      const failed = await this.#send(move);
      if (failed === null) {
        this.#host.settle(move);
        this.#queue = this.#queue.slice(1);
        done = move;
        continue;
      }
      this.#host.onfailed(failed);
      const unsure = canResend(toAppError(failed));
      const board = await this.#host.reread();
      if (unsure && board && this.#arrived(board, move)) {
        this.#queue = this.#queue.slice(1);
        done = move;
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
    if (done) this.#announce(done);
    if (done) await this.#host.reread();
  }

  // Trả null khi lõi đã nhận.
  async #send(move: SceneMove): Promise<unknown> {
    try {
      await answered("tlSceneMove", this.#host.send(move));
      return null;
    } catch (cause) {
      return cause;
    }
  }

  #arrived(board: Board, { scene_id, to }: SceneMove): boolean {
    const place = placeOfScene(board, scene_id);
    return place !== null && samePlace(place, to);
  }

  #announce(move: SceneMove): void {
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
          scene_id,
          to: back,
          back: to,
          message: t("timeline.toast.undone"),
          undo: true,
        });
      },
    });
  }
}
