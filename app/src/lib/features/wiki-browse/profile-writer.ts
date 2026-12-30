// Lượt ghi của một hồ sơ Wiki (phiếu P-E05): xếp hàng từng lượt, đọc lại từ lõi sau khi ghi, và Hoàn tác. Không gắn
// với màn nào, vì nút Hoàn tác trong thông báo còn bấm được khi đã rời trang hồ sơ.
import type { AppCommands } from "../../bridge/app-commands";
import { isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";
import { showToast } from "../../shell/toast";
import type { OpId } from "../../types/gen/OpId";
import type { WikiProfileGetRes } from "../../types/gen/WikiProfileGetRes";
import {
  errorText,
  isWikiOff,
  publishProfile,
  scopeOf,
  session,
  type WikiSession,
} from "./live";
import { PendingOp } from "../../bridge/pending-op";
import { tagKey } from "../../bridge/tag-key";

const archiveHref = (id: string) =>
  "#/p/archive?" + new URLSearchParams({ focus: id }).toString();

// Việc hiện thông báo, chạy khi hộp đã đóng để nút Hoàn tác trả focus đúng chỗ.
export type Announce = () => void;

export class ProfileWriter {
  readonly id: string;
  readonly #commands: AppCommands;
  readonly #session: WikiSession;
  readonly #profile: WikiProfileGetRes;

  constructor(commands: AppCommands, profile: WikiProfileGetRes) {
    this.id = profile.id;
    this.#commands = commands;
    this.#session = session(commands);
    this.#profile = profile;
  }

  // Đã đổi kho thì hồ sơ này không còn để ghi hay vẽ.
  get #stale(): boolean {
    return this.#commands.vaultFolder() !== this.#session.folder;
  }

  // Chờ lượt trước của cùng hồ sơ xong, dù đạt hay lỗi.
  async #inTurn<T>(run: () => Promise<T>): Promise<T> {
    const { writes } = this.#session;
    const previous = writes.get(this.id) ?? Promise.resolve();
    const turn = previous.then(run, run);
    writes.set(this.id, turn);
    try {
      return await turn;
    } catch (error) {
      if (isWikiOff(error)) {
        const { scope_id, shared } = this.#profile;
        this.#commands.features.invalidate(scopeOf(scope_id, shared));
      }
      throw error;
    } finally {
      if (writes.get(this.id) === turn) writes.delete(this.id);
    }
  }

  refresh(): Promise<WikiProfileGetRes | undefined> {
    if (this.#stale) return Promise.resolve(undefined);
    return publishProfile(this.#commands, this.id);
  }

  // Ghi rồi đọc lại. Lỗi ghi ném nguyên ra cho nơi gọi.
  async write<T>(
    ops: PendingOp,
    key: string,
    send: (commands: AppCommands, op_id: OpId) => Promise<T>,
  ): Promise<T> {
    const result = await this.#inTurn(() =>
      ops.run(key, (op) => send(this.#commands, op)),
    );
    await this.refresh();
    return result;
  }

  async rename(ops: PendingOp, title: string): Promise<Announce> {
    const { title: old, aliases } = this.#profile;
    // Tên mới vốn là tên khác thì lõi tự đưa nó về Tên khác khi đổi lại, nên không gỡ.
    const keepsNew = aliases.some(({ text }) => text === title);
    await this.write(ops, `rename:${title}`, (commands, op_id) =>
      commands.wikiProfileRename({ op_id, profile_id: this.id, title }),
    );
    return this.#announce(
      t("wiki_browse.toast.renamed", { old, new: title }),
      this.#undoRename(old, title, keepsNew),
    );
  }

  #undoRename(old: string, title: string, keepsNew: boolean) {
    const ops = new PendingOp();
    const { id } = this;
    return async () => {
      const dropped = await this.#inTurn(async () => {
        await ops.run("back", (op_id) =>
          this.#commands.wikiProfileRename({
            op_id,
            profile_id: id,
            title: old,
          }),
        );
        if (keepsNew) return true;
        try {
          const { aliases } = await this.#commands.wikiProfileGet({
            profile_id: id,
          });
          // Lõi so tên khi đổi tên bằng đúng chữ, không bỏ dấu.
          const added = aliases.find(({ text }) => text === title);
          if (added)
            await this.#commands.wikiAliasRemove({
              op_id: crypto.randomUUID() as OpId,
              profile_id: id,
              name_id: added.id,
            });
          return true;
        } catch {
          return false;
        }
      });
      await this.refresh();
      showToast({
        message: dropped
          ? t("wiki_browse.toast.rename_undone", { old })
          : t("wiki_browse.toast.rename_undone_left", { name: title }),
      });
    };
  }

  // Lõi tự dùng lại tag cùng tên của phạm vi, nên gửi tên là đủ cho cả tạo mới lẫn chọn tag đang có.
  async addTag(ops: PendingOp, name: string): Promise<void> {
    await this.#setTag(ops, name, true);
  }

  #setTag(ops: PendingOp, name: string, linked: boolean): Promise<unknown> {
    return this.write(
      ops,
      `${linked ? "tag" : "untag"}:${tagKey(name)}`,
      (commands, op_id) =>
        commands.wikiProfileTagSet({
          op_id,
          profile_id: this.id,
          name,
          linked,
        }),
    );
  }

  attachTag(name: string): void {
    const ops = new PendingOp();
    this.#attempt(() => this.addTag(ops, name));
  }

  removeTag(name: string): void {
    const ops = new PendingOp();
    this.#attempt(async () => {
      await this.#setTag(ops, name, false);
      const undo = new PendingOp();
      this.#announce(
        t("wiki_browse.toast.tag_removed", {
          tag: name,
          name: this.#profile.title,
        }),
        () => this.addTag(undo, name),
      )();
    });
  }

  async archive(ops: PendingOp): Promise<Announce> {
    await this.#move(ops, true);
    const undo = new PendingOp();
    return this.#announce(
      t("wiki_browse.toast.archived", { name: this.#profile.title }),
      async () => {
        await this.#move(undo, false);
        this.#tellRestored();
      },
      // Trang Lưu trữ tô hàng này; nhãn nút là mặc định của thông báo.
      () => (globalThis.location.hash = archiveHref(this.id)),
    );
  }

  restore(): void {
    const ops = new PendingOp();
    this.#attempt(async () => {
      await this.#move(ops, false);
      this.#tellRestored();
    });
  }

  #tellRestored(): void {
    showToast({
      message: t("wiki_browse.toast.restored", { name: this.#profile.title }),
    });
  }

  // Lõi từ chối vì hồ sơ đã ở đúng trạng thái đích, ví dụ lượt trước mất phản hồi, thì coi là xong.
  async #move(ops: PendingOp, archived: boolean): Promise<void> {
    try {
      await this.write(ops, archived ? "archive" : "restore", (commands, op) =>
        (archived ? commands.wikiProfileArchive : commands.wikiProfileRestore)({
          op_id: op,
          profile_id: this.id,
        }),
      );
    } catch (error) {
      const settled =
        isAppError(error) &&
        (error.code === "conflict.state" ||
          error.code === "notfound.archived") &&
        (await this.refresh())?.archived === archived;
      if (!settled) throw error;
    }
  }

  #announce(
    message: string,
    undo: () => Promise<void>,
    onview?: () => void,
  ): Announce {
    return () => {
      if (this.#stale) return;
      showToast({
        message,
        onundo: () => this.#attempt(undo),
        ...(onview ? { onview } : {}),
      });
    };
  }

  // Việc chạy từ thông báo không có hộp để hiện lỗi: báo lỗi kèm Thử lại, gửi lại đúng lượt cũ.
  #attempt(run: () => Promise<void>): void {
    if (this.#stale) return;
    run().catch((error: unknown) => {
      if (this.#stale) return;
      showToast({
        message: errorText(error),
        viewLabel: t("wiki_browse.retry"),
        onview: () => this.#attempt(run),
      });
    });
  }
}
