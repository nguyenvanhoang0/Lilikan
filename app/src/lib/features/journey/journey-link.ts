// Mở Hành trình viết ở đúng tab, phạm vi, kỳ và phiên bằng tham số của tuyến (phiếu P-F49, ca 9 và 10).
import type { StoryId } from "../../types/gen/StoryId";
import {
  DEFAULT_FILTER,
  localDay,
  periodWith,
  type JourneyFilter,
  type JourneyTab,
} from "./journey";

export interface JourneyPlace {
  readonly tab: JourneyTab;
  readonly filter: JourneyFilter;
  // Phiên cần đưa tới.
  readonly session?: string;
}

interface JourneyGoto {
  readonly story: StoryId;
  readonly tab: "sessions" | "milestones";
  readonly scope: "story" | "all";
  // Ngày phải thấy được trong kỳ.
  readonly day?: string;
  readonly session?: string;
}

export const journeyParams = (place: JourneyGoto): URLSearchParams =>
  new URLSearchParams(Object.entries(place));

const DAY = /^\d{4}-\d{2}-\d{2}$/;

// Tham số lạ hoặc ngày sai thì mở như thường.
export function readPlace(
  params: URLSearchParams,
  today = localDay(Date.now()),
): JourneyPlace {
  const day = params.get("day") ?? "";
  const valid = DAY.test(day) && !Number.isNaN(Date.parse(day));
  return {
    tab: params.get("tab") === "milestones" ? "milestones" : "sessions",
    filter: {
      scope: params.get("scope") === "all" ? "all" : DEFAULT_FILTER.scope,
      through: valid ? periodWith(today, day) : null,
    },
    session: params.get("session") ?? undefined,
  };
}
