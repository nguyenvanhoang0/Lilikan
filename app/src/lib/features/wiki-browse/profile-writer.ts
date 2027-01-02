// Lượt ghi của một hồ sơ Wiki (phiếu P-E05): xếp hàng từng lượt, đọc lại từ lõi sau khi ghi, và Hoàn tác. Không gắn
// với màn nào, vì nút Hoàn tác trong thông báo còn bấm được khi đã rời trang hồ sơ.
import type { AppCommands } from "../../bridge/app-commands";
import { isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";
import { showToast } from "../../shell/toast";
import type { OpId } from "../../types/gen/OpId";
import type { ScopeTarget } from "../../types/gen/ScopeTarget";
import type { WikiProfileCopyRes } from "../../types/gen/WikiProfileCopyRes";
import type { WikiProfileGetRes } from "../../types/gen/WikiProfileGetRes";
import type { WikiProfileRenamePreviewRes } from "../../types/gen/WikiProfileRenamePreviewRes";
import { writeOutside } from "../../workspace/outside-write";
import {
  errorText,
  isWikiOff,
  publishProfile,
  scopeOf,
  session,
  type WikiSession,
} from "./live";
import { behindLine, formatCount, type RenamePlan } from "./rename-plan";
import { PendingOp } from "../../bridge/pending-op";
import { tagKey } from "../../bridge/tag-key";

export interface StoryChoice {
  readonly id: string;
  readonly label: string;
}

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

  // Phạm vi có thể đang tắt Wiki khi lõi từ chối; lượt đưa sang Truyện khác thì là Truyện đó.
  get #owner(): ScopeTarget {
    return scopeOf(this.#profile.scope_id, this.#profile.shared);
  }

  // Chờ lượt trước của cùng hồ sơ xong, dù đạt hay lỗi.
  async #inTurn<T>(
    run: () => Promise<T>,
    scope: ScopeTarget = this.#owner,
  ): Promise<T> {
    const { writes } = this.#session;
    const previous = writes.get(this.id) ?? Promise.resolve();
    const turn = previous.then(run, run);
    writes.set(this.id, turn);
    try {
      return await turn;
    } catch (error) {
      if (isWikiOff(error)) this.#commands.features.invalidate(scope);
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
    scope?: ScopeTarget,
  ): Promise<T> {
    const result = await this.#inTurn(
      () => ops.run(key, (op) => send(this.#commands, op)),
      scope,
    );
    await this.refresh();
    return result;
  }

  previewRename(replaced_name?: string): Promise<WikiProfileRenamePreviewRes> {
    return this.#commands.wikiProfileRenamePreview({
      profile_id: this.id,
      ...(replaced_name === undefined ? {} : { replaced_name }),
    });
  }

  // Tên và chữ trong bài đổi cùng một lượt ở lõi. Chương đang mở ở Soạn thảo phải lưu trước và mở lại sau.
  async rename(ops: PendingOp, plan: RenamePlan): Promise<Announce> {
    const { title, old, textOnly, keepOld, places, left } = plan;
    const req = {
      profile_id: this.id,
      title,
      ...(textOnly ? { replaced_name: old } : {}),
      ...(keepOld ? {} : { keep_old_name: false }),
      ...(places.length > 0 ? { places } : {}),
    };
    let done: OpId | undefined;
    const send = () =>
      this.write(ops, `rename:${JSON.stringify(req)}`, (commands, op_id) => {
        done = op_id;
        return commands.wikiProfileRename({ op_id, ...req });
      });
    const { replaced, main_behind } = await (places.length > 0
      ? writeOutside(send, ({ docs }) => docs)
      : send());
    const key = textOnly
      ? "text_replaced"
      : replaced > 0
        ? "renamed_replaced"
        : "renamed";
    const message = [
      t(`wiki_browse.toast.${key}`, {
        old,
        new: title,
        count: formatCount(replaced),
      }),
      left !== undefined && left > 0
        ? t("wiki_browse.toast.renamed_left", {
            old,
            count: formatCount(left),
          })
        : "",
      behindLine(main_behind, old) ?? "",
    ];
    return this.#announce(
      message.filter((line) => line !== "").join(" "),
      this.#undoRename(done as OpId, plan, replaced > 0),
      // Chưa đọc được danh sách thì chưa biết còn chỗ nào, nên vẫn mời (ca 3c).
      left !== 0 ? () => this.replaceRest(old) : undefined,
      t("wiki_browse.toast.replace_rest"),
    );
  }

  #undoRename(target_op_id: OpId, plan: RenamePlan, changedText: boolean) {
    const ops = new PendingOp();
    const { old, textOnly } = plan;
    return async () => {
      const send = () =>
        this.write(ops, "back", (commands, op_id) =>
          commands.wikiProfileRenameUndo({ op_id, target_op_id }),
        );
      const { restored, kept } = await (changedText
        ? writeOutside(send, ({ docs }) => docs)
        : send());
      const key = textOnly
        ? "text_undone"
        : restored > 0
          ? "rename_undone_replaced"
          : "rename_undone";
      const message = [
        t(`wiki_browse.toast.${key}`, { old, count: formatCount(restored) }),
        kept > 0
          ? t("wiki_browse.toast.rename_undone_kept", {
              count: formatCount(kept),
            })
          : "",
      ];
      showToast({ message: message.filter((line) => line !== "").join(" ") });
    };
  }

  // Trang hồ sơ đang mở thì hộp mở ngay; đã sang màn khác thì về trang đó rồi mở.
  replaceRest(old: string): void {
    const { watchers } = this.#session;
    for (const watcher of watchers)
      if (watcher.onreplace?.(this.id, old)) return;
    this.#session.replacing = { id: this.id, old };
    this.#commands.navigate({
      page: "feature",
      id: "wiki-profile",
      params: new URLSearchParams({ id: this.id }),
    });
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

  // Dùng hồ sơ Dùng chung trong một Truyện, hoặc thôi dùng (phiếu P-F16). Hoàn tác là lượt ngược lại.
  async setShared(
    ops: PendingOp,
    story: StoryChoice,
    shared: boolean,
  ): Promise<Announce> {
    await this.#sendShared(ops, story, shared);
    const undo = new PendingOp();
    return this.#announce(this.#sharedText(story, shared), async () => {
      await this.#sendShared(undo, story, !shared);
      showToast({ message: this.#sharedText(story, !shared) });
    });
  }

  #sharedText(story: StoryChoice, shared: boolean): string {
    return t(`wiki_browse.toast.${shared ? "shared" : "unshared"}`, {
      name: this.#profile.title,
      story: story.label,
    });
  }

  async #sendShared(
    ops: PendingOp,
    story: StoryChoice,
    shared: boolean,
  ): Promise<void> {
    await this.write(
      ops,
      `${shared ? "share" : "unshare"}:${story.id}`,
      (commands, op_id) =>
        (shared ? commands.wikiProfileShare : commands.wikiProfileUnshare)({
          op_id,
          profile_id: this.id,
          story_id: story.id,
        }),
      scopeOf(story.id, false),
    );
  }

  // Bản sao vào danh sách đang nhớ ngay khi có; bản này không đổi.
  async copy(ops: PendingOp, story: StoryChoice): Promise<WikiProfileCopyRes> {
    const result = await this.#inTurn(
      () =>
        ops.run(`copy:${story.id}`, (op_id) =>
          this.#commands.wikiProfileCopy({
            op_id,
            profile_id: this.id,
            story_id: story.id,
          }),
        ),
      scopeOf(story.id, false),
    );
    if (!this.#stale) void publishProfile(this.#commands, result.profile_id);
    return result;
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
    viewLabel?: string,
  ): Announce {
    return () => {
      if (this.#stale) return;
      showToast({
        message,
        onundo: () => this.#attempt(undo),
        ...(onview ? { onview } : {}),
        ...(onview && viewLabel ? { viewLabel } : {}),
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
