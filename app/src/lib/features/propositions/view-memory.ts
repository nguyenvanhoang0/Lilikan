// Câu lọc, cách xếp, cách nhóm của tab Mệnh đề, nhớ theo Truyện trên máy này (phiếu P-E42, HD-202). Khoảng Chương nhớ
// bằng ID vì số thứ tự đổi khi dời Chương. Không đọc hay ghi được `localStorage` thì coi như chưa nhớ gì.
import type { TlNarrativeChapter } from "../../types/gen/TlNarrativeChapter";
import { NO_FILTERS, type Filters, type ListView } from "./propositions";

const keyOf = (story: string) => `propositions.view.${story}`;

const oneOf = <T extends string>(
  value: unknown,
  choices: readonly T[],
): T | undefined => choices.find((choice) => choice === value);

export function rememberedView(
  story: string,
  chapters: readonly TlNarrativeChapter[],
): ListView | null {
  let saved: Record<string, unknown>;
  try {
    const raw: unknown = JSON.parse(localStorage.getItem(keyOf(story)) ?? "");
    if (typeof raw !== "object" || raw === null) return null;
    saved = raw as Record<string, unknown>;
  } catch {
    return null;
  }
  // Chương không còn thì bỏ đầu đó của khoảng.
  const numberOf = (id: unknown): string => {
    const at = chapters.findIndex(({ chapter_id }) => chapter_id === id);
    return at < 0 ? "" : String(at + 1);
  };
  return {
    filters: {
      status:
        oneOf<Filters["status"]>(saved.status, [
          "all",
          "open",
          "closed",
          "reopen",
          "not_started",
        ]) ?? "all",
      person: typeof saved.person === "string" ? saved.person : "",
      role:
        oneOf<Filters["role"]>(saved.role, [
          "any",
          "right",
          "wrong",
          "speak",
        ]) ?? NO_FILTERS.role,
      from: numberOf(saved.from),
      to: numberOf(saved.to),
    },
    sort: oneOf(saved.sort, ["created", "latest"]) ?? "created",
    group: oneOf(saved.group, ["none", "status", "person"]) ?? "none",
  };
}

export function rememberView(
  story: string,
  chapters: readonly TlNarrativeChapter[],
  { filters, sort, group }: ListView,
): void {
  const idOf = (no: string) => chapters[Number(no) - 1]?.chapter_id ?? null;
  try {
    localStorage.setItem(
      keyOf(story),
      JSON.stringify({
        ...filters,
        from: idOf(filters.from),
        to: idOf(filters.to),
        sort,
        group,
      }),
    );
  } catch {
    // Máy không cho ghi thì lần sau về mặc định.
  }
}
