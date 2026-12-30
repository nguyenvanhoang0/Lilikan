// Chữ ý đang gõ và lượt ghi của nó trên kho thật (phiếu P-E29). Sống ngoài màn: rời Soạn thảo rồi quay lại thì chữ
// còn nguyên, đóng cửa sổ thì chữ còn lại thành một ý.
//   - ghi ý xong mới gắn, mỗi lệnh một `op_id`; gắn lỗi thì chỉ thử lại phần gắn;
//   - lượt mất phản hồi được gửi lại nguyên văn, chữ sửa sau đó đi bằng `idea_update` trên chính ý ấy.
import type { AppCommands } from "../../bridge/app-commands";
import { newOpId } from "../../bridge/commands";
import { isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";
import { showToast } from "../../shell/toast";
import type { IdeaCreateReq } from "../../types/gen/IdeaCreateReq";
import type { IdeaUpdateReq } from "../../types/gen/IdeaUpdateReq";
import type { IdeaUseAttachReq } from "../../types/gen/IdeaUseAttachReq";
import {
  registerPendingSave,
  type SaveOutcome,
} from "../../workspace/pending-saves";
import { answered, message } from "../ideas/idea-editor.svelte";
import { ideaText } from "./ideas";
import type { CapturePlace } from "./place";

interface Attach {
  readonly request: IdeaUseAttachReq;
  readonly label: string;
}

// Một lượt bấm lưu: giữ nơi chứa và đích của lúc bấm.
interface Job {
  readonly create: IdeaCreateReq;
  // Trống là bỏ dòng gắn.
  target: Pick<CapturePlace, "target_id" | "label"> | undefined;
  place: CapturePlace | undefined;
  // Lõi có thể đã ghi: phải gửi lại đúng lượt này trước.
  uncertain: boolean;
  created: boolean;
  update?: IdeaUpdateReq;
}

export interface Captured {
  readonly ideaId: string;
  // Tên nơi đã gắn; trống là không gắn, hoặc gắn chưa được.
  readonly target: string | undefined;
  readonly place: CapturePlace | undefined;
}

const isUncertain = (error: unknown): boolean =>
  !isAppError(error) ||
  error.code === "op.timeout" ||
  error.code === "internal.bug";

export class IdeaCapture {
  text = $state("");
  // Gắn sẵn vào nơi đang viết (chủ dự án 29/12 16:04); bỏ được trước khi lưu.
  link = $state(true);
  sending = $state(false);
  error = $state("");
  // Ý đã ghi mà gắn chưa được: chữ đã vào kho, chỉ còn phần gắn.
  unlinked = $state.raw<readonly Attach[]>([]);
  // Ô đang thấy trên màn, để biết lỗi lúc đóng cửa sổ có chỗ hiện chưa.
  visible = 0;

  #api: AppCommands;
  #done: () => void;
  #place: CapturePlace | undefined;
  #vault: string | null;
  #job: Job | undefined;
  #running: Promise<Captured | undefined> | undefined;
  #refused = false;
  #unregister: (() => void) | undefined;

  constructor(api: AppCommands, done: () => void) {
    this.#api = api;
    this.#done = done;
    this.#vault = api.vaultFolder();
  }

  // Nơi của ô đang mở. Chữ nhớ từ Chương trước đi theo Chương này.
  aim(place: CapturePlace | undefined): void {
    this.#sameVault();
    if (place) this.#place = place;
  }

  input(value: string): void {
    this.#sameVault();
    this.text = value;
    this.#track();
  }

  // Esc: bỏ chữ, và thôi thử lại phần gắn đang báo lỗi. Lượt đang gửi thì chờ kết quả đã.
  cancel(): boolean {
    if (this.sending) return false;
    this.text = "";
    this.error = "";
    this.link = true;
    this.unlinked = [];
    this.#job = undefined;
    this.#track();
    return true;
  }

  // Trả ý vừa ghi; `undefined` khi chưa ghi được, chữ còn nguyên và lỗi ở `error`.
  save(): Promise<Captured | undefined> {
    this.#sameVault();
    return this.#start(() => this.#write());
  }

  async retryLinks(): Promise<boolean> {
    await this.#start(() => this.#attachAll().then(() => undefined));
    return this.unlinked.length === 0;
  }

  #start(
    work: () => Promise<Captured | undefined>,
  ): Promise<Captured | undefined> {
    if (this.#running) return this.#running;
    this.sending = true;
    this.error = "";
    this.#running = work()
      .catch((cause: unknown) => {
        if (isAppError(cause) && cause.code === "module.off") this.#noteOff();
        this.error = message(cause);
        return undefined;
      })
      .finally(() => {
        this.sending = false;
        this.#running = undefined;
        this.#track();
      });
    this.#track();
    return this.#running;
  }

  async #write(): Promise<Captured | undefined> {
    const body = ideaText(this.text);
    if (body === undefined) return undefined;
    const job = await this.#jobFor(body);
    if (!job.created) {
      try {
        await answered(this.#api.ideaCreate(job.create));
      } catch (cause) {
        job.uncertain ||= isUncertain(cause);
        throw cause;
      }
      job.created = true;
    }
    const ideaId = job.create.op_id;
    if (job.update || body !== job.create.body)
      await this.#revise(job, ideaId, body);
    // Chữ đã vào kho: từ đây ô trống, phần gắn có đường thử lại riêng.
    this.#job = undefined;
    this.text = "";
    this.link = true;
    const { target } = job;
    if (target)
      this.unlinked = [
        ...this.unlinked,
        {
          request: {
            op_id: newOpId(),
            idea_id: ideaId,
            target_id: target.target_id,
          },
          label: target.label,
        },
      ];
    try {
      await this.#attachAll();
    } catch (cause) {
      if (isAppError(cause) && cause.code === "module.off") this.#noteOff();
      this.error = message(cause);
    }
    const left = this.unlinked.some(
      ({ request }) => request.idea_id === ideaId,
    );
    this.#done();
    return {
      ideaId,
      target: left ? undefined : target?.label,
      place: job.place,
    };
  }

  // Lượt lõi chắc chắn chưa ghi chỉ giữ `op_id` khi nội dung và nơi không đổi.
  async #jobFor(body: string): Promise<Job> {
    const place = this.#place;
    const target = this.link && place ? place : undefined;
    const scope_id = place?.scope_id ?? (await libraryOf(this.#api));
    const old = this.#job;
    if (
      old &&
      (old.uncertain ||
        old.created ||
        (old.create.body === body && old.create.scope_id === scope_id))
    ) {
      // Phần gắn chưa gửi nên theo dòng «Gắn vào» đang hiện; ý đã nằm ở Truyện khác thì giữ đích cũ.
      if (old.create.scope_id === scope_id) {
        old.target = target;
        old.place = place;
      }
      return old;
    }
    this.#job = {
      create: { op_id: newOpId(), scope_id, body },
      target,
      place,
      uncertain: false,
      created: false,
    };
    return this.#job;
  }

  async #revise(job: Job, idea_id: string, body: string): Promise<void> {
    // Lượt sửa mất phản hồi cũng gửi lại nguyên văn trước, rồi mới xét chữ mới hơn.
    for (;;) {
      if (!job.update) {
        const { idea } = await answered(this.#api.ideaGet({ idea_id }));
        if (idea.body === body) return;
        if (idea.revision_id === null)
          throw new Error("A captured idea has no revision");
        job.update = {
          op_id: newOpId(),
          idea_id,
          expected_rev: idea.revision_id,
          expected_title: idea.title,
          title: idea.title,
          body,
        };
      }
      const sent = job.update;
      try {
        await answered(this.#api.ideaUpdate(sent));
        job.update = undefined;
      } catch (cause) {
        if (!isUncertain(cause)) job.update = undefined;
        throw cause;
      }
      if (sent.body === body) return;
    }
  }

  async #attachAll(): Promise<void> {
    for (const link of this.unlinked) {
      await answered(this.#api.ideaUseAttach(link.request));
      this.unlinked = this.unlinked.filter((other) => other !== link);
    }
    this.#done();
  }

  // Tính năng vừa tắt ở nơi khác: ô và cột đọc lại.
  #noteOff(): void {
    this.#api.features.invalidate();
    this.#done();
  }

  // Đổi kho thì nơi và lượt ghi cũ không còn nghĩa; chữ thì giữ.
  #sameVault(): void {
    const vault = this.#api.vaultFolder();
    if (vault === this.#vault) return;
    this.#vault = vault;
    this.#place = undefined;
    this.#job = undefined;
    this.unlinked = [];
    this.error = "";
  }

  // Chỉ đăng ký ở cổng lưu chung khi còn việc, để đổi màn lúc ô trống vẫn đi ngay.
  #track(): void {
    const dirty =
      this.sending || this.text.trim() !== "" || this.unlinked.length > 0;
    if (dirty) {
      this.#unregister ??= registerPendingSave((closing) =>
        this.#drain(closing),
      );
      return;
    }
    this.#unregister?.();
    this.#unregister = undefined;
    this.#refused = false;
  }

  // Đổi màn: chờ lượt đang gửi, còn chữ đang nhớ thì giữ trong phiên. Đóng cửa sổ: chữ thành ý kèm gắn.
  async #drain(closing: boolean): Promise<SaveOutcome> {
    const focused = globalThis.document.activeElement;
    let kept = true;
    if (this.#running) {
      await this.#running;
      kept = this.error === "";
    }
    if (closing) {
      this.#sameVault();
      if (this.text.trim() !== "") await this.save();
      else if (this.unlinked.length > 0) await this.retryLinks();
      kept = this.text.trim() === "" && this.unlinked.length === 0;
    }
    if (kept) return "done";
    if (this.visible === 0) showToast({ message: this.#problem() });
    else if (
      focused instanceof HTMLElement &&
      globalThis.document.activeElement === globalThis.document.body
    )
      focused.focus();
    if (closing && this.#refused) return "ask";
    if (closing) this.#refused = true;
    return "blocked";
  }

  #problem(): string {
    return this.unlinked.length > 0
      ? t("idea_capture.live.unlinked")
      : t("idea_capture.live.unsaved", { problem: this.error });
  }
}

const libraries = new WeakMap<
  AppCommands,
  { readonly vault: string | null; readonly id: string }
>();

// Mã Thư viện của kho đang mở: nơi chứa ý khi bản thảo không thuộc Truyện nào.
export async function libraryOf(api: AppCommands): Promise<string> {
  const vault = api.vaultFolder();
  const known = libraries.get(api);
  if (known?.vault === vault) return known.id;
  const { library_id } = await answered(
    api.ideaList({ archived: false, limit: 1 }),
  );
  if (library_id === null) throw new Error("idea_list returned no library_id");
  libraries.set(api, { vault, id: library_id });
  return library_id;
}
