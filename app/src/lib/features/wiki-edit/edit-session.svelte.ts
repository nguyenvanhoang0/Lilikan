// Phiên soạn một hồ sơ Wiki trên kho thật (phiếu P-E31): xếp hàng lượt ghi, hiện trước thay đổi của mục, và giữ các ô
// của trường. Không gắn với màn nào, vì Hoàn tác trong thông báo còn bấm được khi đã rời trang.
import { SvelteMap } from "svelte/reactivity";
import type { AppCommands } from "../../bridge/app-commands";
import { answered } from "../../bridge/deadline";
import { PendingOp } from "../../bridge/pending-op";
import { t } from "../../i18n/translate";
import { showToast } from "../../shell/toast";
import type { OpId } from "../../types/gen/OpId";
import type { WikiDefinition } from "../../types/gen/WikiDefinition";
import type { WikiFieldSuggestion } from "../../types/gen/WikiFieldSuggestion";
import type { WikiOption } from "../../types/gen/WikiOption";
import type { WikiProfileGetRes } from "../../types/gen/WikiProfileGetRes";
import type { WikiProfileListItem } from "../../types/gen/WikiProfileListItem";
import type { WikiProfileSection } from "../../types/gen/WikiProfileSection";
import type { WikiValueKind } from "../../types/gen/WikiValueKind";
import { EditCell, numberProblem } from "./edit-cell.svelte";
import {
  cellValue,
  childrenOf,
  errorText,
  hasCode,
  inputOf,
  projectProfile,
  rootsOf,
  scopeOf,
} from "./live-profile";
import type { ProfileEdit, WikiProfile, WritingMode } from "./profile";

export interface FieldRow {
  readonly attributeId: string;
  readonly section: string;
  readonly code: string;
  readonly name: string;
  // Trống khi không xác định được kiểu: chỉ hiện, không sửa.
  readonly kind: WikiValueKind | null;
  readonly unit: string | null;
  readonly cell: EditCell;
}

export interface NewField {
  readonly name: string;
  readonly kind: WikiValueKind;
  readonly unit: string | null;
  readonly options: readonly string[];
}

interface Step {
  readonly update: ProfileEdit;
  // Đã ghi, chờ bản đọc lại thay cho phần hiện trước.
  done: boolean;
}

type Send = (opId: OpId) => Promise<unknown>;

// Cách soạn nhớ trong lần mở app. Mở đầu ở Điền trường vì Bản thảo chưa có bài để viết (P-E53 đổi lại).
const modes = new SvelteMap<string, WritingMode>();

const sameList = (a: readonly string[], b: readonly string[]) =>
  a.length === b.length && a.every((item, i) => item === b[i]);

export class EditSession {
  readonly id: string;
  readonly summary: EditCell;
  // Tên của lựa chọn và hồ sơ đích, theo ID.
  readonly labels = new SvelteMap<string, string>();
  readonly options = new SvelteMap<string, readonly WikiOption[]>();
  read = $state.raw() as WikiProfileGetRes;
  rows = $state.raw<readonly FieldRow[]>([]);
  definitions = $state.raw<readonly WikiDefinition[]>([]);
  suggestions = $state.raw<readonly WikiFieldSuggestion[]>([]);
  // Lõi vừa trả `module.off`.
  off = $state(false);
  readonly #commands: AppCommands;
  readonly #folder: string | null;
  #steps = $state.raw<readonly Step[]>([]);
  #tail: Promise<unknown> = Promise.resolve();
  #rereading = false;
  // Đã gửi lượt thêm hay xóa hàng mà chưa đọc lại, nên vị trí trong `read` có thể đã cũ.
  #placesStale = false;

  readonly profile: WikiProfile = $derived(
    this.#steps.reduce(
      (profile, { update }) => update(profile),
      projectProfile(this.read, modes.get(this.read.id) ?? "fields"),
    ),
  );

  constructor(commands: AppCommands, read: WikiProfileGetRes) {
    this.#commands = commands;
    this.#folder = commands.vaultFolder();
    this.id = read.id;
    this.summary = this.#summaryCell(read.summary ?? "");
    this.#adopt(read);
  }

  get #stale(): boolean {
    return this.#commands.vaultFolder() !== this.#folder;
  }

  get #cells(): EditCell[] {
    return [this.summary, ...this.rows.map(({ cell }) => cell)];
  }

  // Tên các ô còn chữ chưa lưu.
  get unsaved(): string[] {
    return [
      ...(this.summary.dirty ? [t("wiki_edit.live.summary")] : []),
      ...this.rows.filter(({ cell }) => cell.dirty).map(({ name }) => name),
    ];
  }

  discard(): void {
    for (const cell of this.#cells) cell.discard();
  }

  // Lưu mọi ô đang gõ và chờ các lượt ghi đang chạy.
  async settle(): Promise<boolean> {
    const saved = await Promise.all(this.#cells.map((cell) => cell.flush()));
    await this.#tail;
    return saved.every(Boolean);
  }

  // Mỗi lúc một lượt, đúng thứ tự tác giả làm, để trường của mục vừa thêm được ghi sau mục.
  #inTurn<T>(run: () => Promise<T>): Promise<T> {
    const turn = this.#tail.then(() => {
      if (this.#stale) throw new Error("vault changed");
      return run();
    });
    this.#tail = turn.catch(() => undefined);
    return turn;
  }

  async #guard<T>(run: () => Promise<T>): Promise<T> {
    try {
      return await run();
    } catch (error) {
      if (hasCode(error, "module.off")) {
        this.off = true;
        this.#commands.features.invalidate(scopeOf(this.read));
      }
      throw error;
    }
  }

  async #load(): Promise<void> {
    const read = this.#commands.wikiProfileGet({ profile_id: this.id });
    this.#adopt(await answered("wikiProfileGet", read));
  }

  // Đã ghi xong mà chưa đọc lại được: giữ phần đang hiện và cho đọc lại.
  #reload = async (): Promise<void> => {
    try {
      await this.#load();
    } catch (error) {
      this.report(error, () => {
        this.#reloadLater();
      });
    }
  };

  // Nhiều ô lưu liền nhau chỉ cần đọc lại một lần.
  #reloadLater(): void {
    if (this.#rereading) return;
    this.#rereading = true;
    void this.#inTurn(() => {
      this.#rereading = false;
      return this.#reload();
    }).catch(() => (this.#rereading = false));
  }

  // Lượt ghi trong hộp bị lỗi vẫn có thể đã tới kho: đọc lại để trang nói đúng.
  refresh(): void {
    this.#reloadLater();
  }

  report(error: unknown, retry: () => void): void {
    if (this.#stale) return;
    showToast({
      message: errorText(error),
      viewLabel: t("shell.vault.retry"),
      onview: retry,
    });
  }

  #adopt(read: WikiProfileGetRes): void {
    const fields = read.sections.flatMap((section) =>
      section.fields
        .filter((field) => !field.hidden)
        .map((field) => ({ ...field, section: section.code })),
    );
    const { rows } = this;
    for (const { attributeId, cell } of rows) {
      const found = fields.find((field) => field.attribute_id === attributeId);
      cell.adopt(cellValue(found?.value ?? null));
    }
    const fresh = fields.filter(
      (field) =>
        !rows.some(({ attributeId }) => attributeId === field.attribute_id),
    );
    const added = fresh.map((field) =>
      this.#row(
        field.attribute_id,
        field.section,
        {
          ...field,
          name: field.name ?? field.code,
          kind: field.unreadable ? null : field.kind,
        },
        cellValue(field.value),
      ),
    );
    for (const { value } of read.sections.flatMap((s) => s.fields)) {
      if (value?.kind === "option") this.labels.set(value.id, value.name);
      if (value?.kind === "ref")
        for (const { id, title, purged } of value.targets)
          this.labels.set(
            id,
            (!purged && title?.trim()) || t("wiki_edit.live.ref_deleted"),
          );
    }
    this.summary.adopt(read.summary ?? "");
    this.rows = [...rows, ...added];
    this.#steps = this.#steps.filter(({ done }) => !done);
    this.read = read;
    this.#placesStale = false;
  }

  #row(
    attributeId: string,
    section: string,
    {
      code,
      name,
      kind,
      unit,
    }: Pick<FieldRow, "code" | "name" | "kind" | "unit">,
    saved = "",
  ): FieldRow {
    const ops = new PendingOp();
    const cell = new EditCell(saved, {
      check: kind === "number" ? numberProblem : undefined,
      explain: errorText,
      send: async (value) => {
        if (kind === null) return;
        await this.#write(ops, value, async (op_id) => {
          if (this.#placesStale) await this.#load();
          const { position, stored } = this.#place(section, attributeId);
          if (!value || !stored) this.#placesStale = true;
          await this.#commands.wikiAttributeSet({
            op_id,
            profile_id: this.id,
            attribute_id: attributeId,
            section_code: section,
            attribute_code: code,
            position,
            value: inputOf(kind, value),
          });
        });
        this.#reloadLater();
      },
    });
    return { attributeId, section, code, name, kind, unit, cell };
  }

  // Chỗ của ô trong mục, để kho xếp đúng như trang. Lõi đếm cả hàng ẩn, hàng không đọc được, và để trống là dời xuống
  // cuối. Hàng chưa có trong kho đứng trước ô kề sau nó trên trang.
  #place(
    section: string,
    attributeId: string,
  ): { position: number | null; stored: boolean } {
    const fields =
      this.read.sections.find(({ code }) => code === section)?.fields ?? [];
    const order = fields.map((field) => field.attribute_id);
    const rows = this.rows.filter((row) => row.section === section);
    const next = rows
      .slice(rows.findIndex((row) => row.attributeId === attributeId))
      .find((row) => order.includes(row.attributeId));
    return {
      position: next ? order.indexOf(next.attributeId) : null,
      stored: next?.attributeId === attributeId,
    };
  }

  #summaryCell(saved: string): EditCell {
    const ops = new PendingOp();
    return new EditCell(saved, {
      explain: (error) => {
        if (hasCode(error, "conflict.stale"))
          return t("wiki_edit.live.summary_stale", {
            summary: this.summary.saved,
          });
        return hasCode(error, "input.invalid")
          ? t("wiki_edit.live.summary_long")
          : errorText(error);
      },
      send: async (summary, expected) => {
        try {
          await this.#write(ops, `${expected}\n${summary}`, (op_id) =>
            this.#commands.wikiProfileSummarySet({
              op_id,
              profile_id: this.id,
              summary: summary || null,
              expected_summary: expected || null,
            }),
          );
        } catch (error) {
          // Đọc bản kia trước, để câu báo nói đúng chữ sắp bị thay.
          if (hasCode(error, "conflict.stale"))
            await this.#inTurn(this.#reload);
          throw error;
        }
        this.#reloadLater();
      },
    });
  }

  #write(ops: PendingOp, key: string, send: Send): Promise<unknown> {
    return this.#inTurn(() => this.#guard(() => ops.run(key, send)));
  }

  // Ghi rồi đọc lại trong cùng lượt. Lỗi ghi ném nguyên ra cho hộp đang mở.
  async apply(
    ops: PendingOp,
    key: string,
    send: (commands: AppCommands, opId: OpId) => Promise<unknown>,
  ): Promise<void> {
    await this.#inTurn(async () => {
      await this.#guard(() => ops.run(key, (op) => send(this.#commands, op)));
      await this.#reload();
    });
  }

  // Thay đổi hiện ngay; ghi lỗi thì trả lại như cũ và báo kèm Thử lại, gửi lại đúng lượt đó.
  #change(update: ProfileEdit, send: Send): Promise<void> {
    const ops = new PendingOp();
    const attempt = async (): Promise<void> => {
      if (this.#stale) return;
      const step: Step = { update, done: false };
      this.#steps = [...this.#steps, step];
      try {
        await this.#inTurn(async () => {
          await this.#guard(() => ops.run("change", send));
          step.done = true;
          await this.#reload();
        });
      } catch (error) {
        this.#steps = this.#steps.filter((other) => other !== step);
        this.report(error, () => void attempt());
      }
    };
    return attempt();
  }

  // Trang soạn đưa vào một phép sửa trên bản đang hiện; ở đây đổi nó thành lệnh.
  edit(update: ProfileEdit): void {
    const before = this.profile;
    const after = update(before);
    if (after.mode !== before.mode) modes.set(this.id, after.mode);
    if (!sameList(after.types, before.types)) {
      const { types } = after;
      void this.#change(
        (profile) => ({ ...profile, types }),
        (op_id) =>
          this.#commands.wikiProfileTypesSet({
            op_id,
            profile_id: this.id,
            type_codes: [...types],
          }),
      );
    }
    for (const code of after.sections)
      if (!before.sections.includes(code)) this.#show(code);
    for (const code of before.sections)
      if (!after.sections.includes(code)) this.#hide(code);
  }

  #show(code: string): void {
    // Mục đã bỏ hiện lại ở chỗ cũ, mục mới vào cuối.
    const order = rootsOf(this.read).map((root) => root.code);
    const rank = (other: string) =>
      order.includes(other) ? order.indexOf(other) : order.length;
    void this.#change(
      (profile) => {
        const others = profile.sections.filter((other) => other !== code);
        const next = others.findIndex((other) => rank(other) > rank(code));
        return {
          ...profile,
          sections: others.toSpliced(next < 0 ? others.length : next, 0, code),
          dropped: profile.dropped.filter((other) => other !== code),
        };
      },
      (op_id) =>
        this.#commands.wikiSectionAdd({
          op_id,
          profile_id: this.id,
          section_code: code,
          position: null,
        }),
    );
  }

  #hide(code: string): void {
    const kept = this.hasContent(code);
    void this.#change(
      (profile) => ({
        ...profile,
        sections: profile.sections.filter((other) => other !== code),
        dropped: kept ? [...profile.dropped, code] : profile.dropped,
      }),
      (op_id) => this.#setHidden(op_id, code, true),
    );
  }

  #setHidden(op_id: OpId, section_code: string, hidden: boolean) {
    return this.#commands.wikiSectionHiddenSet({
      op_id,
      profile_id: this.id,
      section_code,
      hidden,
    });
  }

  hasContent(code: string): boolean {
    return (
      this.rows.some(({ section }) => section === code) ||
      this.read.sections.some((s) => s.code === code && s.body) ||
      childrenOf(this.read, code).length > 0
    );
  }

  // Đổi chỗ với mục đang hiện kề bên. Lõi đếm cả mục đã bỏ nên vị trí tính trên thứ tự đầy đủ, một lần cho mọi lượt
  // gửi lại, để gửi lại không dời thêm bậc nữa.
  move(code: string, step: -1 | 1): Promise<void> {
    let position: number | undefined;
    const place = (siblings: readonly WikiProfileSection[]): number => {
      const shown = siblings.filter((s) => s.on_page && !s.hidden);
      const next = shown[shown.findIndex((s) => s.code === code) + step];
      const others = siblings.filter((s) => s.on_page && s.code !== code);
      const index = others.findIndex((s) => s === next);
      return index < 0 ? others.length : index + (step > 0 ? 1 : 0);
    };
    const parent =
      this.read.sections.find((section) => section.code === code)
        ?.parent_code ?? null;
    return this.#change(
      (profile) => {
        const from = profile.sections.indexOf(code);
        if (from < 0) return profile;
        const sections = profile.sections.toSpliced(from, 1);
        return {
          ...profile,
          sections: sections.toSpliced(Math.max(0, from + step), 0, code),
        };
      },
      (op_id) => {
        position ??= place(
          parent === null ? rootsOf(this.read) : childrenOf(this.read, parent),
        );
        return this.#commands.wikiSectionMove({
          op_id,
          profile_id: this.id,
          section_code: code,
          parent_code: null,
          position,
        });
      },
    );
  }

  // Bỏ hoặc hiện lại mục nhỏ.
  setChildHidden(code: string, hidden: boolean): Promise<void> {
    return this.#change(
      (profile) => profile,
      (op_id) => this.#setHidden(op_id, code, hidden),
    );
  }

  createChild(ops: PendingOp, parent: string, name: string): Promise<void> {
    return this.apply(ops, name, (commands, op_id) =>
      commands.wikiSectionCreate({
        op_id,
        profile_id: this.id,
        parent_code: parent,
        name,
        position: null,
      }),
    );
  }

  renameChild(ops: PendingOp, code: string, name: string): Promise<void> {
    return this.apply(ops, name, (commands, op_id) =>
      commands.wikiSectionRename({
        op_id,
        profile_id: this.id,
        section_code: code,
        name,
      }),
    );
  }

  async #readDefinitions(): Promise<void> {
    const { items, suggestions } = await this.#commands.wikiDefinitionList({
      scope_id: this.read.scope_id,
    });
    this.definitions = items;
    this.suggestions = suggestions;
  }

  loadDefinitions = async (): Promise<void> => {
    try {
      await this.#readDefinitions();
    } catch (error) {
      this.report(error, () => void this.loadDefinitions());
    }
  };

  async loadOptions(code: string): Promise<void> {
    try {
      const { items } = await this.#commands.wikiOptionList({
        scope_id: this.read.scope_id,
        attribute_code: code,
      });
      for (const { id, name } of items) this.labels.set(id, name);
      this.options.set(code, items);
    } catch (error) {
      this.report(error, () => void this.loadOptions(code));
    }
  }

  async addOption(ops: PendingOp, row: FieldRow, name: string): Promise<void> {
    const { code: attribute_code, cell } = row;
    let id = "";
    await this.#write(ops, name, async (op_id) => {
      const { option_id } = await this.#commands.wikiOptionAdd({
        op_id,
        scope_id: this.read.scope_id,
        attribute_code,
        name,
      });
      id = option_id;
    });
    this.labels.set(id, name);
    await this.loadOptions(attribute_code);
    cell.value = id;
    void cell.flush();
  }

  // Ô trống giữ trong lần mở trang này; kho chỉ biết trường khi nó có giá trị. Trả ID để đưa con trỏ vào ô.
  addField(
    section: string,
    definition: Pick<WikiDefinition, "code" | "name" | "kind" | "unit">,
  ): string {
    const attributeId = crypto.randomUUID();
    this.rows = [...this.rows, this.#row(attributeId, section, definition)];
    return attributeId;
  }

  async createField(
    ops: PendingOp,
    section: string,
    { name, kind, unit, options }: NewField,
  ): Promise<string> {
    let code = "";
    const key = JSON.stringify([name, kind, unit, options]);
    await this.#write(ops, key, async (op_id) => {
      const created = await this.#commands.wikiDefinitionCreate({
        op_id,
        scope_id: this.read.scope_id,
        name,
        kind,
        unit,
        options: [...options],
      });
      code = created.attribute_code;
    });
    void this.loadDefinitions();
    return this.addField(section, { code, name, kind, unit });
  }

  // Gợi ý có thể ứng với trường đã có và khác kiểu, nên phải đọc lại danh sách trước khi dựng ô.
  async useSuggestion(
    section: string,
    suggestion: string,
    ops = new PendingOp(),
  ): Promise<string | undefined> {
    try {
      let code = "";
      await this.#write(ops, suggestion, async (op_id) => {
        const created = await this.#commands.wikiDefinitionCreate({
          op_id,
          scope_id: this.read.scope_id,
          suggestion,
          unit: null,
          options: [],
        });
        code = created.attribute_code;
      });
      await this.#readDefinitions();
      const definition = this.definitions.find((item) => item.code === code);
      return definition && this.addField(section, definition);
    } catch (error) {
      this.report(
        error,
        () => void this.useSuggestion(section, suggestion, ops),
      );
      return undefined;
    }
  }

  // Hồ sơ trỏ tới được, trừ chính nó.
  async targets(): Promise<WikiProfileListItem[]> {
    const items: WikiProfileListItem[] = [];
    let after: string | undefined;
    do {
      const page = await this.#commands.wikiProfileList({
        after,
        limit: 500,
        scope_id: this.read.scope_id,
      });
      items.push(...page.items);
      after = page.next;
    } while (after);
    return items.filter(({ id }) => id !== this.id);
  }
}
