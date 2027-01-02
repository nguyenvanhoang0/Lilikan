// Chuyển quyền sửa giữa các khung của Soạn thảo (phiếu P-B95, Bất biến 1–3, 6). Cả cửa sổ có một phiên viết, nên mọi
// thao tác đổi khung đang sửa hoặc đổi Doc của khung đó đi qua một hàng:
//   1. chốt từ đang ghép, khép phiên của khung cũ; lưu lỗi thì dừng, bố cục và vai trò không đổi;
//   2. mở đích với quyền sửa; lỗi thì báo ở đích rồi mở lại khung cũ;
//   3. mở được mới đổi không gian và dựng phiên ở đích.
// Yêu cầu tới trong lúc chờ thay yêu cầu trước, kể cả khi nó trả quyền về chính khung cũ. Thao tác làm khung cũ biến
// mất (đóng khung, thay Doc) đổi không gian ngay sau bước 1, vì đích có thể chưa được dựng.
import {
  findFrame,
  findMain,
  takeEdit,
  type SpaceChange,
  type Workspace,
} from "../features/studio-tabs/tabs";
import type { EdDocOpenRes } from "../types/gen/EdDocOpenRes";
import {
  endActiveSession,
  hasActiveSession,
  isWindowClosing,
} from "./writing-session";

// Phần của một khung mà việc chuyển quyền cần.
export interface EditPane {
  // Chốt từ đang ghép và chờ trình soạn báo nội dung.
  settle(): Promise<void>;
  // `ed_doc_open` với `is_main_pane: true`.
  open(): Promise<EdDocOpenRes>;
  // Khung đã nhận quyền: dựng phiên viết khi `can_edit`.
  start(opened: EdDocOpenRes): void;
  fail(error: unknown): void;
}

export interface HandoverHost {
  readonly space: () => Workspace;
  readonly setSpace: (space: Workspace) => void;
  // Khung đã dựng trên màn; `null` khi khung không còn.
  readonly pane: (frameId: string) => Promise<EditPane | null>;
  // Khung đang chờ nhận quyền; `null` là không có lượt chuyển nào.
  readonly onmoving: (frameId: string | null) => void;
}

// Doc của một khung; Doc của khung đang sửa đổi cũng là đổi nơi sửa.
function docKey(space: Workspace, frameId: string | null): string | null {
  const frame = frameId === null ? null : findFrame(space, frameId)?.frame;
  return frame
    ? JSON.stringify([
        frame.id,
        frame.contextId,
        frame.docId,
        frame.oldRevision,
      ])
    : null;
}

export class EditHandover {
  readonly #host: HandoverHost;
  #pending: SpaceChange = (space) => space;
  #running: Promise<boolean> | null = null;
  #disposed = false;

  constructor(host: HandoverHost) {
    this.#host = host;
  }

  // Thao tác xin quyền sửa: Sửa ở đây, Đặt làm chính, mở Doc. `change` được tính lại trên không gian mới nhất, nên
  // gọi nhiều lần phải cho cùng kết quả. `false`: thao tác không thành, quyền ở lại chỗ cũ.
  request(change: SpaceChange): Promise<boolean> {
    if (this.#disposed) return Promise.resolve(false);
    if (this.#running === null) {
      const space = this.#host.space();
      const next = change(space);
      const key = docKey(next, next.editFrameId);
      if (
        key === docKey(space, space.editFrameId) &&
        (key === null || hasActiveSession())
      ) {
        this.#host.setSpace(next);
        return Promise.resolve(true);
      }
    }
    this.#pending = change;
    this.#running ??= this.#run().finally(() => {
      this.#running = null;
      if (!this.#disposed) this.#host.onmoving(null);
    });
    return this.#running;
  }

  // Đóng khung hay tab. Khung chỉ đọc không có gì để lưu nên đóng ngay, không thay yêu cầu đang chờ.
  close(change: SpaceChange): Promise<boolean> {
    const space = this.#host.space();
    const next = change(space);
    if (
      this.#disposed ||
      docKey(next, next.editFrameId) !== docKey(space, space.editFrameId)
    )
      return this.request(change);
    this.#host.setSpace(next);
    return Promise.resolve(true);
  }

  // Dựng lại phiên cho khung đang giữ quyền: lúc vào Soạn thảo, và sau khi phiên bị khép mà tác giả ở lại (hủy đóng
  // cửa sổ, tạo bản thảo lỗi). Lượt chuyển bị ngắt khi chưa khung nào nhận quyền thì về bản chính.
  resume(): Promise<boolean> {
    return this.request((space) => {
      const main = findMain(space);
      // Khung Chính đang cho xem một kết quả Tìm kiếm thì ở lại chỉ đọc (P-F39).
      return space.editFrameId === null && main && !main.frame.openedBy
        ? takeEdit(space, main.frame.id)
        : space;
    });
  }

  // Xong lượt chuyển đang chạy, dù thành hay không. Nơi sắp khép phiên đợi ở đây để không khép giữa lượt chuyển.
  async settled(): Promise<void> {
    while (this.#running !== null) await this.#running.catch(() => undefined);
  }

  // Rời Soạn thảo: lượt đang chờ không đụng không gian nữa.
  dispose(): void {
    this.#disposed = true;
  }

  async #run(): Promise<boolean> {
    const host = this.#host;
    let previous = host.space().editFrameId;
    const wanted = () => this.#pending(host.space()).editFrameId;
    const stopped = () => this.#disposed || isWindowClosing();

    host.onmoving(wanted());
    if (previous !== null && hasActiveSession()) {
      await (await host.pane(previous))?.settle();
    }
    if (!(await endActiveSession())) return false;

    let done = true;
    while (!stopped()) {
      const space = host.space();
      const next = this.#pending(space);
      const target = next.editFrameId;
      if (target === null) {
        host.setSpace(next);
        return done;
      }
      host.onmoving(target);
      const lostPrevious = docKey(next, previous) !== docKey(space, previous);
      if (lostPrevious) previous = null;
      if (lostPrevious || docKey(next, target) !== docKey(space, target)) {
        host.setSpace({ ...next, editFrameId: null });
        this.#pending = (current) => takeEdit(current, target);
      }

      const pane = await host.pane(target);
      if (pane === null) {
        // Khung vừa bị đóng trong lúc chờ: tính lại; vẫn trỏ tới nó thì không còn gì để mở.
        if (stopped() || wanted() === target) return false;
        continue;
      }
      let opened: EdDocOpenRes;
      try {
        opened = await pane.open();
      } catch (error) {
        if (this.#disposed) return false;
        pane.fail(error);
        if (wanted() !== target) continue;
        done = false;
        if (previous === null || previous === target) {
          // Không còn khung nào để trở về: chưa có phiên thì không khung nào giữ quyền, xin lại là mở lại.
          host.setSpace({ ...this.#pending(host.space()), editFrameId: null });
          return false;
        }
        const back = previous;
        previous = null;
        this.#pending = (current) => takeEdit(current, back);
        continue;
      }
      if (stopped()) return false;
      if (wanted() !== target) continue;
      const settled = this.#pending(host.space());
      if (!opened.can_edit) {
        // Mốc cũ của Tìm kiếm hoặc kho chỉ đọc: đích hiện ra nhưng không giữ quyền, khung cũ viết tiếp.
        host.setSpace({ ...settled, editFrameId: null });
        pane.start(opened);
        if (previous === null || previous === target) return done;
        const back = previous;
        previous = null;
        this.#pending = (current) => takeEdit(current, back);
        continue;
      }
      host.setSpace(settled);
      pane.start(opened);
      return done;
    }
    return false;
  }
}
