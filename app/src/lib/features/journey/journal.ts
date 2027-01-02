import type { JourNote } from "../../types/gen/JourNote";
// Một bộ nhớ cho mỗi lần mở Truyện. Nhớ cả yêu cầu đang chờ để nhiều phiên cùng Doc chỉ đọc một lần.
import type { AppCommands } from "../../bridge/app-commands";
import type { StoryId } from "../../types/gen/StoryId";
import type { ContextId } from "../../types/gen/ContextId";
import type { VolumeId } from "../../types/gen/VolumeId";
import type { LibStoryGetRes } from "../../types/gen/LibStoryGetRes";
import type { JourneyDoc, JourneySession, JourneyPeriodKey } from "./journey";
import { periodRange, scopeVolume, type OutputRequest } from "./journey";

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
  const contexts = new Map<string, Promise<ContextId>>();
  const places = new Map<string, Promise<JourneyDoc | undefined>>();
  const notes = new Map<string, Promise<JourNote[]>>();
  function place(s: JourneySession) {
    const id = s.doc_id;
    // Bài đã có ở Truyện này, kể cả bài viết lúc còn là bản thảo độc lập, thì không tra ở nơi cũ.
    if (!id || s.scope_id === story_id || docs.some((d) => d.doc_id === id))
      return;
    const key = JSON.stringify([s.scope_id, id]);
    if (!places.has(key))
      places.set(
        key,
        (async () => {
          let context = shelf.library_context_id;
          if (s.scope_id) {
            if (!contexts.has(s.scope_id))
              contexts.set(
                s.scope_id,
                app
                  .libStoryGet({ story_id: s.scope_id as StoryId })
                  .then((x) => x.context_id),
              );
            context = (await contexts.get(s.scope_id)) ?? null;
          }
          if (!context) return;
          const d = await app.libDocPlaceGet({
            context_id: context,
            doc_id: id,
          });
          return {
            doc_id: id,
            story_id: d.story_id,
            title: d.title,
            volume_id: d.volume_id,
            chapter_no: null,
          };
        })().catch(() => undefined),
      );
    return places.get(key);
  }
  return {
    docs,
    target,
    async details(s: JourneySession) {
      if (s.note_count > 0 && !notes.has(s.session_id))
        notes.set(
          s.session_id,
          app.jourNoteList({ session_id: s.session_id }).then((r) => r.notes),
        );
      return Promise.all([place(s), notes.get(s.session_id)]);
    },
    async sessions(
      today: string,
      period: JourneyPeriodKey,
    ): Promise<JourneySession[]> {
      const { sessions } = await app.jourSessionList({
        ...periodRange(today, period),
        filter: "all",
      });
      return sessions.map((s) => ({
        ...s,
        words: [],
        note: null,
        revision: { available: false, version_label: null },
      }));
    },
    output({ scope, from_day, through_day, include_wiki }: OutputRequest) {
      const volume = scopeVolume(scope) as VolumeId | null;
      return app.jourOutputGet({
        scope:
          volume !== null
            ? { volume }
            : scope === "story"
              ? { story: story_id }
              : scope === "standalone"
                ? "standalone"
                : "all",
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
