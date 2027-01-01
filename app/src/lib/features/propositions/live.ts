// Đọc Mệnh đề trên kho thật (phiếu P-E42): danh sách chỉ đọc hàng tóm tắt của `prop_list`; lượt, bảng và điểm đóng chỉ đọc
// cho mệnh đề đang mở, nên 1.000 mệnh đề không thành 1.000 lượt đọc bảng.
import type { AppCommands } from "../../bridge/app-commands";
import { t } from "../../i18n/translate";
import type { ContextId } from "../../types/gen/ContextId";
import type { PropClosingRecord } from "../../types/gen/PropClosingRecord";
import type { StoryId } from "../../types/gen/StoryId";
import type { TlNarrativeChapter } from "../../types/gen/TlNarrativeChapter";
import type { WikiProfileListItem } from "../../types/gen/WikiProfileListItem";
import {
  closingOf,
  detailView,
  listView,
  placeKey,
  scenesOf,
  subjectOf,
  type PlaceWords,
} from "./live-map";
import type { Board, Filters, Person, PropositionView } from "./propositions";

export type PropositionSource = Pick<
  AppCommands,
  | "features"
  | "libStoryGet"
  | "propClosingGet"
  | "propList"
  | "propTableGet"
  | "propTurnList"
  | "tlNarrativeList"
  | "wikiProfileList"
>;

export interface Opened {
  readonly context_id: ContextId;
  readonly chapters: readonly TlNarrativeChapter[];
  readonly byChapter: boolean;
  readonly board: Board;
  // Bản ghi đóng như lõi trả, để Hoàn tác gửi lại nguyên vẹn.
  readonly closings: Map<string, PropClosingRecord | null>;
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

export async function readBoard(
  app: PropositionSource,
  story: StoryId,
  openId: string | null,
): Promise<Opened> {
  const { context_id } = await app.libStoryGet({ story_id: story });
  const [list, narrative, timeline, profiles, turns] = await Promise.all([
    app.propList({ context_id }),
    app.tlNarrativeList({ story_id: story }),
    app.features.isEnabled({ kind: "story", id: story }, "tl.lin"),
    readProfiles(app, story),
    openId === null
      ? { turns: [] }
      : app.propTurnList({ context_id, proposition_id: openId }),
  ]);
  const byChapter = !timeline;
  const used = new Set([
    ...list.propositions.flatMap(({ proposition, latest_turn }) => [
      placeKey(proposition.start),
      ...(latest_turn ? [placeKey(latest_turn.place)] : []),
    ]),
    ...turns.turns.map(({ place }) => placeKey(place)),
  ]);
  const scenes = scenesOf(narrative.chapters, byChapter, used, WORDS);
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
  return {
    context_id,
    chapters: narrative.chapters,
    byChapter,
    board: {
      people: profiles
        .filter(({ types }) => types.includes(CHARACTER))
        .map(person),
      profiles: profiles.map(person),
      scenes,
      propositions: list.propositions.map((item, index) =>
        listView(item, index, order),
      ),
    },
    closings: new Map(),
  };
}

export async function readDetail(
  app: PropositionSource,
  { context_id, board, closings }: Opened,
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
  return detailView(
    row,
    turns,
    table,
    closing && closingOf(closing, board.scenes),
  );
}

// Vai «biết đúng», «tin sai» do lõi xét ([P-K10]); màn không tự suy từ nhãn.
export async function readStanding(
  app: PropositionSource,
  { context_id }: Opened,
  { person, role }: Filters,
): Promise<ReadonlySet<string>> {
  if (person === "" || (role !== "right" && role !== "wrong")) return new Set();
  const { propositions } = await app.propList({
    context_id,
    standing: {
      subject: subjectOf(person),
      standing: role === "right" ? "correct" : "wrong",
    },
  });
  return new Set(
    propositions.map(({ proposition }) => proposition.proposition_id),
  );
}
