// Nơi giữ hồ sơ mẫu trong bộ nhớ, dùng chung giữa `wiki-new-sample` và `wiki-edit-sample` (phiếu P-B66). Tải lại trang thì về
// như đầu. Phiếu nối lệnh thay tệp này bằng nguồn thật.
import { createSubscriber } from "svelte/reactivity";
import {
  blankProfile,
  newId,
  paragraph,
  replaceItem,
  showSection,
  type ProfileEdit,
  type TextItem,
  type WikiProfile,
} from "./profile";
import { SAMPLE_EMPTY_PROFILE, SAMPLE_PROFILES } from "./sample";

interface SampleData {
  profiles: readonly WikiProfile[];
  // Trang chưa vào danh sách hồ sơ.
  drafts: readonly WikiProfile[];
  hiddenAttributes: readonly string[];
}

let data: SampleData = {
  profiles: SAMPLE_PROFILES,
  drafts: [SAMPLE_EMPTY_PROFILE],
  hiddenAttributes: [],
};
let notify: () => void = () => undefined;

// Báo cho màn đang vẽ đọc lại khi dữ liệu đổi, như chỗ giữ thông báo ở `shell/toast.ts`.
const subscribe = createSubscriber((update) => {
  notify = update;
  return () => {
    notify = () => undefined;
  };
});

function change(next: Partial<SampleData>): void {
  data = { ...data, ...next };
  notify();
}

export function listedProfiles(): readonly WikiProfile[] {
  subscribe();
  return data.profiles;
}

export function hiddenAttributeIds(): readonly string[] {
  subscribe();
  return data.hiddenAttributes;
}

export function findProfile(id: string): WikiProfile | undefined {
  subscribe();
  return [...data.profiles, ...data.drafts].find((entry) => entry.id === id);
}

// Sửa theo ID trên bản hiện tại, để Hoàn tác bấm muộn không ghi đè chữ gõ sau đó.
export function editProfile(id: string, update: ProfileEdit): void {
  const apply = (profile: WikiProfile) =>
    profile.id === id ? update(profile) : profile;
  change({
    profiles: data.profiles.map(apply),
    drafts: data.drafts.map(apply),
  });
}

export function startDraft(): string {
  const id = newId();
  change({ drafts: [SAMPLE_EMPTY_PROFILE, blankProfile(id)] });
  return id;
}

export function createProfile(id: string, title: string): void {
  const draft = data.drafts.find((profile) => profile.id === id);
  if (!draft) return;
  change({
    drafts: data.drafts.filter((profile) => profile.id !== id),
    profiles: [...data.profiles, { ...draft, title }],
  });
}

// Ẩn trường áp cho cả Truyện (cột `hidden` của `wiki_attribute_defs`), giá trị ở từng hồ sơ giữ nguyên.
export function setAttributeHidden(id: string, hidden: boolean): void {
  const others = data.hiddenAttributes.filter((attribute) => attribute !== id);
  change({ hiddenAttributes: hidden ? [...others, id] : others });
}

// Trả ID hồ sơ vừa tạo và hàm hoàn tác: bỏ hồ sơ vừa tạo, mọi trích dẫn tới nó, và đặt mục viết tại chỗ về đúng vị trí.
export function splitItem(
  profileId: string,
  sectionCode: string,
  item: TextItem,
  typeCode: string,
): { id: string; undo: () => void } {
  const id = newId();
  change({
    profiles: [
      ...data.profiles,
      {
        ...blankProfile(id, item.title),
        types: [typeCode],
        sections: ["overview", "sources"],
        bodies: item.text.trim() ? { overview: paragraph(item.text) } : {},
      },
    ],
  });
  editProfile(
    profileId,
    replaceItem(sectionCode, {
      kind: "quote",
      item_id: item.item_id,
      profile_id: id,
    }),
  );
  const undo = () => {
    editProfile(profileId, (profile) =>
      replaceItem(
        sectionCode,
        item,
      )(
        // Mục nguồn đã bỏ trong lúc chờ thì hiện lại, để tác giả thấy nội dung vừa trả về.
        profile.dropped.includes(sectionCode)
          ? showSection(sectionCode)(profile)
          : profile,
      ),
    );
    change({
      profiles: data.profiles
        .filter((profile) => profile.id !== id)
        .map((profile) => ({
          ...profile,
          items: Object.fromEntries(
            Object.entries(profile.items).map(([code, items]) => [
              code,
              items.filter(
                (entry) => entry.kind === "text" || entry.profile_id !== id,
              ),
            ]),
          ),
        })),
    });
  };
  return { id, undo };
}
