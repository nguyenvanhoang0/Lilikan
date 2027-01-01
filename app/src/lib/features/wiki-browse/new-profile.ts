// Phần đọc của trang tạo hồ sơ (phiếu P-E05): nơi hồ sơ thuộc về và hồ sơ trùng tên.
import type { AppCommands } from "../../bridge/app-commands";
import { t } from "../../i18n/translate";
import type { Story } from "../../types/gen/Story";
import { WORKSPACE_KEY } from "../../workspace/writing-session";
import { isWikiOff } from "./live";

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

// Mọi Truyện đang dùng của kho, kèm ID Thư viện.
export async function readShelf(
  commands: AppCommands,
): Promise<{ stories: Story[]; libraryId: string | null }> {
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
  return { stories, libraryId };
}

// `shared`: danh sách đang lọc «Dùng chung» thì hồ sơ mới cũng vào đó (phiếu P-F16).
export async function readScopes(
  commands: AppCommands,
  shared: boolean,
): Promise<ScopeChoices> {
  const { stories, libraryId } = await readShelf(commands);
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
    initial: (shared ? libraryId : null) ?? first?.story_id ?? libraryId ?? "",
    libraryId,
  };
}

export interface SameName {
  readonly id: string;
  readonly title: string;
  // Hồ sơ Dùng chung mà Truyện đang chọn chưa dùng (phiếu P-F16).
  readonly unused: boolean;
  // Câu đã dịch, nêu hồ sơ trùng ở tên chính hay ở tên khác.
  readonly message: string;
}

// Lõi trả cả tên chỉ khớp khi bỏ dấu, khớp đủ dấu xếp trước. «Thành» và «Thanh» là hai tên (P-G47).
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
  if (!match?.exact) return undefined;
  const { id, title, type_codes, types } = await commands.wikiProfileGet({
    profile_id: match.profile_id,
  });
  const names = type_codes
    .flatMap((code) => types.find((type) => type.code === code)?.name ?? [])
    .join(", ");
  return {
    id,
    title,
    unused: false,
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

// Hồ sơ Dùng chung trùng đúng tên mà Truyện chưa dùng. Trong Truyện chưa có tên này thì mới cần tra.
export async function findUnusedShared(
  commands: AppCommands,
  libraryId: string,
  text: string,
): Promise<SameName | undefined> {
  try {
    const { matches } = await commands.wikiProfileFind({
      scope_id: libraryId,
      text,
      limit: 1,
    });
    const [match] = matches;
    if (!match?.exact) return undefined;
    const { id, title } = await commands.wikiProfileGet({
      profile_id: match.profile_id,
    });
    return {
      id,
      title,
      unused: true,
      message: t(
        match.role === "primary"
          ? "wiki_browse.new.shared_main"
          : "wiki_browse.new.shared_alias",
        { title, name: match.matched_text },
      ),
    };
  } catch (error) {
    // Wiki tắt ở Thư viện không cản việc tạo trong Truyện.
    if (isWikiOff(error)) return undefined;
    throw error;
  }
}
