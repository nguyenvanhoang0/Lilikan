// Phần đọc của trang tạo hồ sơ (phiếu P-E05): nơi hồ sơ thuộc về và hồ sơ trùng tên.
import type { AppCommands } from "../../bridge/app-commands";
import { t } from "../../i18n/translate";
import type { Story } from "../../types/gen/Story";
import { WORKSPACE_KEY } from "../../workspace/writing-session";

export interface ScopeChoices {
  // `value` là ID Truyện hoặc ID Thư viện.
  readonly options: { value: string; label: string }[];
  readonly initial: string;
  readonly libraryId: string | null;
}

// Truyện của điểm Viết tiếp cấp không gian; không đọc được thì coi như chưa có điểm.
async function writingStory(commands: AppCommands): Promise<string | null> {
  try {
    const { point } = await commands.edResumeGet({
      workspace_key: WORKSPACE_KEY,
      scope: { kind: "space" },
    });
    return (
      point && (await commands.libDocPlaceGet({ ...point.target })).story_id
    );
  } catch {
    return null;
  }
}

export async function readScopes(commands: AppCommands): Promise<ScopeChoices> {
  const stories: Story[] = [];
  let libraryId: string | null;
  let total: number;
  let read: number;
  do {
    const shelf = await commands.libShelfList({
      offset: stories.length,
      limit: null,
      title_filter: null,
      sort: null,
    });
    stories.push(...shelf.stories);
    libraryId = shelf.library_id;
    total = shelf.total_stories;
    read = shelf.stories.length;
  } while (read > 0 && stories.length < total);
  const writing = await writingStory(commands);
  const first =
    stories.find(({ story_id }) => story_id === writing) ?? stories[0];
  return {
    options: [
      ...(libraryId === null
        ? []
        : [
            {
              value: libraryId,
              label: t("wiki_browse.filter.source_shared"),
            },
          ]),
      ...stories.map(({ story_id, title }) => ({
        value: story_id,
        label: title,
      })),
    ],
    initial: first?.story_id ?? libraryId ?? "",
    libraryId,
  };
}

export interface SameName {
  readonly id: string;
  // Câu đã dịch, nêu hồ sơ trùng ở tên chính hay ở tên khác.
  readonly message: string;
}

// Lõi chỉ trả tên khớp cả tên sau khi bỏ dấu, khớp đủ dấu xếp trước.
export async function findSameName(
  commands: AppCommands,
  scope_id: string,
  text: string,
): Promise<SameName | undefined> {
  const { matches } = await commands.wikiProfileFind({
    scope_id,
    text,
    limit: 1,
  });
  const [match] = matches;
  if (!match) return undefined;
  const { id, title, type_codes, types } = await commands.wikiProfileGet({
    profile_id: match.profile_id,
  });
  const names = type_codes
    .flatMap((code) => types.find((type) => type.code === code)?.name ?? [])
    .join(", ");
  return {
    id,
    message: t(
      match.role === "primary"
        ? "wiki_browse.new.same_main"
        : "wiki_browse.new.same_alias",
      {
        title,
        name: match.matched_text,
        types: names ? t("wiki_browse.new.same_types", { types: names }) : "",
      },
    ),
  };
}
