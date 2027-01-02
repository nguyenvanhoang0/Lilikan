// Lượt gộp hồ sơ và hoàn tác (phiếu P-E30). Như `profile-writer.ts`: không gắn với màn nào, vì Hoàn tác trong thông
// báo còn bấm được khi đã rời trang hồ sơ.
import type { AppCommands } from "../../bridge/app-commands";
import { isAppError } from "../../bridge/gen/commands";
import { PendingOp } from "../../bridge/pending-op";
import { t } from "../../i18n/translate";
import { showToast } from "../../shell/toast";
import type { OpId } from "../../types/gen/OpId";
import type { WikiMergeCounts } from "../../types/gen/WikiMergeCounts";
import type { WikiMergeEntry } from "../../types/gen/WikiMergeEntry";
import type { WikiMergePreviewRes } from "../../types/gen/WikiMergePreviewRes";
import type { WikiMergeReviewItem } from "../../types/gen/WikiMergeReviewItem";
import type { WikiMergeChoice } from "../../types/gen/WikiMergeChoice";
import type { WikiMergeConflict } from "../../types/gen/WikiMergeConflict";
import type { WikiMergeContent } from "../../types/gen/WikiMergeContent";
import type { WikiMergeField } from "../../types/gen/WikiMergeField";
import {
  errorText,
  fieldOf,
  isWikiOff,
  publishProfile,
  scopeOf,
  session,
  type WikiSession,
} from "./live";
import type { Announce } from "./profile-writer";

export interface MergeProfile {
  readonly id: string;
  readonly title: string;
}

export interface HiddenSection {
  readonly code: string;
  readonly name: string;
}

// Một lần xem trước theo đúng một chiều gộp.
export interface MergeLook {
  readonly source: MergeProfile;
  readonly kept: MergeProfile;
  readonly preview: WikiMergePreviewRes;
  // Mọi mục đang ẩn ở bên giữ lại sẽ làm khuất bài đang hiện của bên kia.
  readonly hidden: readonly HiddenSection[];
  // Tên các quan hệ nối thẳng hai hồ sơ; trống khi không có, hoặc không đọc được tên.
  readonly relations: readonly string[];
}

// Lựa chọn cho một trường khác nhau: ID hồ sơ có giá trị được lấy, hoặc `both`. Theo giá trị chứ không theo bên,
// nên đổi bên giữ lại thì lựa chọn còn đúng.
export interface FieldPick {
  readonly pick: string;
  // Điều hai bên ghi lúc chọn; khác đi thì lựa chọn cũ hết hiệu lực.
  readonly seen: string;
}
export type FieldPicks = Readonly<Record<string, FieldPick>>;

export const fieldKey = (field: WikiMergeField): string =>
  field.kind === "attribute"
    ? `${field.section_code}/${field.attribute_code}`
    : field.kind;

const seenOf = (
  { source, kept }: MergeLook,
  conflict: WikiMergeConflict,
): string =>
  JSON.stringify(
    source.id < kept.id
      ? [conflict.source, conflict.destination]
      : [conflict.destination, conflict.source],
  );

export const pickOf = (
  picks: FieldPicks,
  look: MergeLook,
  conflict: WikiMergeConflict,
): string | undefined => {
  const made = picks[fieldKey(conflict.field)];
  return made?.seen === seenOf(look, conflict) ? made.pick : undefined;
};

export const withPick = (
  picks: FieldPicks,
  look: MergeLook,
  conflict: WikiMergeConflict,
  pick: string,
): FieldPicks => ({
  ...picks,
  [fieldKey(conflict.field)]: { pick, seen: seenOf(look, conflict) },
});

export const openConflicts = (
  picks: FieldPicks,
  look: MergeLook,
): WikiMergeConflict[] =>
  look.preview.conflicts.filter(
    (conflict) => pickOf(picks, look, conflict) === undefined,
  );

function choicesOf(picks: FieldPicks, look: MergeLook): WikiMergeChoice[] {
  const sideOf = (pick: string): WikiMergeChoice["pick"] =>
    pick === "both" ? pick : pick === look.source.id ? "source" : "destination";
  return look.preview.conflicts.flatMap((conflict) => {
    const pick = pickOf(picks, look, conflict);
    return pick === undefined
      ? []
      : [{ field: conflict.field, pick: sideOf(pick) }];
  });
}

export function fieldLabel({
  field,
  name,
  section_name,
}: Pick<WikiMergeConflict, "field" | "name" | "section_name">): {
  name: string;
  section: string;
} {
  if (field.kind !== "attribute")
    return { name: t(`wiki_browse.merge.${field.kind}`), section: "" };
  return { name: name ?? field.attribute_code, section: section_name ?? "" };
}

// Chữ của một bên, mỗi giá trị một dòng. Trường đang ẩn vẫn theo sang nên vẫn phải nêu.
export function contentText(content: WikiMergeContent): string {
  if (content.kind === "summary") return content.text;
  if (content.kind === "cover") return t("wiki_browse.merge.cover_set");
  return content.items
    .flatMap((item) => fieldOf({ ...item, hidden: false }))
    .map(({ value, targets }) =>
      targets
        ? targets
            .map(({ title }) => title ?? t("wiki_browse.deleted"))
            .join(", ")
        : value,
    )
    .join("\n");
}

// Một nhóm ở `PlaceGroups`. Các chữ đều đã qua t().
export interface UseGroup {
  readonly key: "link" | "proposition" | "relation" | "record" | "field";
  readonly label: string;
  readonly count: number;
  readonly lines: readonly string[];
}

const total = ({ fields, links }: WikiMergePreviewRes["source"]): number =>
  fields + links;

// Kết quả đã rõ: hai hồ sơ không còn như lúc xem trước nên phải xem lại, gửi lại y nguyên không giúp gì.
export const isOutdated = (error: unknown): boolean =>
  isAppError(error) && /^(conflict|notfound)\./.test(error.code);

const count = (key: string, n: number): string =>
  t(`wiki_browse.merge.count.${key}`, { count: n });

const counted = (parts: readonly (readonly [string, number])[]): string =>
  parts
    .filter(([, n]) => n > 0)
    .map(([key, n]) => count(key, n))
    .join(", ");

const records = (c: WikiMergeCounts): number =>
  c.facts + c.rank_holdings + c.learned_skills;

// «4 quan hệ, 2 mệnh đề, 7 chỗ trong bản văn»; trống khi không có gì chuyển.
export const movesText = (c: WikiMergeCounts): string =>
  counted([
    ["relation", c.active_relations],
    ["proposition", c.propositions],
    ["link", c.text_places],
    ["record", records(c)],
    ["field", c.referring_fields],
    ["body", c.bodies],
  ]);

export function reviewText(items: readonly WikiMergeReviewItem[]): string {
  const kinds = [...new Set(items.map(({ kind }) => kind))];
  return counted(
    kinds.map((kind) => [
      kind,
      items.filter((item) => item.kind === kind).length,
    ]),
  );
}

// Lõi trả số chứ chưa trả từng chỗ, nên mở một nhóm ra là thấy phần đó đi đâu.
export function useGroups({ preview, kept }: MergeLook): UseGroup[] {
  const c = preview.counts;
  const line = (key: string, n: number): string[] =>
    n > 0
      ? [t(`wiki_browse.merge.place.${key}`, { count: n, kept: kept.title })]
      : [];
  const group = (key: UseGroup["key"], n: number, lines: string[]) => ({
    key,
    label: t(`wiki_browse.merge.group.${key}`),
    count: n,
    lines,
  });
  return [
    group("link", c.text_places, line("link", c.text_places)),
    group("proposition", c.propositions, line("proposition", c.propositions)),
    group("relation", c.active_relations, [
      ...line("relation", c.active_relations - c.self_relations),
      ...line("self", c.self_relations),
      ...line("archived", c.archived_relations),
    ]),
    group("record", records(c), [
      ...line("fact", c.facts),
      ...line("rank", c.rank_holdings),
      ...line("skill", c.learned_skills),
    ]),
    group("field", c.referring_fields, line("field", c.referring_fields)),
  ];
}

export class ProfileMerger {
  readonly #commands: AppCommands;
  readonly #session: WikiSession;
  readonly #scope: ReturnType<typeof scopeOf>;

  constructor(
    commands: AppCommands,
    { scope_id, shared }: { scope_id: string; shared: boolean },
  ) {
    this.#commands = commands;
    this.#session = session(commands);
    this.#scope = scopeOf(scope_id, shared);
  }

  // Đã đổi kho thì không còn gì để ghi hay báo.
  get #stale(): boolean {
    return this.#commands.vaultFolder() !== this.#session.folder;
  }

  // Hồ sơ Dùng chung không thuộc mạch truyện nào nên không hỏi theo tên quan hệ. Không đọc được tên thì vẫn hỏi lần
  // hai bằng câu chung, vì số quan hệ đã có ở bản xem trước.
  async #relations(
    source: MergeProfile,
    kept: MergeProfile,
  ): Promise<string[]> {
    if (this.#scope.kind !== "story") return [];
    try {
      const { context_id } = await this.#commands.libStoryGet({
        story_id: this.#scope.id,
      });
      const { groups } = await this.#commands.relList({
        context_id,
        profile_ids: [kept.id],
      });
      const labels = groups
        .flatMap((group) => group.relations)
        .filter(({ other }) => other.profile_id === source.id)
        .map(({ label }) => label);
      return [...new Set(labels)];
    } catch {
      return [];
    }
  }

  async look(source: MergeProfile, kept: MergeProfile): Promise<MergeLook> {
    const preview = await this.#commands.wikiMergePreview({
      source_id: source.id,
      destination_id: kept.id,
    });
    const hidden = new Map(
      preview.hidden_bodies
        .flatMap(({ sections }) => sections)
        .map(({ code, name }) => [code, { code, name: name ?? code }]),
    );
    const relations =
      preview.counts.self_relations > 0
        ? await this.#relations(source, kept)
        : [];
    return { source, kept, preview, hidden: [...hidden.values()], relations };
  }

  // Chưa ai chọn chiều: giữ bên có nhiều trường và liên kết hơn (A1.2 #73), bằng nhau thì giữ hồ sơ đang mở.
  async suggest(opened: MergeProfile, other: MergeProfile): Promise<MergeLook> {
    const look = await this.look(other, opened);
    const { source, destination } = look.preview;
    return total(source) > total(destination) ? this.look(opened, other) : look;
  }

  async merge(
    ops: PendingOp,
    look: MergeLook,
    picks: FieldPicks,
  ): Promise<Announce> {
    const { source, kept, preview, hidden } = look;
    const choices = choicesOf(picks, look);
    const { merge_id, needs_review } = await this.#send(() =>
      ops.run(
        `${source.id}>${kept.id}:${preview.stamp}:${JSON.stringify(choices)}`,
        (op_id) =>
          this.#commands.wikiProfileMerge({
            op_id,
            source_id: source.id,
            destination_id: kept.id,
            stamp: preview.stamp,
            choices,
          }),
      ),
    );
    if (!this.#stale) {
      const { data } = this.#session;
      if (data)
        this.#session.data = {
          ...data,
          rows: data.rows.filter(({ id }) => id !== source.id),
        };
      await publishProfile(this.#commands, kept.id);
    }
    const values = { name: source.title, kept: kept.title };
    const review = reviewText(needs_review);
    const undo = new PendingOp();
    const show = hidden.map((section) => ({ section, ops: new PendingOp() }));
    return () => {
      if (this.#stale) return;
      showToast({
        message: review
          ? t("wiki_browse.merge.done_review", { ...values, review })
          : t("wiki_browse.merge.done", values),
        onundo: () =>
          this.#attempt(
            () =>
              this.undo(
                undo,
                { merge_id, source_id: source.id },
                source.title,
                kept.id,
              ),
            (error) => this.undoError(error, kept.id),
          ),
        ...(hidden.length > 0
          ? {
              viewLabel: t("wiki_browse.merge.show_section"),
              onview: () =>
                this.#attempt(async () => {
                  for (const { section, ops } of show)
                    await this.#send(() =>
                      ops.run(section.code, (op_id) =>
                        this.#commands.wikiSectionHiddenSet({
                          op_id,
                          profile_id: kept.id,
                          section_code: section.code,
                          hidden: false,
                        }),
                      ),
                    );
                  await publishProfile(this.#commands, kept.id);
                }, errorText),
            }
          : {}),
      });
    };
  }

  async undo(
    ops: PendingOp,
    { merge_id, source_id }: Pick<WikiMergeEntry, "merge_id" | "source_id">,
    name: string,
    keptId: string,
  ): Promise<void> {
    await this.#send(() =>
      ops.run(merge_id, (op_id: OpId) =>
        this.#commands.wikiMergeUndo({ op_id, merge_id }),
      ),
    );
    if (this.#stale) return;
    await publishProfile(this.#commands, keptId);
    await publishProfile(this.#commands, source_id);
    showToast({ message: t("wiki_browse.merge.undone", { name }) });
  }

  // Câu cho một lượt hoàn tác lỗi. `conflict.state` mang mã lượt phải hoàn tác trước, hoặc là dữ liệu đã đổi.
  async undoError(error: unknown, keptId: string): Promise<string> {
    if (!isAppError(error) || error.code !== "conflict.state")
      return errorText(error);
    try {
      const { items } = await this.#commands.wikiMergeList({
        profile_id: keptId,
      });
      const first = items.find(({ merge_id }) => merge_id === error.detail);
      if (first) return blockedText(first);
    } catch {
      // Không tra được tên thì vẫn nói đúng một điều: chưa hoàn tác.
    }
    return t("wiki_browse.merge.undo_conflict");
  }

  async #send<T>(run: () => Promise<T>): Promise<T> {
    try {
      return await run();
    } catch (error) {
      if (isWikiOff(error)) this.#commands.features.invalidate(this.#scope);
      throw error;
    }
  }

  #attempt(
    run: () => Promise<void>,
    explain: (error: unknown) => string | Promise<string>,
  ): void {
    if (this.#stale) return;
    run().catch(async (error: unknown) => {
      const again = !isOutdated(error);
      const message = await explain(error);
      if (this.#stale) return;
      showToast({
        message,
        ...(again
          ? {
              viewLabel: t("wiki_browse.retry"),
              onview: () => this.#attempt(run, explain),
            }
          : {}),
      });
    });
  }
}

export function blockedText(first: WikiMergeEntry): string {
  return t("wiki_browse.merge.undo_first", {
    name: first.source_title ?? t("wiki_browse.deleted"),
  });
}
