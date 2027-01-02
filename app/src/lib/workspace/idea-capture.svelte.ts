// Chữ ý đang gõ và lượt ghi của nó trên kho thật (phiếu P-E29, P-F11). Sống ngoài màn: rời màn rồi quay lại thì chữ
// còn nguyên, đóng cửa sổ thì chữ còn lại thành một ý. Mỗi kho giữ riêng chữ, nơi chứa và lượt chưa rõ của mình.
//   - ghi ý xong mới gắn, mỗi lệnh một `op_id`; gắn lỗi thì chỉ thử lại phần gắn;
//   - lượt mất phản hồi được gửi lại nguyên văn, chữ sửa sau đó đi bằng `idea_update` trên chính ý ấy.
import type { AppCommands } from "../bridge/app-commands";
import { newOpId } from "../bridge/commands";
import { isAppError } from "../bridge/gen/commands";
import { t } from "../i18n/translate";
import { showToast } from "../shell/toast";
import type { IdeaCreateReq } from "../types/gen/IdeaCreateReq";
import type { IdeaUpdateReq } from "../types/gen/IdeaUpdateReq";
import type { IdeaUseAttachReq } from "../types/gen/IdeaUseAttachReq";
import { ideaText } from "./idea-text";
import { answered, mayBeWritten, message } from "./idea-writes";
import {
  registerPendingSave,
  type LeaveReason,
  type SaveOutcome,
} from "./pending-saves";

// Nơi chứa của ý, và đích gắn khi ô ghi nằm cạnh một bản văn.
export interface CapturePlace {
  readonly scope_id: string;
  // Tên nơi chứa, để báo khi ý không gắn vào đâu.
  readonly scope_label: string;
  readonly target?: { readonly target_id: string; readonly label: string };
}

interface Attach {
  readonly request: IdeaUseAttachReq;
  readonly label: string;
}

// Một lượt bấm lưu: giữ nơi chứa và đích của lúc bấm.
interface Job {
  readonly create: IdeaCreateReq;
  // Trống là bỏ dòng gắn.
  target: CapturePlace["target"];
  place: CapturePlace | undefined;
  // Lõi có thể đã ghi: phải gửi lại đúng lượt này trước.
  uncertain: boolean;
  created: boolean;
  update?: IdeaUpdateReq;
  updateUncertain?: boolean;
}

export interface Captured {
  readonly ideaId: string;
  // Tên nơi đã gắn; trống là không gắn, hoặc gắn chưa được.
  readonly target: string | undefined;
  readonly place: CapturePlace | undefined;
}

// Phần của một kho. Đổi kho thì chữ, nơi chứa và lượt chưa rõ ở lại đây, quay lại kho cũ thì còn (P-F11).
class Slot {
  text = $state("");
  // Gắn sẵn vào nơi đang viết (chủ dự án 29/12 16:04); bỏ được trước khi lưu.
  link = $state(true);
  error = $state("");
  // Ý đã ghi mà gắn chưa được: chữ đã vào kho, chỉ còn phần gắn.
  unlinked = $state.raw<readonly Attach[]>([]);
  place = $state.raw<CapturePlace>();
  // Lượt trước có thể đã vào kho ở nơi chứa cũ.
  uncertain = $state(false);
  job: Job | undefined;
  // Chữ của lượt đang ghi; trống khi không ghi.
  sent: string | undefined;
  // Tác giả đã xóa hết hay thay hết chữ đã gửi: chữ trong ô là của ý kế tiếp, không phải chỗ sửa của ý đang ghi.
  restarted = false;

  get dirty(): boolean {
    return this.text.trim() !== "" || this.unlinked.length > 0;
  }

  clear(): void {
    this.text = "";
    this.error = "";
    this.link = true;
    this.unlinked = [];
    this.uncertain = false;
    this.job = undefined;
  }
}

// Phần gõ thêm trong lúc lượt ghi đang chạy (phiếu P-F45, hàng 21). `undefined` khi chữ đã gửi bị sửa chứ không chỉ
// được thêm vào, ví dụ bộ gõ vừa đặt dấu cho từ cuối.
function typedSince({
  sent: sentText = "",
  text: nowText,
  restarted,
}: Slot): string | undefined {
  if (restarted) return nowText;
  const sent = Array.from(sentText);
  const now = Array.from(nowText);
  const most = Math.min(sent.length, now.length);
  let head = 0;
  while (head < most && sent[head] === now[head]) head += 1;
  let tail = 0;
  while (tail < most - head && sent.at(-1 - tail) === now.at(-1 - tail))
    tail += 1;
  return head + tail < sent.length
    ? undefined
    : now.slice(head, now.length - tail).join("");
}

export class IdeaCapture {
  sending = $state(false);
  // Ô đang thấy trên màn, để biết lỗi lúc đóng cửa sổ có chỗ hiện chưa.
  visible = 0;

  #api: AppCommands;
  #done: () => void;
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Sổ tra theo kho, giao diện chỉ đọc `#slot`.
  #slots = new Map<string | null, Slot>();
  #slot: Slot = $state.raw(new Slot());
  #running: Promise<Captured | undefined> | undefined;
  #refused = false;
  // Từ đang ghép trong ô: chưa thay chữ của ô, kẻo bộ gõ mất từ.
  #composition: { ended: Promise<void>; end: () => void } | undefined;
  #unregister: (() => void) | undefined;

  constructor(api: AppCommands, done: () => void) {
    this.#api = api;
    this.#done = done;
    this.#slots.set(api.vaultFolder(), this.#slot);
  }

  get text(): string {
    return this.#slot.text;
  }

  get link(): boolean {
    return this.#slot.link;
  }

  set link(value: boolean) {
    this.#slot.link = value;
  }

  get error(): string {
    return this.#slot.error;
  }

  get unlinked(): readonly Attach[] {
    return this.#slot.unlinked;
  }

  get place(): CapturePlace | undefined {
    return this.#slot.place;
  }

  // Nơi chứa không đổi được nữa: ý có thể đã nằm ở đó.
  get uncertain(): boolean {
    return this.#slot.uncertain;
  }

  // Nơi của ô đang mở. Chữ nhớ từ Chương trước đi theo Chương này.
  aim(place: CapturePlace | undefined): void {
    const slot = this.#enter();
    if (place) slot.place = place;
  }

  input(value: string): void {
    const slot = this.#enter();
    slot.text = value;
    if (slot.sent !== undefined) {
      if (value.trim() === "") slot.restarted = true;
      // Hoàn tác về đúng chữ đã gửi.
      else if (value === slot.sent) slot.restarted = false;
    }
    this.#track();
  }

  // Ô sắp thay toàn bộ chữ đang có, ví dụ chọn hết rồi gõ.
  replacing(): void {
    const slot = this.#enter();
    if (slot.sent !== undefined) slot.restarted = true;
  }

  composing(active: boolean): void {
    this.#composition?.end();
    this.#composition = undefined;
    if (!active) return;
    let end = (): void => undefined;
    const ended = new Promise<void>((resolve) => (end = resolve));
    this.#composition = { ended, end };
  }

  // Esc: bỏ chữ, và thôi thử lại phần gắn đang báo lỗi. Lượt đang gửi thì chờ kết quả đã.
  cancel(): boolean {
    if (this.sending) return false;
    this.#enter().clear();
    this.#track();
    return true;
  }

  // Trả ý vừa ghi; `undefined` khi chưa ghi được, chữ còn nguyên và lỗi ở `error`.
  save(): Promise<Captured | undefined> {
    return this.#start(async (slot) => {
      slot.sent = slot.text;
      slot.restarted = false;
      try {
        return await this.#write(slot);
      } catch (cause) {
        // Chữ đã gửi chưa chắc vào kho mà tác giả đã viết ý khác đè lên: trả nó lại trước phần mới.
        await this.#composition?.ended;
        if (slot.restarted)
          slot.text = [slot.sent, slot.text]
            .filter((part) => part.trim() !== "")
            .join("\n");
        throw cause;
      } finally {
        slot.sent = undefined;
      }
    });
  }

  async retryLinks(): Promise<boolean> {
    await this.#start((slot) => this.#attachAll(slot).then(() => undefined));
    return this.unlinked.length === 0;
  }

  #start(
    work: (slot: Slot) => Promise<Captured | undefined>,
  ): Promise<Captured | undefined> {
    if (this.#running) return this.#running;
    // Lượt đang chạy ghi kết quả vào phần của kho lúc bấm.
    const slot = this.#enter();
    this.sending = true;
    slot.error = "";
    this.#running = work(slot)
      .catch((cause: unknown) => {
        if (isAppError(cause) && cause.code === "module.off") this.#noteOff();
        slot.error = message(cause);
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

  async #write(slot: Slot): Promise<Captured | undefined> {
    let body = ideaText(slot.text);
    if (body === undefined) return undefined;
    const job = await this.#jobFor(slot, body);
    if (!job.created) {
      try {
        await answered(this.#api.ideaCreate(job.create));
      } catch (cause) {
        job.uncertain = mayBeWritten(cause, job.uncertain);
        slot.uncertain = job.uncertain;
        throw cause;
      }
      job.created = true;
      slot.uncertain = true;
    }
    const ideaId = job.create.op_id;
    if (job.update || body !== job.create.body)
      await this.#revise(job, ideaId, body);
    // Chữ vừa gửi bị sửa trong lúc ghi thì ý nhận luôn chỗ sửa; chữ gõ thêm, hay chữ của ý kế tiếp, thì ở lại ô.
    await this.#composition?.ended;
    let rest = typedSince(slot);
    while (rest === undefined) {
      slot.sent = slot.text;
      body = ideaText(slot.sent);
      if (body === undefined) break;
      await this.#revise(job, ideaId, body);
      await this.#composition?.ended;
      rest = typedSince(slot);
    }
    // Chữ đã vào kho: từ đây phần gắn có đường thử lại riêng.
    const { target } = job;
    const unlinked = target
      ? [
          ...slot.unlinked,
          {
            request: {
              op_id: newOpId(),
              idea_id: ideaId,
              target_id: target.target_id,
            },
            label: target.label,
          },
        ]
      : slot.unlinked;
    slot.clear();
    if (rest !== undefined && ideaText(rest) !== undefined) slot.text = rest;
    slot.unlinked = unlinked;
    try {
      await this.#attachAll(slot);
    } catch (cause) {
      if (isAppError(cause) && cause.code === "module.off") this.#noteOff();
      slot.error = message(cause);
    }
    const left = slot.unlinked.some(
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
  async #jobFor(slot: Slot, body: string): Promise<Job> {
    const { place, job: old } = slot;
    const target = slot.link ? place?.target : undefined;
    const scope_id = place?.scope_id ?? (await libraryOf(this.#api));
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
    return (slot.job = {
      create: { op_id: newOpId(), scope_id, body },
      target,
      place,
      uncertain: false,
      created: false,
    });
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
        job.updateUncertain = false;
      } catch (cause) {
        job.updateUncertain = mayBeWritten(cause, !!job.updateUncertain);
        if (!job.updateUncertain) job.update = undefined;
        throw cause;
      }
      if (sent.body === body) return;
    }
  }

  // Một đích bị từ chối không giữ chân các ý còn lại: thử hết rồi mới báo lỗi đầu tiên (phiếu P-F45, hàng 15).
  async #attachAll(slot: Slot): Promise<void> {
    const failures: unknown[] = [];
    for (const link of slot.unlinked) {
      try {
        await answered(this.#api.ideaUseAttach(link.request));
        slot.unlinked = slot.unlinked.filter((other) => other !== link);
      } catch (cause) {
        failures.push(cause);
      }
    }
    this.#done();
    if (failures.length > 0) throw failures[0];
  }

  // Tính năng vừa tắt ở nơi khác: ô và cột đọc lại.
  #noteOff(): void {
    this.#api.features.invalidate();
    this.#done();
  }

  // Sang phần của kho đang mở.
  #enter(): Slot {
    const vault = this.#api.vaultFolder();
    let slot = this.#slots.get(vault);
    if (!slot) this.#slots.set(vault, (slot = new Slot()));
    this.#slot = slot;
    return slot;
  }

  #anyDirty(): boolean {
    return Array.from(this.#slots.values()).some(({ dirty }) => dirty);
  }

  // Chỉ đăng ký ở cổng lưu chung khi còn việc, để đổi màn lúc ô trống vẫn đi ngay. Chữ của kho khác cũng là việc:
  // quay lại kho đó rồi đóng cửa sổ mà chưa mở ô thì chữ vẫn phải thành ý.
  #track(): void {
    if (this.sending || this.#anyDirty()) {
      this.#unregister ??= registerPendingSave(
        (closing, reason) => this.#drain(closing, reason),
        { discard: () => this.#discard() },
      );
      return;
    }
    this.#unregister?.();
    this.#unregister = undefined;
    this.#refused = false;
  }

  // Tác giả chọn bỏ lúc đổi kho. Chữ của kho khác vẫn nằm lại ở kho đó.
  #discard(): void {
    this.#enter().clear();
    this.#track();
  }

  // Đổi màn: chờ lượt đang gửi, còn chữ đang nhớ thì giữ trong phiên. Đóng cửa sổ, đổi kho: chữ thành ý kèm gắn.
  async #drain(closing: boolean, reason: LeaveReason): Promise<SaveOutcome> {
    const focused = globalThis.document.activeElement;
    const slot = this.#enter();
    let kept = true;
    if (this.#running) {
      await this.#running;
      kept = this.error === "";
    }
    if (closing) {
      if (this.text.trim() !== "") await this.save();
      else if (this.unlinked.length > 0) await this.retryLinks();
      kept = !slot.dirty;
    }
    if (kept) {
      // Chữ của kho khác không ghi được vào kho đang mở: đóng là mất, nên hỏi.
      return reason === "window" && this.#anyDirty() ? "ask" : "done";
    }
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
      ? t("workspace.idea.unlinked")
      : t("workspace.idea.unsaved", { problem: this.error });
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
