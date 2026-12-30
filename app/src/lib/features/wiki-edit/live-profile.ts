// Chiếu hồ sơ của kho thật lên kiểu của trang soạn (phiếu P-E31).
import { isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";
import type { LibraryId } from "../../types/gen/LibraryId";
import type { ScopeTarget } from "../../types/gen/ScopeTarget";
import type { StoryId } from "../../types/gen/StoryId";
import type { WikiAttributeInput } from "../../types/gen/WikiAttributeInput";
import type { WikiFieldValue } from "../../types/gen/WikiFieldValue";
import type { WikiProfileGetRes } from "../../types/gen/WikiProfileGetRes";
import type { WikiProfileSection } from "../../types/gen/WikiProfileSection";
import type { WikiValueKind } from "../../types/gen/WikiValueKind";
import { numberText, parseNumber } from "./edit-cell.svelte";
import {
  blankProfile,
  type WikiProfile,
  type WikiSectionEntry,
  type WritingMode,
} from "./profile";

export const scopeOf = ({
  scope_id,
  shared,
}: Pick<WikiProfileGetRes, "scope_id" | "shared">): ScopeTarget =>
  shared
    ? { kind: "library", id: scope_id as LibraryId }
    : { kind: "story", id: scope_id as StoryId };

export const errorText = (error: unknown): string =>
  t(`loi.${isAppError(error) ? error.code : "internal.bug"}`);

export const hasCode = (error: unknown, code: string): boolean =>
  isAppError(error) && error.code === code;

const byPosition = (a: WikiProfileSection, b: WikiProfileSection) =>
  a.position - b.position;

// Mục lớn theo thứ tự trên trang, gồm cả mục đã bỏ: lõi đếm vị trí trên cả hai.
export const rootsOf = (read: WikiProfileGetRes): WikiProfileSection[] =>
  read.sections
    .filter(({ parent_code }) => parent_code === null)
    .sort(byPosition);

export const childrenOf = (
  read: WikiProfileGetRes,
  parent: string,
): WikiProfileSection[] =>
  read.sections
    .filter(({ parent_code }) => parent_code === parent)
    .sort(byPosition);

const isShown = ({ on_page, hidden }: WikiProfileSection) => on_page && !hidden;

export function projectProfile(
  read: WikiProfileGetRes,
  mode: WritingMode,
): WikiProfile {
  const roots = rootsOf(read);
  const kept = ({ code, fields, body }: WikiProfileSection) =>
    fields.length > 0 ||
    body !== undefined ||
    childrenOf(read, code).length > 0;
  return {
    ...blankProfile(read.id, read.title),
    types: read.type_codes,
    sections: roots.filter(isShown).map(({ code }) => code),
    // Mục trống bỏ là hết, vẫn thêm lại được ở «Thêm hoặc bỏ mục…».
    dropped: roots
      .filter((section) => !isShown(section) && kept(section))
      .map(({ code }) => code),
    mode,
  };
}

// Mục trên trang theo thứ tự của hồ sơ, rồi các mục gợi ý theo nhãn. Lõi đã lọc theo nhãn và tính năng.
export function sectionEntries(
  read: WikiProfileGetRes,
  shown: readonly string[],
  nameOf: (code: string, name: string | null) => string,
): WikiSectionEntry[] {
  const names = new Map<string, string>();
  for (const { code, name } of read.suggestions)
    names.set(code, nameOf(code, name));
  for (const { code, name } of rootsOf(read))
    names.set(code, nameOf(code, name ?? names.get(code) ?? null));
  const codes = new Set([
    ...shown,
    ...rootsOf(read).map(({ code }) => code),
    ...names.keys(),
  ]);
  return [...codes].map((section_code) => ({
    section_code,
    name: names.get(section_code) ?? section_code,
    applies_to: ["*"],
  }));
}

const LIST_SEPARATOR = ",";

export const refIds = (value: string): string[] =>
  value ? value.split(LIST_SEPARATOR) : [];
export const refValue = (ids: readonly string[]): string =>
  ids.join(LIST_SEPARATOR);

// Giá trị của kho dưới dạng chuỗi của ô: chữ đang hiện, ID lựa chọn, hoặc các ID hồ sơ.
export function cellValue(value: WikiFieldValue | null): string {
  switch (value?.kind) {
    case undefined:
      return "";
    case "text":
      return value.text;
    case "date":
      return value.date;
    case "number":
      return numberText(value.number);
    case "option":
      return value.id;
    case "ref":
      return refValue(value.targets.map(({ id }) => id));
  }
}

export function inputOf(
  kind: WikiValueKind,
  value: string,
): WikiAttributeInput | null {
  if (!value) return null;
  switch (kind) {
    case "text":
      return { kind, text: value };
    case "date":
      return { kind, date: value };
    case "number":
      return { kind, number: parseNumber(value) };
    case "option":
      return { kind, id: value };
    case "ref":
      return { kind, targets: refIds(value) };
  }
}
