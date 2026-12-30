// Nguồn hồ sơ Wiki của Bảng lệnh và Mở nhanh (phiếu P-F15). Đọc riêng, không chờ và không giữ chân danh sách Chương.
import type { AppCommands } from "../../bridge/app-commands";
import { isAppError } from "../../bridge/gen/commands";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { ScopeTarget } from "../../types/gen/ScopeTarget";
import type { WikiProfileListItem } from "../../types/gen/WikiProfileListItem";
import type { ProfileItem } from "./palette";

type ProfileCommands = Pick<
  AppCommands,
  | "features"
  | "libDocPlaceGet"
  | "libShelfList"
  | "vaultFolder"
  | "wikiProfileList"
>;

export interface ProfileSource {
  readonly profiles: readonly ProfileItem[];
  // Wiki đang tắt ở nơi đang viết.
  readonly off: boolean;
}

export const NO_PROFILES: ProfileSource = { profiles: [], off: false };

// Số hồ sơ mỗi lượt đọc, bằng mức lớn nhất lõi nhận.
const PAGE_SIZE = 500;

interface Remembered {
  readonly folder: string | null;
  readonly scopeId: string;
  readonly profiles: readonly ProfileItem[];
}
// Danh sách của lần mở trước ở cùng phạm vi, để kho nhiều hồ sơ có gợi ý ngay trong lúc đọc lại.
const remembered = new WeakMap<ProfileCommands, Remembered>();

// Truyện đang viết; bài ở Thư viện, hoặc không còn bản chính nào, thì là Thư viện.
async function scopeOf(
  commands: ProfileCommands,
  main: DocTarget | null,
): Promise<ScopeTarget | null> {
  const place = main && (await commands.libDocPlaceGet(main));
  if (place && place.story_id !== null)
    return { kind: "story", id: place.story_id };
  const { library_id } = await commands.libShelfList({
    offset: 0,
    limit: 1,
    title_filter: null,
    sort: null,
  });
  return library_id === null ? null : { kind: "library", id: library_id };
}

async function readAll(
  commands: ProfileCommands,
  scope_id: string,
): Promise<ProfileItem[]> {
  const found = new Map<string, WikiProfileListItem>();
  const typeNames = new Map<string, string>();
  let after: string | undefined;
  do {
    const page = await commands.wikiProfileList({
      scope_id,
      limit: PAGE_SIZE,
      ...(after !== undefined && { after }),
    });
    for (const { code, name } of page.types ?? []) typeNames.set(code, name);
    for (const item of page.items) found.set(item.id, item);
    after = page.next;
  } while (after !== undefined);
  return [...found.values()].map((item) => ({
    kind: "profile",
    ...item,
    type_name: item.types
      .flatMap((code) => typeNames.get(code) ?? [])
      .join(", "),
  }));
}

// `onready` nhận danh sách đã nhớ trước (nếu có), rồi danh sách vừa đọc.
export async function loadProfiles(
  commands: ProfileCommands,
  main: DocTarget | null,
  onready: (source: ProfileSource) => void,
): Promise<void> {
  const folder = commands.vaultFolder();
  const scope = await scopeOf(commands, main);
  if (scope === null) return onready(NO_PROFILES);
  try {
    if (!(await commands.features.isEnabled(scope, "wiki.prof")))
      return onready({ profiles: [], off: true });
    const last = remembered.get(commands);
    if (last?.folder === folder && last.scopeId === scope.id)
      onready({ profiles: last.profiles, off: false });
    const profiles = await readAll(commands, scope.id);
    if (commands.vaultFolder() === folder)
      remembered.set(commands, { folder, scopeId: scope.id, profiles });
    onready({ profiles, off: false });
  } catch (error) {
    if (!isAppError(error)) throw error;
    if (error.code !== "module.off" && error.code !== "contract.provider_off")
      throw error;
    commands.features.invalidate(scope);
    onready({ profiles: [], off: true });
  }
}
