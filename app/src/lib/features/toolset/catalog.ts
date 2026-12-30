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
  }[];
}

interface Catalog {
  readonly modules: readonly ToolModule[];
  readonly bases: readonly { readonly key: string }[];
  readonly packs: readonly { readonly key: string; readonly group: string }[];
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
