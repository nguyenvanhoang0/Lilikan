// Dữ liệu mẫu của hồ sơ đang dùng (phiếu P-B67), dựng từ `SAMPLE_WORKSPACE` và phần còn thiếu ghi ngay ở đây.
// Thay đổi giữ trong bộ nhớ; tải lại trang thì về như đầu.
import { createSubscriber } from "svelte/reactivity";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import {
  addAliases,
  usageGroups,
  type ArchiveRequest,
  type CommandOutcome,
  type MergeCandidate,
  type MergeRequest,
  type RenameRequest,
  type UndoOutcome,
  type UsageKind,
  type UsagePlace,
  type UsagePreview,
  type UsageProfile,
} from "./usage";

const SAU = "00000000-0000-0000-0000-000000000022";
const WHARF = "00000000-0000-0000-0000-000000000023";
const FERRYMAN = "7d0e4c51-3a86-5a0f-8f0b-6a1d2f0b9e31";
const NAMESAKE = "2b6f0f0e-5d0c-5c56-9a53-0c1f6f1f7a22";
const NEIGHBOR = "c1a5d3c8-90b7-5b6e-8f43-51f0a2d7e604";

const VOLUME_2 = "Quyển 2 · Gió chướng";
const VOLUME_3 = "Quyển 3 · Ra cửa sông";
const OTHER_STORY = "Chậu mai của ông Bảy";

// Hai ngưỡng điểm giống nhau của đặc tả 02/12 §4 (A20 mục 11). Điểm thật do lõi tính.
const LIKELY_SCORE = 70;
const LOW_SCORE = 40;

const TYPE_NAMES: Readonly<Record<string, string>> = {
  character: "Nhân vật",
  place: "Địa điểm",
};

function workspaceProfile(profileId: string): UsageProfile {
  const { objects, stories, wiki_merges, wiki_names } = SAMPLE_WORKSPACE;
  const profiles = SAMPLE_WORKSPACE.wiki_profiles;
  const profile = profiles.find((item) => item.profile_id === profileId);
  const scope = objects.find((item) => item.object_id === profileId);
  const type = SAMPLE_WORKSPACE.wiki_profile_types.find(
    (item) => item.profile_id === profileId,
  );
  const merged = wiki_merges
    .filter((item) => item.kept_profile_id === profileId)
    .flatMap((item) =>
      profiles.filter((other) => other.profile_id === item.merged_profile_id),
    );
  return {
    profile_id: profileId,
    title: profile?.title ?? "",
    type_name: TYPE_NAMES[type?.type_code ?? ""] ?? "",
    story_title:
      stories.find((item) => item.story_id === scope?.owner_scope_id)?.title ??
      "",
    summary: profile?.summary ?? "",
    aliases: [
      ...wiki_names
        .filter((item) => item.profile_id === profileId)
        .map((item) => item.name_text),
      ...merged.map((item) => item.title),
    ],
    archived: false,
  };
}

const SAU_PROFILE = workspaceProfile(SAU);
const character = (
  profile_id: string,
  title: string,
  aliases: readonly string[],
  story_title = SAU_PROFILE.story_title,
): UsageProfile => ({
  profile_id,
  title,
  type_name: SAU_PROFILE.type_name,
  story_title,
  summary: "",
  aliases,
  archived: false,
});

const PROFILES: readonly UsageProfile[] = [
  SAU_PROFILE,
  character(FERRYMAN, "Ông lái đò", ["Chú lái", "Lái Sáu", "Người chèo đò"]),
  character(NAMESAKE, "Ông Sáu", [], OTHER_STORY),
  character(NEIGHBOR, "Bà Tư", ["Bà Tư chợ"]),
  workspaceProfile(WHARF),
];

// Nhận xét của từng cặp với «Ông Sáu».
const MATCHES: Readonly<Record<string, { score: number; reason: string }>> = {
  [FERRYMAN]: {
    score: 82,
    reason: "Cùng nghề chèo đò ở Bến Gió; hai hồ sơ có thể là một người.",
  },
  [NEIGHBOR]: {
    score: 24,
    reason: "Hai hồ sơ khác người; chỉ gộp khi chắc là một.",
  },
};

function places(
  profile_id: string,
  kind: UsageKind,
  labels: readonly string[],
  extra: Partial<UsagePlace> = {},
): UsagePlace[] {
  return labels.map((label, index) => ({
    place_id: `${profile_id}/${kind}/${extra.volume ?? ""}/${extra.confirmed ?? true}/${index}`,
    profile_id,
    kind,
    label,
    volume: null,
    text: null,
    confirmed: true,
    ...extra,
  }));
}

const links = (
  profile_id: string,
  text: string,
  volume: string | null,
  labels: readonly string[],
  confirmed = true,
) => places(profile_id, "link", labels, { text, volume, confirmed });

const PLACES: readonly UsagePlace[] = [
  ...links(SAU, "Ông Sáu", VOLUME_2, [
    "Ch. 7 · Người bên sông",
    "Ch. 7 · Sau cơn mưa",
    "Ch. 8 · Đầu con nước",
    "Ch. 8 · Buổi chợ tan",
    "Ch. 9 · Người viết thư",
    "Ch. 10 · Về lại bến",
    "Ch. 11 · Lá thư gấp tư",
    "Ch. 11 · Bên giếng",
    "Ch. 12 · Cầu Bến Gió",
    "Ch. 12 · Dưới chân cầu",
    "Ch. 13 · Con nước ròng",
  ]),
  ...links(SAU, "Ông Sáu", VOLUME_3, ["Ch. 15 · Mũi ghe"]),
  // Chữ trùng tên nhưng chưa xác nhận: không đếm, không thay.
  ...links(
    SAU,
    "Ông Sáu",
    VOLUME_2,
    ["Ch. 9 · Người viết thư", "Ch. 14 · Ngọn đèn dầu"],
    false,
  ),
  ...places(SAU, "proposition", [
    "Ai giữ lá thư?",
    "Con đò ở đâu?",
    "Ai thấy nước dâng?",
    "Ai đóng cửa chợ?",
    "Hạnh đã gặp ai?",
    "Ai là người đưa tin?",
    "Ai giữ chìa khóa?",
    "Ai về trước đêm lũ?",
  ]),
  ...places(SAU, "relation", [
    "Hạnh · cha nuôi",
    "Bà Tư · láng giềng",
    "Chị Năm · biết mặt",
    "Ông Bảy · bạn cũ",
    "Bé Tí · người đưa đò",
    "Chợ nổi · làm việc ở",
  ]),
  ...places(SAU, "record", [
    "Ch. 7 · Đến bến",
    "Ch. 10 · Rời bến",
    "Ch. 12 · Gặp Hạnh",
    "Ch. 15 · Giữ con đò",
  ]),
  ...links(FERRYMAN, "ông lái đò", VOLUME_2, [
    "Ch. 7 · Cây bần",
    "Ch. 10 · Bóng xuồng",
    "Ch. 12 · Tiếng máy đò xa dần",
    "Ch. 13 · Con nước ròng",
    "Ch. 14 · Ngọn đèn dầu",
  ]),
  ...links(FERRYMAN, "ông lái đò", VOLUME_3, [
    "Ch. 28 · Cửa sông",
    "Ch. 31 · Về bến",
  ]),
  ...places(FERRYMAN, "relation", ["Hạnh · khách quen", "Bến Gió · làm ở"]),
  ...links(NAMESAKE, "Ông Sáu", null, [
    "Ch. 2 · Chậu mai trước ngõ",
    "Ch. 3 · Ngày hai mươi ba",
    "Ch. 5 · Bên hàng rào",
  ]),
  ...links(NEIGHBOR, "Bà Tư", VOLUME_2, [
    "Ch. 7 · Người bên sông",
    "Ch. 8 · Buổi chợ tan",
    "Ch. 9 · Người viết thư",
    "Ch. 11 · Bên giếng",
    "Ch. 12 · Dưới chân cầu",
  ]),
  ...places(NEIGHBOR, "relation", [
    "Hạnh · chủ nhà trọ",
    "Chị Năm · chị em",
    "Ông Bảy · hàng xóm",
    "Chợ nổi · bán ở",
  ]),
];

// Chỗ được thêm trong lúc hộp đang mở, chỉ ở `?case=stale`.
const ADDED_LINK: UsagePlace = {
  place_id: "added",
  profile_id: SAU,
  kind: "link",
  label: "Ch. 14 · Ngọn đèn dầu",
  volume: VOLUME_2,
  text: "Ông Sáu",
  confirmed: true,
};

export type SampleCase = "stale" | "undo_conflict";

export class WikiUsageStore {
  profiles = PROFILES;
  places: readonly UsagePlace[];
  rev = 1;

  #situation: ViewState;
  #case: SampleCase | null;
  #notify: () => void = () => undefined;
  #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  constructor(situation: ViewState, sampleCase: SampleCase | null) {
    this.#situation = situation;
    this.#case = sampleCase;
    this.places = situation === "first" ? [] : PLACES;
  }

  get situation(): ViewState {
    this.#subscribe();
    return this.#situation;
  }

  // Địa chỉ không nêu hồ sơ, hoặc nêu hồ sơ không có, thì mở «Ông Sáu».
  profile(id: string | null): UsageProfile {
    this.#subscribe();
    return this.#find(id) ?? this.#find(SAU) ?? SAU_PROFILE;
  }

  preview(profileId: string): UsagePreview {
    this.#subscribe();
    const kept = this.profile(profileId);
    return {
      rev: this.rev,
      usage:
        this.#situation === "loading"
          ? null
          : usageGroups(this.places, profileId),
      candidates: this.profiles
        .filter((item) => item.profile_id !== profileId)
        .map((item) => this.#candidate(kept, item)),
    };
  }

  previewOpened(): void {
    if (this.#case !== "stale") return;
    this.#case = null;
    this.#write({ places: [...this.places, ADDED_LINK] });
  }

  retry(): void {
    if (this.#situation !== "busy") return;
    this.#situation = "normal";
    this.#notify();
  }

  rename(id: string, request: RenameRequest): Promise<CommandOutcome> {
    return this.#run(request.expected_rev, () => {
      this.#write({
        profiles: this.#edit(id, (item) => ({
          title: request.title,
          aliases: addAliases(
            item.aliases,
            request.keep_alias ? [item.title] : [],
            request.title,
          ),
        })),
        places: request.replace_text
          ? this.places.map((place) =>
              place.profile_id === id &&
              place.kind === "link" &&
              place.confirmed
                ? { ...place, text: request.title }
                : place,
            )
          : this.places,
      });
    });
  }

  merge(id: string, request: MergeRequest): Promise<CommandOutcome> {
    const merged = this.#find(request.merged_profile_id);
    return this.#run(
      request.expected_rev,
      () => {
        if (!merged) return;
        this.#write({
          profiles: this.#edit(id, (item) => ({
            aliases: addAliases(
              item.aliases,
              [merged.title, ...merged.aliases],
              item.title,
            ),
          })).filter((item) => item !== merged),
          places: this.places.map((place) =>
            place.profile_id === merged.profile_id
              ? { ...place, profile_id: id }
              : place,
          ),
        });
      },
      this.#case === "undo_conflict" ? "link" : null,
    );
  }

  archive(id: string, request: ArchiveRequest): Promise<CommandOutcome> {
    return this.#run(request.expected_rev, () => {
      this.#write({ profiles: this.#edit(id, () => ({ archived: true })) });
    });
  }

  #find(id: string | null): UsageProfile | undefined {
    return this.profiles.find((item) => item.profile_id === id);
  }

  #edit(
    id: string,
    change: (item: UsageProfile) => Partial<UsageProfile>,
  ): UsageProfile[] {
    return this.profiles.map((item) =>
      item.profile_id === id ? { ...item, ...change(item) } : item,
    );
  }

  #candidate(kept: UsageProfile, item: UsageProfile): MergeCandidate {
    const match = MATCHES[item.profile_id];
    const score = match?.score ?? 0;
    return {
      ...item,
      usage: usageGroups(this.places, item.profile_id),
      block:
        item.story_title !== kept.story_title
          ? "other_story"
          : item.type_name !== kept.type_name
            ? "other_type"
            : null,
      reason: match?.reason ?? "",
      likely: score >= LIKELY_SCORE,
      confirm_twice: score < LOW_SCORE,
    };
  }

  #write(next: Partial<Pick<WikiUsageStore, "profiles" | "places">>): void {
    this.profiles = next.profiles ?? this.profiles;
    this.places = next.places ?? this.places;
    this.rev += 1;
    this.#notify();
  }

  // `changed`: nhóm có chỗ bị sửa ngay sau lượt này, nên Hoàn tác bị từ chối.
  #run(
    expectedRev: number,
    write: () => void,
    changed: UsageKind | null = null,
  ): Promise<CommandOutcome> {
    if (this.#situation === "busy") return Promise.resolve({ kind: "busy" });
    if (expectedRev !== this.rev) return Promise.resolve({ kind: "stale" });
    const before = { profiles: this.profiles, places: this.places };
    write();
    const undo = (): Promise<UndoOutcome> => {
      if (changed) return Promise.resolve({ kind: "conflict", changed });
      this.#write(before);
      return Promise.resolve({ kind: "done" });
    };
    return Promise.resolve({ kind: "done", undo });
  }
}

const stores = new Map<string, WikiUsageStore>();

// Mỗi tình huống một kho riêng, giữ qua các lần mở màn trong cùng trang.
export function sampleStore(
  situation: ViewState,
  sampleCase: string | null,
): WikiUsageStore {
  const known =
    sampleCase === "stale" || sampleCase === "undo_conflict"
      ? sampleCase
      : null;
  const key = `${situation}/${known ?? ""}`;
  let store = stores.get(key);
  if (!store) {
    store = new WikiUsageStore(situation, known);
    stores.set(key, store);
  }
  return store;
}
