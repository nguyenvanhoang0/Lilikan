// Sổ đăng ký màn (phiếu P-B62). Mỗi phiếu màn chỉ thêm một thư mục `lib/features/<tên>/`; vỏ tự gom các tệp
// đăng ký bằng glob nên không có danh sách chung để hai người cùng sửa.
import type { Component } from "svelte";
import { isTauri } from "../bridge/runtime";

export type FeaturePlace =
  "page" | "library" | "story" | "tab" | "tool" | "settings";

export interface FeatureViewProps {
  // Phần sau dấu `?` của tuyến.
  params: URLSearchParams;
  // Về nơi đã mở màn.
  onback: () => void;
}

export interface FeatureView {
  // Duy nhất trong toàn app, chỉ gồm a–z, 0–9, gạch nối; dùng trong tuyến `#/p/<id>`.
  id: string;
  // Nơi màn sẽ nằm trong app.
  place: FeaturePlace;
  titleKey: string;
  order: number;
  component: Component<FeatureViewProps>;
}

type Register = readonly FeatureView[];

const real = import.meta.glob<Register>("../features/*/register.ts", {
  eager: true,
  import: "default",
});

// Nạp đồng bộ để app dựng xong cùng lúc trang tải xong như trước. Bản phát hành thay `DEV` bằng `false` nên bỏ hẳn
// các tệp này; `tests/support/test-release-build.js` canh việc đó.
const samples: Record<string, Register> = import.meta.env.DEV
  ? import.meta.glob<Register>(
      ["../features/*/register.sample.ts", "./demo/register.sample.ts"],
      { eager: true, import: "default" },
    )
  : {};

// Màn mẫu và danh mục `#/p` chỉ có ở bản dev trên trình duyệt, không có trong cửa sổ Tauri và bản phát hành.
export function previewsAvailable(): boolean {
  return import.meta.env.DEV && !isTauri();
}

export function sortViews(views: Register): FeatureView[] {
  return [...views].sort(
    (a, b) => a.order - b.order || a.id.localeCompare(b.id),
  );
}

function select(registers: readonly Register[], place?: FeaturePlace) {
  return sortViews(
    registers
      .flat()
      .filter((view) => place === undefined || view.place === place),
  );
}

// Mọi màn của bản đang chạy, gồm cả màn mẫu khi có nạp.
export function featureViews(place?: FeaturePlace): readonly FeatureView[] {
  const shown = previewsAvailable() ? Object.values(samples) : [];
  return select([...Object.values(real), ...shown], place);
}

// Chỉ màn ở `register.ts`: Thư viện dùng để màn mẫu không lọt vào hình của app thật.
export function realFeatureViews(place?: FeaturePlace): readonly FeatureView[] {
  return select(Object.values(real), place);
}

export function findFeatureView(id: string): FeatureView | undefined {
  return featureViews().find((view) => view.id === id);
}
