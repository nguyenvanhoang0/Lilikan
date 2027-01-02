// Gỡ và lấy lại lượt đưa ý ở cầu mẫu (phiếu P-K50). Nguồn mẫu nằm ở `wikiSources`, nên lượt đã gỡ
// được cất riêng kèm hồ sơ của nó để lấy lại đúng dòng.
import type { AppError } from "../types/gen/AppError";
import type { WikiCitationIdea } from "../types/gen/WikiCitationIdea";
import type { WikiCitationListRes } from "../types/gen/WikiCitationListRes";
import type { WikiProfileGetRes } from "../types/gen/WikiProfileGetRes";
import type { WritingCommands } from "./commands";

export interface SampleRemovedIdea {
  readonly profile_id: string;
  readonly idea: WikiCitationIdea;
}

interface Host {
  readonly state: {
    wikiSources?: Record<string, WikiCitationListRes>;
    wikiRemovedIdeas?: SampleRemovedIdea[];
  };
  readonly wikiOff: boolean;
  profile(id: string): WikiProfileGetRes | undefined;
  write<T>(opId: string, run: () => T): Promise<T>;
  fail(code: AppError["code"]): never;
}

export function sampleWikiAdoptions(
  host: Host,
): Pick<WritingCommands, "wikiIdeaAdoptionRemove" | "wikiIdeaAdoptionRestore"> {
  const { state, write, fail } = host;
  const removed = () => (state.wikiRemovedIdeas ??= []);

  const live = (id: string): SampleRemovedIdea | undefined => {
    for (const [profile_id, { ideas }] of Object.entries(
      state.wikiSources ?? {},
    )) {
      const idea = ideas.find(({ adoption_id }) => adoption_id === id);
      if (idea) return { profile_id, idea };
    }
    return undefined;
  };
  const gone = (id: string) =>
    removed().find(({ idea }) => idea.adoption_id === id);

  function requireWritable(profileId: string): void {
    if (host.wikiOff) fail("module.off");
    const profile = host.profile(profileId) ?? fail("notfound.object");
    if (profile.archived) fail("notfound.archived");
  }

  return {
    wikiIdeaAdoptionRemove: ({ op_id, adoption_id }) =>
      write(op_id, () => {
        const row = live(adoption_id);
        if (!row) {
          // Lượt đã gỡ từ trước cho cùng kết quả, như lõi.
          if (!gone(adoption_id)) fail("notfound.object");
          return {};
        }
        requireWritable(row.profile_id);
        const sources = state.wikiSources?.[row.profile_id];
        if (sources)
          sources.ideas = sources.ideas.filter((idea) => idea !== row.idea);
        removed().push(row);
        return {};
      }),
    wikiIdeaAdoptionRestore: ({ op_id, adoption_id }) =>
      write(op_id, () => {
        const row = gone(adoption_id);
        if (!row) {
          if (!live(adoption_id)) fail("notfound.object");
          return {};
        }
        requireWritable(row.profile_id);
        const sources = ((state.wikiSources ??= {})[row.profile_id] ??= {
          texts: [],
          ideas: [],
        });
        // Lõi trả nguồn từ ý theo giờ đưa vào, rồi theo ID lượt.
        sources.ideas = [...sources.ideas, row.idea].sort(
          (a, b) =>
            a.adopted_utc_ms - b.adopted_utc_ms ||
            (a.adoption_id < b.adoption_id ? -1 : 1),
        );
        state.wikiRemovedIdeas = removed().filter((item) => item !== row);
        return {};
      }),
  };
}
