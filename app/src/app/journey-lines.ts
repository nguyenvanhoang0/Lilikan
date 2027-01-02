// Hai dòng của Hành trình viết dưới chỗ viết tiếp ở Thư viện (phiếu P-F49, ca 9 và 10): ghi chú mới nhất ở một phiên có
// sửa bài của chỗ viết tiếp, và cột mốc đứng đầu danh sách ghim.
import type { AppCommands } from "../lib/bridge/app-commands";
import { t } from "../lib/i18n/translate";
import type { DocId } from "../lib/types/gen/DocId";
import type { JourLatestNote } from "../lib/types/gen/JourLatestNote";
import type { JourMilestone } from "../lib/types/gen/JourMilestone";
import type { StoryId } from "../lib/types/gen/StoryId";
import { localDay, milestoneDay } from "../lib/features/journey/journey";
import { journeyParams } from "../lib/features/journey/journey-link";
import { dayLabel } from "../lib/features/journey/labels";

export interface JourneyLine {
  readonly text: string;
  // Mở Hành trình viết; `null` khi kho chưa có Truyện nào để mở cùng.
  readonly params: URLSearchParams | null;
}

export interface JourneyLines {
  // `key`: phiên và giờ tạo của ghi chú, để nhớ dòng đã ẩn.
  readonly note: (JourneyLine & { readonly key: string }) | null;
  readonly pin: JourneyLine | null;
}

// Bài của chỗ viết tiếp và Truyện chứa nó, `null` là bản thảo độc lập.
export interface ResumeDoc {
  readonly doc_id: DocId;
  readonly story_id: StoryId | null;
}

const NONE: JourneyLines = { note: null, pin: null };
const HIDDEN_KEY = "lilikan.resume-note-hidden";
const HIDDEN_KEPT = 50;

// Hai dòng chỉ nhắc thêm: đọc lỗi thì không hiện, chỗ viết tiếp vẫn dùng được.
export async function readJourneyLines(
  app: AppCommands,
  doc: ResumeDoc | null,
  now = Date.now(),
): Promise<JourneyLines> {
  try {
    const shelf = await app.libShelfList({
      title_filter: null,
      sort: null,
      offset: 0,
      limit: 1,
    });
    const id = shelf.library_id;
    if (
      id === null ||
      !(await app.features.isEnabled({ kind: "library", id }, "jour.goal"))
    )
      return NONE;
    const [note, pins] = await Promise.all([
      doc
        ? app.jourNoteLatestGet({ doc_id: doc.doc_id }).then((res) => res.note)
        : null,
      app.jourPinList({}).then((res) => res.pins),
    ]);
    // Bản thảo độc lập và cột mốc «Cá nhân» mở cùng Truyện của chỗ viết tiếp, không có thì Truyện đầu Kệ.
    const near = doc?.story_id ?? shelf.stories[0]?.story_id ?? null;
    const pinned = pins[0]?.milestone;
    return {
      note: note && noteLine(note, doc?.story_id ?? null, near),
      pin: pinned ? pinLine(pinned, near, localDay(now)) : null,
    };
  } catch {
    return NONE;
  }
}

function noteLine(
  note: JourLatestNote,
  home: StoryId | null,
  near: StoryId | null,
) {
  const key = `${note.session_id}:${String(note.created_utc_ms)}`;
  if (hiddenNotes().includes(key)) return null;
  return {
    key,
    text: note.body,
    params:
      near &&
      journeyParams({
        story: near,
        tab: "sessions",
        scope: home === null ? "all" : "story",
        day: note.local_day,
        session: note.session_id,
      }),
  };
}

function pinLine(
  milestone: JourMilestone,
  near: StoryId | null,
  today: string,
): JourneyLine {
  const own = milestone.scope === "personal" ? null : milestone.scope.story;
  const story = own ?? near;
  return {
    text: t("resume.journey.pin", {
      name: milestone.name,
      day: dayLabel(milestoneDay({ ...milestone, pinned: true }), today),
    }),
    params:
      story &&
      journeyParams({
        story,
        tab: "milestones",
        scope: own === null ? "all" : "story",
      }),
  };
}

// Dòng đã ẩn nhớ trên máy này, theo phiên và giờ tạo: Hoàn tác xóa ghi chú giữ giờ cũ nên vẫn ẩn, ghi chú mới hơn thì
// hiện lại. Không đọc hay ghi được `localStorage` thì coi như chưa ẩn gì.
export function hideNote(key: string): void {
  const kept = [...hiddenNotes().filter((item) => item !== key), key];
  try {
    localStorage.setItem(HIDDEN_KEY, JSON.stringify(kept.slice(-HIDDEN_KEPT)));
  } catch {
    // Lần mở app sau hiện lại.
  }
}

function hiddenNotes(): string[] {
  try {
    const stored: unknown = JSON.parse(
      localStorage.getItem(HIDDEN_KEY) ?? "null",
    );
    return Array.isArray(stored)
      ? stored.filter((item) => typeof item === "string")
      : [];
  } catch {
    return [];
  }
}
