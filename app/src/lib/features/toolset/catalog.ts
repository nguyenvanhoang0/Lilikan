// Danh mục mô-đun, cách viết, gói cho màn Bộ công cụ (phiếu P-E04), từ bản sinh của `danh_muc_ma.toml`.
// Tên cho tác giả ở `vi.json`; bộ thử Node so tên đó với danh mục.
import { TOOL_CATALOG } from "../../types/gen/tool-catalog";

export interface ToolModule {
  readonly id: string;
  // Mô-đun gốc phải bật cùng.
  readonly requires: readonly string[];
  readonly features: readonly {
    readonly key: string;
    readonly level: "basic" | "adv";
    // Bản này chưa có màn hay lệnh nào cho tính năng đó (phiếu P-F62).
    readonly missing?: boolean;
  }[];
}

export interface ToolKit {
  readonly key: string;
  readonly features: readonly string[];
}

interface Catalog {
  readonly modules: readonly ToolModule[];
  readonly bases: readonly ToolKit[];
  readonly packs: readonly (ToolKit & { readonly group: string })[];
  readonly packGroups: readonly { readonly key: string }[];
  readonly newStoryBase: string;
}

// Thứ tự hàng theo A22 mục 1. Mô-đun danh mục thêm sau mà chưa có chỗ thì xuống cuối.
const ROW_ORDER = [
  "m01_idea",
  "m02_wiki",
  "m03_rel",
  "m06_prop",
  "m04_tl",
  "m05_cal",
  "m07_moc",
  "m08_journey",
  "m09_pub",
  "m10_tr",
];
const place = ({ id }: ToolModule): number => {
  const index = ROW_ORDER.indexOf(id);
  return index < 0 ? ROW_ORDER.length : index;
};

export const CATALOG: Catalog = {
  ...TOOL_CATALOG,
  modules: [...TOOL_CATALOG.modules].sort((a, b) => place(a) - place(b)),
};

// Bốn công cụ chạy theo cả Truyện và một công cụ theo cả Thư viện, như lõi: phạm vi nhỏ hơn không có giá trị riêng.
export const JOURNEY = "m08_journey";
const JOURNEY_FEATURE = "jour.goal";
const STORY_WIDE = ["m03_rel", "m05_cal", "m06_prop", "m07_moc"];
export const isStoryWide = (module: string): boolean =>
  STORY_WIDE.includes(module);

const MISSING = new Set(
  CATALOG.modules.flatMap(({ features }) =>
    features.filter(({ missing }) => missing).map(({ key }) => key),
  ),
);
export const isMissing = (feature: string): boolean => MISSING.has(feature);

// Nội dung của cách viết và các gói theo danh mục của bản đang chạy.
export function kitContent(
  base: string,
  packs: readonly string[],
): ReadonlySet<string> {
  return new Set(
    [
      ...CATALOG.bases.filter(({ key }) => key === base),
      ...CATALOG.packs.filter(({ key }) => packs.includes(key)),
    ].flatMap(({ features }) => features),
  );
}

// Gói đầu tiên vừa thêm mang Hành trình viết theo.
export const bringsJourney = (
  before: readonly string[],
  after: readonly string[],
): boolean =>
  CATALOG.packs.some(
    ({ key, features }) =>
      after.includes(key) &&
      !before.includes(key) &&
      features.includes(JOURNEY_FEATURE),
  );

// Công cụ và phần chưa có của một gói, cho dòng phụ ở danh sách gói.
export function packContent({ features }: ToolKit): {
  modules: readonly string[];
  missing: readonly string[];
} {
  return {
    modules: CATALOG.modules
      .filter((module) =>
        module.features.some(
          ({ key, missing }) => !missing && features.includes(key),
        ),
      )
      .map(({ id }) => id),
    missing: features.filter(isMissing),
  };
}
