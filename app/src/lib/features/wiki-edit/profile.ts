// Kiểu và phép sửa thuần của trang soạn hồ sơ (phiếu P-B66). Mỗi phép trả hồ sơ mới, để nơi giữ dữ liệu
// (bộ mẫu bây giờ, lệnh thật ở phiếu sau) chỉ việc thay bản cũ. Kiểu ở đây là phần kiểu sinh từ lõi chưa có.
import type { DocContent } from "../../editor/create-editor";
import { foldVi } from "../../text/fold-vi";

export interface WikiTypeEntry {
  type_code: string;
  name: string;
}

export interface WikiSectionEntry {
  section_code: string;
  name: string;
  // `["*"]` hoặc danh sách `type_code`, như `wiki_section_catalog.applies_to`.
  applies_to: readonly string[];
  // Mô-đun tắt thì mục không có trong danh sách.
  feature?: string;
}

// Trường gõ tay, trường đọc từ Quan hệ, trường tự tính từ liên kết.
export type AttributeSource = "typed" | "relation" | "computed";

export interface WikiAttribute {
  attribute_id: string;
  section_code: string;
  name: string;
  source: AttributeSource;
}

export type SectionItem =
  | { kind: "text"; item_id: string; title: string; text: string }
  | { kind: "quote"; item_id: string; profile_id: string };

export type WritingMode = "draft" | "fields";

export interface WikiProfile {
  id: string;
  title: string;
  types: readonly string[];
  // Bí danh, và tên của hồ sơ đã gộp vào hồ sơ này.
  other_names: readonly string[];
  // Mục đang hiện, và mục đã bỏ mà còn nội dung. Bỏ mục không đụng `bodies`, `values`, `items`.
  sections: readonly string[];
  dropped: readonly string[];
  bodies: Readonly<Record<string, DocContent>>;
  values: Readonly<Record<string, string>>;
  items: Readonly<Record<string, readonly SectionItem[]>>;
  mode: WritingMode;
}

// Phần của hồ sơ mà bộ chọn cần.
export type PickableProfile = Pick<WikiProfile, "id" | "title" | "other_names">;

// Có thì trang là hồ sơ mới: hiện ô tên, `listed` là đã vào danh sách.
export interface Naming {
  listed: boolean;
  oncreate: (title: string) => void;
}

export type TextItem = Extract<SectionItem, { kind: "text" }>;

export type ProfileEdit = (profile: WikiProfile) => WikiProfile;

export function blankProfile(id: string, title = ""): WikiProfile {
  return {
    id,
    title,
    types: [],
    other_names: [],
    sections: [],
    dropped: [],
    bodies: {},
    values: {},
    items: {},
    mode: "draft",
  };
}

export const newId = (): string => crypto.randomUUID();

export function docText(content: DocContent | undefined): string {
  if (!content) return "";
  if (content.text !== undefined) return content.text;
  return (content.content ?? []).map(docText).join(" ").trim();
}

// Dấu phân cảnh không có chữ nhưng vẫn là nội dung tác giả đặt.
function hasBody(content: DocContent | undefined): boolean {
  return (
    docText(content).trim() !== "" ||
    (content?.content ?? []).some(({ type }) => type === "horizontalRule")
  );
}

export function sectionHasContent(
  profile: WikiProfile,
  code: string,
  attributes: readonly WikiAttribute[],
): boolean {
  return (
    hasBody(profile.bodies[code]) ||
    (profile.items[code] ?? []).length > 0 ||
    attributes.some(
      ({ section_code, attribute_id }) =>
        section_code === code && !!profile.values[attribute_id]?.trim(),
    )
  );
}

// Trang mới chưa có gì để mất: chưa nhãn, chưa mục, chưa chữ. Tên không tính, vì nó đang trùng.
export function isBlank(profile: WikiProfile): boolean {
  return (
    profile.types.length === 0 &&
    profile.sections.length === 0 &&
    profile.dropped.length === 0 &&
    !Object.values(profile.bodies).some(hasBody) &&
    !Object.values(profile.values).some((value) => value.trim())
  );
}

const without = (codes: readonly string[], code: string): string[] =>
  codes.filter((candidate) => candidate !== code);

export const showSection =
  (code: string): ProfileEdit =>
  (profile) => ({
    ...profile,
    sections: [...without(profile.sections, code), code],
    dropped: without(profile.dropped, code),
  });

// Mục trống bỏ là hết; mục có nội dung còn dòng «Hiện lại».
export const dropSection =
  (code: string, hasContent: boolean): ProfileEdit =>
  (profile) => ({
    ...profile,
    sections: without(profile.sections, code),
    dropped: hasContent
      ? [...without(profile.dropped, code), code]
      : without(profile.dropped, code),
  });

export const setType =
  (code: string, on: boolean): ProfileEdit =>
  (profile) => ({
    ...profile,
    types: on
      ? [...without(profile.types, code), code]
      : without(profile.types, code),
  });

export const setValue =
  (attributeId: string, value: string): ProfileEdit =>
  (profile) => ({
    ...profile,
    values: { ...profile.values, [attributeId]: value },
  });

export const setBody =
  (code: string, content: DocContent): ProfileEdit =>
  (profile) => ({
    ...profile,
    bodies: { ...profile.bodies, [code]: content },
  });

export const setMode =
  (mode: WritingMode): ProfileEdit =>
  (profile) => ({ ...profile, mode });

const editItems =
  (
    code: string,
    update: (items: readonly SectionItem[]) => readonly SectionItem[],
  ): ProfileEdit =>
  (profile) => ({
    ...profile,
    items: { ...profile.items, [code]: update(profile.items[code] ?? []) },
  });

export const addItem = (code: string, item: SectionItem): ProfileEdit =>
  editItems(code, (items) => [...items, item]);

export const removeItem = (code: string, itemId: string): ProfileEdit =>
  editItems(code, (items) => items.filter(({ item_id }) => item_id !== itemId));

// Thay đúng mục mang cùng `item_id`, giữ vị trí trong danh sách: dùng cho sửa chữ, tách và hoàn tác tách.
export const replaceItem = (code: string, item: SectionItem): ProfileEdit =>
  editItems(code, (items) =>
    items.map((current) => (current.item_id === item.item_id ? item : current)),
  );

export function paragraph(text: string): DocContent {
  return {
    type: "doc",
    content: [{ type: "paragraph", content: [{ type: "text", text }] }],
  };
}

export interface NameMatch {
  profile: WikiProfile;
  // Khớp ở tên chính; ngược lại là bí danh hay tên của hồ sơ đã gộp.
  main: boolean;
}

// Trùng tên khi giống nhau sau khi bỏ dấu và khoảng trắng hai đầu; khớp đủ dấu xếp trước, như lõi.
export function findSameName(
  name: string,
  profiles: readonly WikiProfile[],
  selfId?: string,
): NameMatch | undefined {
  const exact = name.trim().normalize("NFC");
  const folded = foldVi(exact);
  if (!folded) return undefined;
  const matches = profiles
    .filter(({ id }) => id !== selfId)
    .flatMap((profile) =>
      [profile.title, ...profile.other_names].map((text, index) => ({
        profile,
        main: index === 0,
        text: text.trim().normalize("NFC"),
      })),
    )
    .filter(({ text }) => foldVi(text) === folded);
  return matches.find(({ text }) => text === exact) ?? matches[0];
}
