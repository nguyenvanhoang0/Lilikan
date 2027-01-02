// Bảng thuật ngữ của một Truyện, giữ lại để xem lần lượt nhiều hồ sơ Wiki mà mỗi bảng chỉ đọc một lần (phiếu P-F76
// Phần 2). Bỏ khi đổi kho hoặc sau một lượt ghi có thể làm bảng khác đi.
import type { StoryId } from "../types/gen/StoryId";
import type { TrTermPair } from "../types/gen/TrTermPair";
import type { TrTermRow } from "../types/gen/TrTermRow";
import type { WritingCommands } from "./commands";

export interface TermTable {
  readonly pair: TrTermPair;
  readonly terms: readonly TrTermRow[];
}

export interface StoryTermTables {
  // Tính năng Thuật ngữ bản dịch đang bật ở Truyện.
  readonly enabled: boolean;
  // Một bảng cho mỗi cặp ngôn ngữ, theo thứ tự của lõi.
  readonly tables: readonly TermTable[];
}

export interface StoryTerms {
  read(storyId: StoryId): Promise<StoryTermTables>;
  // Gọi lại khi kết quả đã nhớ không còn đúng; trả hàm thôi nghe.
  onchange(listener: () => void): () => void;
}

type ListTerms = Pick<WritingCommands, "trTermList">;

// Gộp và gỡ gộp đổi hồ sơ mà thuật ngữ trỏ tới; nhập gói có thể thêm thuật ngữ vào Truyện đang có.
const CHANGING = [
  "trTermCopy",
  "trTermRemove",
  "trTermSave",
  "trTermStatusSet",
  "vaultImport",
  "wikiMergeUndo",
  "wikiProfileMerge",
] as const satisfies readonly (keyof WritingCommands)[];

async function readTables(
  { trTermList }: ListTerms,
  story_id: StoryId,
): Promise<StoryTermTables> {
  const first = await trTermList({ story_id, pair: null });
  const tables = await Promise.all(
    first.pairs.map(async ({ source_lang, target_lang }) => {
      const pair = { source_lang, target_lang };
      const shown =
        first.pair?.source_lang === source_lang &&
        first.pair.target_lang === target_lang;
      const { terms } = shown ? first : await trTermList({ story_id, pair });
      return { pair, terms };
    }),
  );
  return { enabled: first.enabled, tables };
}

// Trả các lệnh ghi đã được nghe cùng bộ đọc; mọi màn dùng chung nên không màn nào phải tự báo bảng đã đổi.
export function watchStoryTerms<T extends WritingCommands>(
  commands: T,
  vaultFolder: () => string | null,
): {
  readonly writes: Partial<WritingCommands>;
  readonly storyTerms: StoryTerms;
} {
  let folder = vaultFolder();
  const kept = new Map<StoryId, Promise<StoryTermTables>>();
  const listeners = new Set<() => void>();

  const changed = () => {
    kept.clear();
    for (const listener of [...listeners]) listener();
  };

  const writes = Object.fromEntries(
    CHANGING.map((name) => [
      name,
      (req: unknown) => {
        const result = (commands[name] as (req: unknown) => Promise<unknown>)(
          req,
        );
        // Lượt lỗi vẫn có thể đã tới kho.
        void result.then(changed, changed);
        return result;
      },
    ]),
  ) as Partial<WritingCommands>;

  return {
    writes,
    storyTerms: {
      read(storyId) {
        if (folder !== vaultFolder()) {
          folder = vaultFolder();
          kept.clear();
        }
        const found = kept.get(storyId);
        if (found) return found;
        const reading = readTables(commands, storyId);
        kept.set(storyId, reading);
        reading.catch(() => {
          if (kept.get(storyId) === reading) kept.delete(storyId);
        });
        return reading;
      },
      onchange(listener) {
        listeners.add(listener);
        return () => listeners.delete(listener);
      },
    },
  };
}
