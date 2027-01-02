// Một bộ nhớ cho mỗi lần mở Truyện. Nhớ cả yêu cầu đang chờ để nhiều phiên cùng Doc chỉ đọc một lần.
import type { AppCommands } from "../../bridge/app-commands";
import { isAppError } from "../../bridge/gen/commands";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { JourOutputScope } from "../../types/gen/JourOutputScope";
import type { JourSessionDoc } from "../../types/gen/JourSessionDoc";
import type { LibDocPlaceGetRes } from "../../types/gen/LibDocPlaceGetRes";
import type { DocPlace, LostPlace } from "./journey";
import type { StoryId } from "../../types/gen/StoryId";
import type { ContextId } from "../../types/gen/ContextId";
import type { VolumeId } from "../../types/gen/VolumeId";
import type { LibStoryGetRes } from "../../types/gen/LibStoryGetRes";
import {
  scopeVolume,
  unmeasuredRanges,
  type JourneyDoc,
  type OutputRequest,
  type SessionPage,
  type SessionRequest,
} from "./journey";

export async function openJournal(app: AppCommands, story: LibStoryGetRes) {
  const { story_id } = story.story;
  const { context_id, volumes } = story;
  const shelf = await app.libShelfList({
    offset: null,
    limit: null,
    title_filter: null,
    sort: null,
  });
  const library = shelf.library_id;
  if (!library) throw new Error("Missing library");
  const target = { kind: "library" as const, id: library };
  const docs: JourneyDoc[] = [];
  async function drafts(volume_id: VolumeId | null) {
    let offset = 0;
    for (;;) {
      const page = await app.libDraftList({
        context_id,
        volume_id,
        offset,
        limit: null,
      });
      for (const d of page.drafts)
        docs.push({
          doc_id: d.doc_id,
          title: d.title || d.first_line,
          story_id,
          chapter_no: null,
          volume_id,
        });
      offset += page.drafts.length;
      if (!page.drafts.length || offset >= page.total) return;
    }
  }
  const { chapters } = await app.libChapterList({
    story_id,
    context_id,
    scope: "story",
    volume_id: null,
  });
  for (const ch of chapters)
    if (ch.doc_id) docs.push({ ...ch, doc_id: ch.doc_id, story_id });
  await Promise.all([null, ...volumes.map((v) => v.volume_id)].map(drafts));
  const contexts = new Map<StoryId, Promise<ContextId>>();
  const places = new Map<string, Promise<DocPlace>>();

  const coreScope = (scope: string): JourOutputScope => {
    const volume = scopeVolume(scope) as VolumeId | null;
    if (volume !== null) return { volume };
    if (scope === "story") return { story: story_id };
    return scope === "standalone" ? "standalone" : "all";
  };

  function contextOf(id: StoryId | null): Promise<ContextId | null> {
    if (id === story_id) return Promise.resolve(context_id);
    if (id === null) return Promise.resolve(shelf.library_context_id);
    let context = contexts.get(id);
    if (!context) {
      context = app.libStoryGet({ story_id: id }).then((x) => x.context_id);
      contexts.set(id, context);
    }
    return context;
  }

  // Bài ở một nơi, hoặc vì sao không thấy ở đó. Lỗi khác ném ra.
  async function lookUp(
    doc_id: DocTarget["doc_id"],
    home: StoryId | null,
  ): Promise<{ target: DocTarget; place: LibDocPlaceGetRes } | LostPlace> {
    try {
      const context = await contextOf(home);
      if (!context) return "gone";
      const target = { context_id: context, doc_id };
      return { target, place: await app.libDocPlaceGet(target) };
    } catch (error) {
      if (isAppError(error)) {
        // Cả Truyện vào Lưu trữ thì bài trong đó cũng vậy.
        if (error.code === "notfound.archived") return "archived";
        if (error.code === "notfound.object") return "gone";
      }
      throw error;
    }
  }

  return {
    docs,
    target,
    // Tên và nơi của bài không có trong `docs`, nhớ theo nơi lúc viết. Đọc lỗi thì ném ra và lần sau đọc lại.
    place({ doc_id, story_id: home }: JourSessionDoc): Promise<DocPlace> {
      const key = JSON.stringify([home, doc_id]);
      let place = places.get(key);
      if (!place) {
        place = lookUp(doc_id, home).then((found) =>
          typeof found === "string"
            ? found
            : {
                doc_id,
                story_id: found.place.story_id,
                story_title: found.place.story_title,
                title: found.place.title,
                volume_id: found.place.volume_id,
                chapter_no: null,
              },
        );
        place.catch(() => places.delete(key));
        places.set(key, place);
      }
      return place;
    },
    // Chỗ bài đang nằm lúc bấm: nơi đã viết, rồi Truyện này và Thư viện.
    async find({
      doc_id,
      story_id: home,
    }: JourSessionDoc): Promise<DocTarget | LostPlace> {
      let lost: LostPlace = "gone";
      for (const place of new Set([home, story_id, null])) {
        const found = await lookUp(doc_id, place);
        if (typeof found !== "string") return found.target;
        if (found === "archived") lost = found;
      }
      return lost;
    },
    async sessions(
      { scope, from_day, through_day }: SessionRequest,
      tz_offset_min: number,
    ): Promise<SessionPage> {
      const range = { from_day, through_day };
      const [listed, gaps] = await Promise.all([
        app.jourSessionList({ ...range, filter: coreScope(scope) }),
        // Chỉ Sản lượng biết ngày nào tắt ghi.
        app
          .jourOutputGet({
            scope: coreScope(scope),
            from: from_day,
            to: through_day,
            tz_offset_min,
          })
          .then(
            ({ days }) => unmeasuredRanges(days),
            () => null,
          ),
      ]);
      const nearest = listed.nearest_before_day ?? listed.nearest_after_day;
      let blank = !listed.sessions.length && nearest === null;
      if (blank && scope !== "all") {
        // Phạm vi này chưa có gì, nhưng nhật ký có thể có phiên ở nơi khác.
        const all = await app.jourSessionList({ ...range, filter: "all" });
        blank =
          !all.sessions.length &&
          all.nearest_before_day === null &&
          all.nearest_after_day === null;
      }
      return {
        sessions: listed.sessions,
        gaps,
        nearest,
        blank,
      };
    },
    output({ scope, from_day, through_day, include_wiki }: OutputRequest) {
      return app.jourOutputGet({
        scope: coreScope(scope),
        from: from_day,
        to: through_day,
        tz_offset_min: -new Date().getTimezoneOffset(),
        ...(include_wiki && { include_wiki }),
      });
    },
    async milestones() {
      const [own, personal, { pins }] = await Promise.all([
        app.jourMilestoneList({ filter: { story: story_id } }),
        app.jourMilestoneList({ filter: "personal" }),
        app.jourPinList({}),
      ]);
      const pinned = new Set(pins.map((p) => p.milestone.milestone_id));
      return [...own.milestones, ...personal.milestones].map((m) => ({
        ...m,
        pinned: pinned.has(m.milestone_id),
      }));
    },
  };
}
