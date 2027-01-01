// Cầu mẫu của Thuật ngữ bản dịch (phiếu P-E12) cùng phần đọc hồ sơ Wiki mà màn cần. Chỉ giữ hành vi của lõi mà
// màn dựa vào; bất biến đầy đủ có bộ thử ở `m10_tr`.
import type { AppError } from "../types/gen/AppError";
import type { StoryId } from "../types/gen/StoryId";
import type { TrTermCopyFrom } from "../types/gen/TrTermCopyFrom";
import type { TrTermCopyRes } from "../types/gen/TrTermCopyRes";
import type { TrTermPair } from "../types/gen/TrTermPair";
import type { TrTermRow } from "../types/gen/TrTermRow";
import type { TrTermStatus } from "../types/gen/TrTermStatus";
import { foldVi } from "../text/fold-vi";
import type { WritingCommands } from "./commands";

const MISSING_LIMIT = 200;
const STORY = "00000000-0000-0000-0000-000000000010";

interface SampleTerm {
  readonly term_id: string;
  readonly story_id: string;
  source_lang: string;
  target_lang: string;
  source_text: string;
  target_text: string;
  note: string | null;
  status: TrTermStatus;
  profile_id: string | null;
}

interface SampleProfile {
  readonly id: string;
  readonly title: string;
  readonly type: string;
  // Tên vai bản dịch theo mã ngôn ngữ gốc.
  readonly translated: Readonly<Record<string, readonly string[]>>;
  // «Tên khác» của hồ sơ, không kèm vai như lõi trả.
  readonly other?: readonly string[];
  readonly archived?: boolean;
  readonly shared?: boolean;
  // ID cũ đã gộp vào hồ sơ này.
  readonly merged?: readonly string[];
  // Truyện giữ hồ sơ; vắng thì mọi Truyện của mẫu đều có.
  readonly story_id?: string;
}

// Một lượt lấy từ Truyện khác hoặc lượt hoàn tác nó, theo `op_id` (phiếu P-G91).
interface SampleCopy {
  readonly story_id: string;
  readonly request: string;
  readonly undo_of: string | null;
  readonly result: TrTermCopyRes;
  // Mục đã ghi, nguyên như lúc lấy.
  readonly items: readonly SampleTerm[];
}

export interface TermBook {
  terms: SampleTerm[];
  profiles: SampleProfile[];
  copies?: Record<string, SampleCopy>;
}

// Một Truyện của mẫu như lối lấy thuật ngữ cần.
export interface SampleTermStory {
  readonly story_id: StoryId;
  readonly title: string;
  readonly archived?: boolean;
}

type Commands = Pick<
  WritingCommands,
  | "trTermCopy"
  | "trTermCopyPreview"
  | "trTermList"
  | "trTermMissingList"
  | "trTermRemove"
  | "trTermSave"
  | "trTermStatusSet"
  | "wikiProfileFind"
  | "wikiProfileGet"
  | "wikiProfileList"
>;

interface TermSource {
  readonly book: () => TermBook;
  readonly persist: () => void;
  readonly read: <T>(run: () => T) => Promise<T>;
  readonly stories: () => readonly SampleTermStory[];
  readonly enabled: boolean;
  readonly wikiOff: boolean;
  readonly readOnly: boolean;
  readonly fail: typeof import("./sample-commands").fail;
}

const profileId = (no: number): string =>
  `00000000-0000-0000-0000-0000000000${no}`;

function profiles(): SampleProfile[] {
  const item = (
    no: number,
    title: string,
    type: string,
    translated: SampleProfile["translated"] = {},
    rest: Partial<SampleProfile> = {},
  ): SampleProfile => ({ id: profileId(no), title, type, translated, ...rest });
  return [
    item(21, "Hạnh", "character"),
    item(
      22,
      "Ông Sáu",
      "character",
      { en: ["Old Sau"] },
      { merged: ["4575de41-6393-5ae5-b6b8-d988a074c2d1"] },
    ),
    item(23, "Bến Gió", "place"),
    item(61, "Kiếm Tâm", "item", { en: ["Heart-Sword"], ja: ["心剣"] }),
    item(62, "Lão Lục", "character"),
    item(63, "Cô Ba", "character"),
    item(64, "Xóm Lưới", "place", {}, { archived: true }),
    item(65, "Bà Tư", "character", {}, { other: ["Aunt Four", "Dì Tư"] }),
    item(66, "Chợ Nổi", "place"),
    item(67, "Biển Đông", "place", {}, { shared: true }),
  ];
}

export const emptyTermBook = (): TermBook => ({
  terms: [],
  profiles: profiles(),
});

// Bảng của bản thử A28, thêm một mục giữ ID đã gộp (Ông Sáu) và một mục có hồ sơ đã xóa vĩnh viễn (Đò Năm).
export function designTermBook(): TermBook {
  const rows: [
    string,
    string,
    string,
    TrTermStatus,
    string | null,
    string | null,
  ][] = [
    [
      "en",
      "Kiếm Tâm",
      "Heart Sword",
      "approved",
      profileId(61),
      "thanh kiếm của ông Sáu; đọc «kiếm tâm»",
    ],
    [
      "en",
      "Ông Sáu",
      "Old Sau",
      "approved",
      "4575de41-6393-5ae5-b6b8-d988a074c2d1",
      "giữ «Sau», không dịch số thứ",
    ],
    ["en", "Bến Gió", "Windward Wharf", "approved", profileId(23), null],
    [
      "en",
      "gió chướng",
      "contrary wind",
      "approved",
      null,
      "gió mùa đông bắc thổi ngược dòng sông",
    ],
    ["en", "ghe", "sampan", "approved", null, "thuyền nhỏ có mui"],
    ["en", "Xóm Lưới", "Net Hamlet", "approved", profileId(64), null],
    ["en", "Đò Năm", "Ferry Five", "approved", profileId(99), null],
    [
      "en",
      "Lão Lục",
      "Old Six",
      "pending",
      profileId(62),
      "người trên bến; đề xuất từ Chương 12",
    ],
    ["en", "Hạnh", "Hanh", "pending", profileId(21), "giữ tên, bỏ dấu"],
    [
      "en",
      "Cô Ba",
      "Miss Three",
      "rejected",
      profileId(63),
      "người dịch muốn giữ «Co Ba»",
    ],
    ["ja", "Kiếm Tâm", "心剣", "approved", profileId(61), "しんけん"],
    ["ja", "Ông Sáu", "サウ翁", "pending", profileId(22), null],
  ];
  return {
    terms: rows.map(
      ([target_lang, source_text, target_text, status, profile, note], no) => ({
        term_id: `sample-term-${no}`,
        story_id: STORY,
        source_lang: "vi",
        target_lang,
        source_text,
        target_text,
        note,
        status,
        profile_id: profile,
      }),
    ),
    profiles: profiles(),
  };
}

const base = (tag: string): string =>
  (tag.trim().split("-")[0] ?? "").toLowerCase();
const samePair = (a: TrTermPair, b: TrTermPair): boolean =>
  a.source_lang === b.source_lang && a.target_lang === b.target_lang;
// So tên như lõi: gộp khoảng trắng, không phân biệt hoa thường, có phân biệt dấu.
const nameKey = (text: string): string =>
  text.trim().split(/\s+/).join(" ").normalize("NFC").toLowerCase();
const byTitle = (a: SampleProfile, b: SampleProfile): number =>
  foldVi(a.title).localeCompare(foldVi(b.title));

export function sampleTerms(source: TermSource): Commands {
  const { book, read, fail } = source;

  const profileOf = (id: string): SampleProfile | undefined =>
    book().profiles.find((item) => item.id === id || item.merged?.includes(id));

  function termsOf(storyId: StoryId): SampleTerm[] {
    if (!source.stories().some(({ story_id }) => story_id === storyId))
      fail("notfound.object");
    return book().terms.filter((term) => term.story_id === storyId);
  }

  function writable(): void {
    if (source.readOnly) fail("vault.read_only");
    if (!source.enabled) fail("module.off");
  }

  function termOf(storyId: StoryId, termId: string): SampleTerm {
    return (
      termsOf(storyId).find((term) => term.term_id === termId) ??
      fail("notfound.object")
    );
  }

  function checkWiki(): void {
    if (source.wikiOff) fail("contract.provider_off");
  }

  function pairsOf(terms: readonly SampleTerm[], linked: TrTermPair[] = []) {
    const pairs = [...linked];
    for (const term of terms)
      if (!pairs.some((item) => samePair(item, term)))
        pairs.push({
          source_lang: term.source_lang,
          target_lang: term.target_lang,
        });
    pairs.sort(
      (a, b) =>
        a.source_lang.localeCompare(b.source_lang) ||
        a.target_lang.localeCompare(b.target_lang),
    );
    const count = (item: TrTermPair, status: TrTermStatus) =>
      terms.filter((term) => samePair(term, item) && term.status === status)
        .length;
    return pairs.map((item) => ({
      ...item,
      pending: count(item, "pending"),
      approved: count(item, "approved"),
      rejected: count(item, "rejected"),
    }));
  }

  // Mục sẽ lấy từ bảng kia, kèm hồ sơ cùng tên của Truyện nhận.
  function planCopy(storyId: StoryId, from: TrTermCopyFrom) {
    if (from.story_id === storyId) fail("input.invalid");
    const pair = {
      source_lang: base(from.pair.source_lang),
      target_lang: base(from.pair.target_lang),
    };
    const taken = new Set(
      termsOf(storyId)
        .filter((term) => samePair(term, pair) && term.status !== "rejected")
        .map((term) => nameKey(term.source_text)),
    );
    const existing: string[] = [];
    const linkable: string[] = [];
    const ambiguous: string[] = [];
    const terms: { term: SampleTerm; profile_id: string | null }[] = [];
    // Lõi trả theo tên gốc, so từng mã chữ.
    const found = termsOf(from.story_id)
      .filter((term) => samePair(term, pair) && term.status === "approved")
      .sort((a, b) =>
        a.source_text < b.source_text
          ? -1
          : Number(a.source_text > b.source_text),
      );
    for (const term of found) {
      const name = term.source_text;
      if (taken.has(nameKey(name))) {
        existing.push(name);
        continue;
      }
      const title =
        term.profile_id === null
          ? undefined
          : profileOf(term.profile_id)?.title;
      const same =
        title === undefined || source.wikiOff
          ? []
          : book().profiles.filter(
              (item) =>
                !item.shared &&
                !item.archived &&
                (item.story_id ?? storyId) === storyId &&
                nameKey(item.title) === nameKey(title),
            );
      const only = same.length === 1 ? same[0] : undefined;
      if (only) linkable.push(name);
      else if (same.length > 1) ambiguous.push(name);
      terms.push({ term, profile_id: only?.id ?? null });
    }
    return { terms, existing, linkable, ambiguous };
  }

  function copyTerms(
    story_id: StoryId,
    from: TrTermCopyFrom,
    link: boolean,
  ): Pick<SampleCopy, "result" | "items"> {
    const plan = planCopy(story_id, from);
    const items = plan.terms.map(({ term, profile_id }): SampleTerm => ({
      ...term,
      term_id: crypto.randomUUID(),
      story_id,
      profile_id: link ? profile_id : null,
    }));
    book().terms.push(...items.map((item) => ({ ...item })));
    return {
      result: {
        terms: items.length,
        linked: link ? plan.linkable.length : 0,
        untouched: plan.existing,
      },
      items,
    };
  }

  function undoCopy(
    storyId: StoryId,
    target: string,
  ): Pick<SampleCopy, "result" | "items"> {
    const copies = book().copies ?? {};
    const run = copies[target];
    if (
      run?.story_id !== storyId ||
      run.undo_of !== null ||
      Object.values(copies).some(({ undo_of }) => undo_of === target)
    )
      return fail("conflict.state");
    const untouched: string[] = [];
    const removed = new Set<string>();
    for (const item of run.items) {
      const term = book().terms.find(({ term_id }) => term_id === item.term_id);
      if (!term) continue;
      const edited = Object.entries(item).some(
        ([key, value]) => term[key as keyof SampleTerm] !== value,
      );
      if (edited) untouched.push(term.source_text);
      else removed.add(item.term_id);
    }
    const state = book();
    state.terms = state.terms.filter(({ term_id }) => !removed.has(term_id));
    return {
      result: { terms: removed.size, linked: 0, untouched },
      items: [],
    };
  }

  function row(term: SampleTerm): TrTermRow {
    const found =
      term.profile_id === null || source.wikiOff
        ? undefined
        : profileOf(term.profile_id);
    return {
      term_id: term.term_id,
      source_text: term.source_text,
      target_text: term.target_text,
      note: term.note,
      status: term.status,
      profile_id: term.profile_id,
      profile: found
        ? {
            profile_id: found.id,
            title: found.title,
            archived: found.archived === true,
            wiki_names: [...(found.translated[term.target_lang] ?? [])],
          }
        : null,
    };
  }

  const listItem = ({ id, title, type, shared }: SampleProfile) => ({
    scope_id: STORY,
    story_title: null,
    id,
    title,
    types: [type],
    summary: null,
    updated_utc_ms: 0,
    shared: shared === true,
    other_names: [],
    tags: [],
  });

  return {
    trTermList: ({ story_id, pair }) =>
      read(() => {
        const terms = termsOf(story_id);
        // Bản dịch tiếng Anh của Truyện đầu trong bộ mẫu (`tr_sources`).
        const pairs = pairsOf(
          terms,
          story_id === STORY ? [{ source_lang: "vi", target_lang: "en" }] : [],
        );
        const chosen = pair
          ? {
              source_lang: base(pair.source_lang),
              target_lang: base(pair.target_lang),
            }
          : pairs[0]
            ? {
                source_lang: pairs[0].source_lang,
                target_lang: pairs[0].target_lang,
              }
            : null;
        return {
          enabled: source.enabled,
          wiki_off: source.wikiOff,
          pairs,
          pair: chosen,
          terms: chosen
            ? terms.filter((term) => samePair(term, chosen)).map(row)
            : [],
        };
      }),
    trTermSave: (req) =>
      read(() => {
        writable();
        const terms = termsOf(req.story_id);
        const content = {
          source_lang: base(req.source_lang),
          target_lang: base(req.target_lang),
          source_text: req.source_text.trim(),
          target_text: req.target_text.trim(),
          note: req.note?.trim() ? req.note.trim() : null,
          profile_id: req.profile_id,
        };
        const empty = (["source_text", "target_text"] as const).filter(
          (field) => !content[field],
        );
        if (empty.length > 0) {
          try {
            fail("input.invalid");
          } catch (error) {
            // eslint-disable-next-line @typescript-eslint/only-throw-error -- Lệnh mẫu từ chối bằng AppError như bridge.
            throw {
              ...(error as AppError),
              fields: empty.map((field) => ({ field, reason_key: "invalid" })),
            };
          }
        }
        const found = terms.find(
          (term) => term.term_id === (req.term_id ?? req.op_id),
        );
        // Chỉ kiểm hồ sơ khi gắn mới hay đổi, để sửa được mục có hồ sơ đã xóa vĩnh viễn.
        const checkProfile = () => {
          const profile =
            content.profile_id === null
              ? undefined
              : profileOf(content.profile_id);
          if (content.profile_id !== null && (!profile || profile.shared))
            fail("notfound.object");
        };
        if (req.term_id === null) {
          if (found) {
            const same = Object.entries(content).every(
              ([key, value]) => found[key as keyof SampleTerm] === value,
            );
            if (!same) fail("conflict.state");
            return { term_id: found.term_id };
          }
          checkProfile();
          book().terms.push({
            term_id: req.op_id,
            story_id: req.story_id,
            ...content,
            status: "pending",
          });
        } else {
          const term = found ?? fail("notfound.object");
          if (term.profile_id !== content.profile_id) checkProfile();
          Object.assign(term, content, { status: "pending" });
        }
        source.persist();
        return { term_id: req.term_id ?? req.op_id };
      }),
    trTermStatusSet: ({ story_id, term_id, status }) =>
      read(() => {
        writable();
        termOf(story_id, term_id).status = status;
        source.persist();
        return { term_id };
      }),
    trTermRemove: ({ story_id, term_id }) =>
      read(() => {
        writable();
        if (termOf(story_id, term_id).status !== "pending")
          fail("conflict.state");
        const state = book();
        state.terms = state.terms.filter((term) => term.term_id !== term_id);
        source.persist();
        return { term_id };
      }),
    trTermCopyPreview: ({ story_id, from }) =>
      read(() => {
        termsOf(story_id);
        const plan = from && planCopy(story_id, from);
        const others = source
          .stories()
          .filter((item) => item.story_id !== story_id)
          .map((item) => ({
            story_id: item.story_id,
            title: item.title,
            archived: item.archived === true,
            pairs: pairsOf(termsOf(item.story_id)),
          }));
        return {
          stories: [
            ...others.filter(({ archived }) => !archived),
            ...others.filter(({ archived }) => archived),
          ],
          preview: plan && { ...plan, terms: plan.terms.length },
        };
      }),
    trTermCopy: ({ op_id, story_id, change }) =>
      read(() => {
        writable();
        termsOf(story_id);
        const state = book();
        const copies = (state.copies ??= {});
        const request = JSON.stringify(change);
        const done = copies[op_id];
        if (done) {
          if (
            done.story_id !== story_id ||
            done.request !== request ||
            Object.values(copies).some(({ undo_of }) => undo_of === op_id)
          )
            return fail("conflict.state");
          return done.result;
        }
        const outcome =
          change.kind === "copy"
            ? copyTerms(story_id, change.from, change.link_profiles)
            : undoCopy(story_id, change.target_op_id);
        copies[op_id] = {
          story_id,
          request,
          undo_of: change.kind === "undo" ? change.target_op_id : null,
          ...outcome,
        };
        source.persist();
        return outcome.result;
      }),
    trTermMissingList: ({ story_id, source_lang, target_lang }) =>
      read(() => {
        const pair = {
          source_lang: base(source_lang),
          target_lang: base(target_lang),
        };
        const terms = termsOf(story_id);
        if (source.wikiOff) return { wiki_off: true, profiles: [], total: 0 };
        const named = new Set(
          terms
            .filter((term) => samePair(term, pair) && term.profile_id !== null)
            .map((term) => profileOf(term.profile_id ?? "")?.id),
        );
        const missing = book()
          .profiles.filter(
            (item) =>
              !item.shared &&
              !item.archived &&
              !named.has(item.id) &&
              !item.translated[pair.target_lang]?.length,
          )
          .sort(byTitle);
        return {
          wiki_off: false,
          profiles: missing
            .slice(0, MISSING_LIMIT)
            .map(({ id, title }) => ({ profile_id: id, title })),
          total: missing.length,
        };
      }),
    wikiProfileList: ({ limit }) =>
      read(() => {
        checkWiki();
        return {
          items: book()
            .profiles.filter(({ archived }) => !archived)
            .sort(byTitle)
            .slice(0, limit)
            .map(listItem),
          types: [
            { code: "character", name: "Nhân vật" },
            { code: "place", name: "Địa điểm" },
            { code: "item", name: "Vật phẩm" },
          ].map((type) => ({ ...type, builtin: true, hidden: false })),
          total: book().profiles.filter(({ archived }) => !archived).length,
        };
      }),
    // Khớp trọn tên sau khi bỏ dấu, như lõi.
    wikiProfileFind: ({ text, limit }) =>
      read(() => {
        checkWiki();
        return {
          matches: book()
            .profiles.filter(
              ({ archived, title }) =>
                !archived && foldVi(title) === foldVi(text.trim()),
            )
            .slice(0, limit)
            .map(({ id, title }) => ({
              profile_id: id,
              matched_text: title,
              role: "primary" as const,
              exact: title === text.trim(),
            })),
        };
      }),
    wikiProfileGet: ({ profile_id }) =>
      read(() => {
        const found = profileOf(profile_id) ?? fail("notfound.object");
        const { id, title, type, other = [], archived, shared } = found;
        return {
          id,
          scope_id: STORY,
          title,
          archived: archived === true,
          aliases: [],
          type_codes: [type],
          summary: null,
          updated_utc_ms: 0,
          shared: shared === true,
          redirected_from: null,
          types: [],
          other_names: other.map((text) => ({ text, merged: false })),
          tags: [],
          sections: [],
          suggestions: [],
          used_in: [],
          copied_from: null,
        };
      }),
  };
}
