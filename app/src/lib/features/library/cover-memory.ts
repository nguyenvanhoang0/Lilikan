// Bìa đã giải mã, giữ trong phiên để về lại màn không thoáng bìa mặc định (phiếu P-E79). Hai nơi hiện cùng một ảnh
// thì dùng chung một URL đối tượng; URL chỉ thu hồi khi không nơi nào còn dùng.
import type { AppCommands } from "../../bridge/app-commands";
import { vaultMemory } from "../../shell/session-memory";

// Phiếu P-E79, Phần 2, Bất biến 6.
const KEPT_COVERS = 60;

interface Cover {
  readonly url: string;
  users: number;
}

export class CoverMemory {
  // Theo thứ tự dùng gần nhất: bìa ở đầu là bìa lâu không dùng.
  readonly #covers = new Map<string, Cover>();
  #closed = false;

  acquire(assetId: string): string | null {
    const cover = this.#covers.get(assetId);
    if (!cover) return null;
    cover.users += 1;
    return cover.url;
  }

  // Trả URL dùng chung: nơi khác vừa đọc xong ảnh này thì bỏ bản đọc thứ hai.
  add(assetId: string, blob: Blob): string {
    const known = this.acquire(assetId);
    if (known !== null) return known;
    const url = URL.createObjectURL(blob);
    this.#covers.set(assetId, { url, users: 1 });
    return url;
  }

  // `keep`: màn đóng lại khi bìa đang hiện. Bìa cuộn khỏi tầm nhìn hay bị thay thì thu hồi ngay.
  release(assetId: string, keep: boolean): void {
    const cover = this.#covers.get(assetId);
    if (!cover) return;
    cover.users -= 1;
    if (cover.users > 0) return;
    if (!keep || this.#closed) {
      this.#drop(assetId, cover);
      return;
    }
    this.#covers.delete(assetId);
    this.#covers.set(assetId, cover);
    for (const [id, idle] of this.#covers) {
      if (this.#covers.size <= KEPT_COVERS) break;
      if (idle.users === 0) this.#drop(id, idle);
    }
  }

  close(): void {
    this.#closed = true;
    for (const [id, cover] of this.#covers)
      if (cover.users === 0) this.#drop(id, cover);
  }

  #drop(assetId: string, { url }: Cover): void {
    this.#covers.delete(assetId);
    URL.revokeObjectURL(url);
  }
}

export const coverMemory = (commands: AppCommands): CoverMemory =>
  vaultMemory(commands, "library.covers", (_folder, onclose) => {
    const covers = new CoverMemory();
    onclose(() => covers.close());
    return covers;
  });
