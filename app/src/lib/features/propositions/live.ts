// Đọc Mệnh đề trên kho thật (phiếu P-E42): danh sách chỉ đọc hàng tóm tắt của `prop_list`; lượt, bảng và điểm đóng chỉ đọc
// cho mệnh đề đang mở, nên 1.000 mệnh đề không thành 1.000 lượt đọc bảng.
import type { Editor } from "@tiptap/core";
import type { AppCommands } from "../../bridge/app-commands";
import { t } from "../../i18n/translate";
import type { ChapterId } from "../../types/gen/ChapterId";
import type { ContextId } from "../../types/gen/ContextId";
import type { PropClosingRecord } from "../../types/gen/PropClosingRecord";
import type { PropProposition } from "../../types/gen/PropProposition";
import type { PropReadingPlace } from "../../types/gen/PropReadingPlace";
import type { PropTurn } from "../../types/gen/PropTurn";
import type { StoryId } from "../../types/gen/StoryId";
import type { TlNarrativeChapter } from "../../types/gen/TlNarrativeChapter";
import type { WikiProfileListItem } from "../../types/gen/WikiProfileListItem";
import {
  closingOf,
  detailView,
  flashbacksOf,
  listView,
  placeKey,
  scenesOf,
  subjectOf,
  type PlaceWords,
} from "./live-map";
import type {
  Board,
  Filters,
  Person,
  PropositionView,
  ReopenReason,
} from "./propositions";

export type PropositionSource = Pick<
  AppCommands,
  | "calSceneTimeList"
  | "features"
  | "libStoryGet"
  | "propClosingGet"
  | "propList"
  | "propTableGet"
  | "propTurnList"
  | "tlChapterScenesGet"
  | "tlNarrativeList"
  | "wikiProfileList"
>;

export interface Opened {
  readonly context_id: ContextId;
  readonly chapters: readonly TlNarrativeChapter[];
  readonly byChapter: boolean;
  // Mệnh đề đang bật. Tắt thì lõi vẫn cho đọc, chỉ từ chối ghi.
  readonly enabled: boolean;
  readonly board: Board;
  // Bản ghi đóng như lõi trả, để Hoàn tác gửi lại nguyên vẹn.
  readonly closings: Map<string, PropClosingRecord | null>;
  // Lượt của mệnh đề đang mở như lõi trả, để gửi lại khi dời chỗ.
  readonly turns: Map<string, PropTurn>;
  // Mệnh đề như lõi trả: vai của từng người và chỗ bắt đầu đang lưu, để gửi lại khi Hoàn tác.
  readonly stored: ReadonlyMap<string, PropProposition>;
}

const WORDS: PlaceWords = {
  chapter: ({ kind_id, number, title }) =>
    number === null
      ? title || t("library.chapter.untitled")
      : t(
          kind_id === "side"
            ? "propositions.chapter_side"
            : "propositions.chapter",
          { chapter: number },
        ),
  wholeChapter: (chapter) => t("propositions.chapter_whole", { chapter }),
  before: t("propositions.chapter_start"),
};

const PAGE = 200;

async function readProfiles(
  app: PropositionSource,
  story: StoryId,
): Promise<readonly WikiProfileListItem[]> {
  const items: WikiProfileListItem[] = [];
  let after: string | undefined;
  do {
    const page = await app.wikiProfileList({
      scope_id: story,
      limit: PAGE,
      ...(after === undefined ? {} : { after }),
    });
    items.push(...page.items);
    after = page.next;
  } while (after !== undefined);
  return items;
}

const CHARACTER = "character";

// Số cảnh nhiều nhất mỗi lượt đọc giờ của `cal_scene_time_list`.
const TIME_PAGE = 500;

// Giờ của cảnh chỉ để nhận ra cảnh hồi tưởng, nên đọc lỗi thì coi như chưa có giờ.
async function readTimes(
  app: PropositionSource,
  context_id: ContextId,
  chapters: readonly TlNarrativeChapter[],
): Promise<ReadonlyMap<string, number>> {
  const ids = chapters.flatMap(({ scenes }) =>
    scenes.map(({ scene_id }) => scene_id),
  );
  const pages: string[][] = [];
  for (let from = 0; from < ids.length; from += TIME_PAGE)
    pages.push(ids.slice(from, from + TIME_PAGE));
  const read = await Promise.all(
    pages.map((scene_ids) =>
      app.calSceneTimeList({ context_id, scene_ids }).then(
        ({ times }) => times,
        () => [],
      ),
    ),
  );
  return new Map(
    read
      .flat()
      .flatMap(({ scene_id, axis_world_min }) =>
        axis_world_min === null ? [] : [[scene_id, axis_world_min] as const],
      ),
  );
}

export async function readBoard(
  app: PropositionSource,
  story: StoryId,
  openId: string | null,
  at: PropReadingPlace | null,
): Promise<Opened> {
  const { context_id } = await app.libStoryGet({ story_id: story });
  const scope = { kind: "story", id: story } as const;
  const [list, narrative, tools, profiles, turns] = await Promise.all([
    app.propList({ context_id, ...(at ? { at } : {}) }),
    app.tlNarrativeList({ story_id: story }),
    app.features.read(scope, ["tl.lin", "wiki.prof", "wiki.prop"]),
    readProfiles(app, story),
    openId === null
      ? { turns: [] }
      : app.propTurnList({ context_id, proposition_id: openId }),
  ]);
  const byChapter = !tools["tl.lin"];
  const used = new Set([
    ...list.propositions.flatMap(({ proposition, latest_turn }) => [
      placeKey(proposition.start),
      ...(latest_turn ? [placeKey(latest_turn.place)] : []),
    ]),
    ...turns.turns.map(({ place }) => placeKey(place)),
  ]);
  const scenes = scenesOf(
    narrative.chapters,
    byChapter,
    used,
    WORDS,
    flashbacksOf(
      narrative.chapters,
      // Chỉ bảng của một mệnh đề mới mang dấu hồi tưởng.
      openId === null
        ? new Map()
        : await readTimes(app, context_id, narrative.chapters),
    ),
  );
  const order = new Map(
    narrative.chapters.map((chapter, index) => [
      chapter.chapter_id,
      { no: index + 1, label: WORDS.chapter(chapter) },
    ]),
  );
  const person = ({ id, title, summary }: WikiProfileListItem): Person => ({
    id,
    name: title,
    note: summary ?? "",
  });
  const own = profiles.filter(({ shared }) => !shared);
  const common = profiles.filter(({ shared }) => shared);
  return {
    context_id,
    chapters: narrative.chapters,
    byChapter,
    enabled: tools["wiki.prof"] && tools["wiki.prop"],
    board: {
      people: own.filter(({ types }) => types.includes(CHARACTER)).map(person),
      profiles: own.map(person),
      shared: common.map(person),
      shared_people: common
        .filter(({ types }) => types.includes(CHARACTER))
        .map(person),
      scenes,
      propositions: list.propositions.map((item, index) =>
        listView(item, index, order, byChapter),
      ),
    },
    closings: new Map(),
    turns: new Map(),
    stored: new Map(
      list.propositions.map(({ proposition }) => [
        proposition.proposition_id,
        proposition,
      ]),
    ),
  };
}

export async function readDetail(
  app: PropositionSource,
  { context_id, chapters, board, closings, turns: kept }: Opened,
  proposition_id: string,
): Promise<PropositionView | null> {
  const row = board.propositions.find(
    (item) => item.proposition_id === proposition_id,
  );
  if (!row) return null;
  const req = { context_id, proposition_id };
  const [{ turns }, table, { closing }] = await Promise.all([
    app.propTurnList(req),
    app.propTableGet(req),
    app.propClosingGet(req),
  ]);
  closings.set(proposition_id, closing?.record ?? null);
  kept.clear();
  for (const turn of turns) kept.set(turn.turn_id, turn);
  return detailView(
    row,
    turns,
    table,
    closing && closingOf(closing, board.scenes),
    new Map(
      chapters.flatMap(({ scenes }) =>
        scenes.map(({ scene_id, title }) => [scene_id, title]),
      ),
    ),
  );
}

// Lý do cần mở lại đã đọc, theo mệnh đề. Ngoài chính điểm đóng, lý do chỉ đổi khi đáp án hoặc các chỗ trong mạch kể đổi.
export interface KnownReopens {
  places: string;
  readonly read: Map<
    string,
    { readonly answers: string; readonly reasons: readonly ReopenReason[] }
  >;
}

// `prop_list` chưa trả lý do cần mở lại, nên đọc điểm đóng của từng mệnh đề đã đóng, theo lô để không dồn lệnh. Mệnh đề
// đã đọc mà những điều đó không đổi thì dùng lại.
const CLOSING_BATCH = 8;

export async function readReopens(
  app: PropositionSource,
  { context_id, board, chapters, byChapter }: Opened,
  known: KnownReopens,
  stopped: () => boolean,
): Promise<ReadonlyMap<string, readonly ReopenReason[]>> {
  const places = JSON.stringify([
    byChapter,
    chapters.map(({ chapter_id, scenes }) => [
      chapter_id,
      ...scenes.map(({ scene_id }) => scene_id),
    ]),
  ]);
  if (known.places !== places) known.read.clear();
  known.places = places;
  const closed = board.propositions
    .filter(({ status }) => status === "closed")
    .map(({ proposition_id, answers }) => ({
      proposition_id,
      answers: JSON.stringify(answers),
    }));
  const unread = closed.filter(
    ({ proposition_id, answers }) =>
      known.read.get(proposition_id)?.answers !== answers,
  );
  for (let from = 0; from < unread.length; from += CLOSING_BATCH) {
    if (stopped()) break;
    await Promise.all(
      unread
        .slice(from, from + CLOSING_BATCH)
        .map(async ({ proposition_id, answers }) => {
          const { closing } = await app.propClosingGet({
            context_id,
            proposition_id,
          });
          if (!stopped())
            known.read.set(proposition_id, {
              answers,
              reasons: closing?.reopen ?? [],
            });
        }),
    );
  }
  return new Map(
    closed.flatMap(({ proposition_id }) => {
      const reasons = known.read.get(proposition_id)?.reasons ?? [];
      return reasons.length > 0 ? [[proposition_id, reasons] as const] : [];
    }),
  );
}

// Cảnh đang có con trỏ; không nằm trong cảnh nào thì `null`.
export async function sceneAtCaret(
  app: Pick<AppCommands, "tlChapterScenesGet">,
  context_id: ContextId,
  chapter_id: ChapterId,
  doc_id: string,
  { ids, caret }: CaretParagraph,
): Promise<string | null> {
  const { scenes } = await app.tlChapterScenesGet({ context_id, chapter_id });
  const at = ids.indexOf(caret);
  const holds = (first: string, last: string) =>
    ids.indexOf(first) <= at && at <= ids.indexOf(last) && ids.includes(first);
  return (
    scenes.find(({ parts }) =>
      parts.some(
        (part) =>
          part.doc_id === doc_id &&
          part.place !== null &&
          holds(part.place.first_paragraph, part.place.last_paragraph),
      ),
    )?.scene_id ?? null
  );
}

export interface CaretParagraph {
  // ID mọi đoạn theo thứ tự.
  readonly ids: readonly string[];
  readonly caret: string;
}

export function caretParagraph({ state }: Editor): CaretParagraph | null {
  const ids: string[] = [];
  state.doc.descendants((node) => {
    if (!node.isTextblock) return true;
    ids.push(String(node.attrs.id));
    return false;
  });
  const { parent } = state.selection.$from;
  return parent.isTextblock ? { ids, caret: String(parent.attrs.id) } : null;
}

// Vai «biết đúng», «tin sai» do lõi xét ([P-K10]); màn không tự suy từ nhãn.
export async function readStanding(
  app: PropositionSource,
  { context_id }: Opened,
  { person, role }: Filters,
  at: PropReadingPlace | null,
): Promise<ReadonlySet<string>> {
  if (person === "" || (role !== "right" && role !== "wrong")) return new Set();
  const { propositions } = await app.propList({
    context_id,
    standing: {
      subject: subjectOf(person),
      standing: role === "right" ? "correct" : "wrong",
    },
    ...(at ? { at } : {}),
  });
  return new Set(
    propositions.map(({ proposition }) => proposition.proposition_id),
  );
}
