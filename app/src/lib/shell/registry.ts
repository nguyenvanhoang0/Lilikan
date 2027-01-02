// Sổ đăng ký màn (phiếu P-B62). Mỗi phiếu màn chỉ thêm một thư mục `lib/features/<tên>/`; vỏ tự gom các tệp
// đăng ký bằng glob nên không có danh sách chung để hai người cùng sửa.
import type { Component } from "svelte";
import type { AppCommands } from "../bridge/app-commands";
import { isTauri } from "../bridge/runtime";
import type { ChapterId } from "../types/gen/ChapterId";
import type { DocTarget } from "../types/gen/DocTarget";
import type { LibraryId } from "../types/gen/LibraryId";

export type FeaturePlace =
  "page" | "library" | "story" | "tab" | "tool" | "settings";

// Cảnh cần tô và cuộn tới khi Chương của nó mở ra.
export interface OpenedScene {
  readonly chapter_id: ChapterId;
  readonly scene_id: string;
}

// Cột, bảng hay việc làm kèm khi mở một Doc từ «Thư viện chức năng» (phiếu P-F70).
export type WritingAid =
  | "versions"
  | "writing-checks"
  | "commands"
  | "quick"
  | "find"
  | "two_panes"
  | "focus";

export interface FeatureViewProps {
  // Phần sau dấu `?` của tuyến.
  params: URLSearchParams;
  // Về nơi đã mở màn.
  onback: () => void;
  // Tên của nơi đó; vắng khi chưa biết, như lúc mở lại app vào thẳng màn.
  backTo?: string | undefined;
  // Chỉ có ở màn `tab`: tab ẩn vẫn sống trong lúc viết ở tab khác, nên `true` lần nữa là lúc đọc lại.
  shown?: boolean;
  // Mở một Doc trong Soạn thảo (phiếu P-F26). `returnTo` là tham số màn nhận lại khi tác giả quay về. Chỉ có ở màn mở
  // bằng tuyến riêng.
  onopendoc?: (
    target: DocTarget,
    scene: OpenedScene | null,
    returnTo: URLSearchParams,
    aid?: WritingAid,
  ) => void;
}

export interface FeatureView {
  // Duy nhất trong toàn app, chỉ gồm a–z, 0–9, gạch nối; dùng trong tuyến `#/p/<id>`.
  id: string;
  // Nơi màn sẽ nằm trong app.
  place: FeaturePlace;
  titleKey: string;
  order: number;
  component: Component<FeatureViewProps>;
  // Nút trên ray công cụ (phiếu P-B64): nét vẽ của biểu tượng trong khung 24 × 24 và khóa nhãn ngắn. Thiếu thì
  // ray dùng biểu tượng chung và `titleKey`.
  iconPath?: string;
  shortKey?: string;
  // Mở không kèm tham số trong tuyến thì màn không có gì để hiện, nên Bảng lệnh bỏ qua.
  needsParams?: boolean;
  // Màn theo một Truyện (tham số `story`): Soạn thảo mở với Truyện của khung vừa viết (phiếu P-E99).
  needsStory?: boolean;
  // Mã tính năng: đang tắt thì Soạn thảo không có lối mở màn.
  feature?: string;
  // Màn `story` nằm trong hàng tab của trang Truyện, không có trang riêng (phiếu P-F18; A1.2 #119). Nhận
  // `params.story`. Màn `story` khác là liên kết ở đầu trang Truyện.
  storyTab?: boolean;
  // Nơi lõi xét `feature`; thiếu là ở Truyện. Phải trùng nơi chính màn đó hỏi, để lối mở và màn không nói khác nhau.
  featureScope?: "library";
  // Số hàng màn `library` đang hiện khi chưa lọc, cho số trên tab (phiếu P-E73). Vắng thì tab không có số.
  count?: (app: AppCommands, libraryId: LibraryId | null) => Promise<number>;
}

type Register = readonly FeatureView[];

const real = import.meta.glob<Register>("../features/*/register.ts", {
  eager: true,
  import: "default",
});

let samples: readonly Register[] = [];

// Màn mẫu và danh mục `#/p` chỉ có ở bản dev trên trình duyệt, không có trong cửa sổ Tauri và bản phát hành.
export function previewsAvailable(): boolean {
  return import.meta.env.DEV && !isTauri();
}

let sampleLoad: Promise<void> | undefined;
let samplesReady = !previewsAvailable();

export function sampleViewsReady(): boolean {
  return samplesReady;
}

// Cửa sổ Tauri không tải tệp mẫu nào. Lệnh import nằm trong nhánh DEV để bản phát hành bỏ hẳn các tệp đó.
export function loadSampleViews(): Promise<void> {
  sampleLoad ??= importSamples();
  return sampleLoad;
}

async function importSamples(): Promise<void> {
  if (import.meta.env.DEV && previewsAvailable()) {
    const files = import.meta.glob<Register>(
      ["../features/*/register.sample.ts", "./demo/register.sample.ts"],
      { import: "default" },
    );
    samples = await Promise.all(Object.values(files).map((load) => load()));
    samplesReady = true;
  }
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
  return select([...Object.values(real), ...samples], place);
}

// Chỉ màn ở `register.ts`: Thư viện dùng để màn mẫu không lọt vào hình của app thật.
export function realFeatureViews(place?: FeaturePlace): readonly FeatureView[] {
  return select(Object.values(real), place);
}

// Các tab sau «Quyển và Chương» của trang Truyện.
export function storyTabViews(): readonly FeatureView[] {
  return realFeatureViews("story").filter((view) => view.storyTab);
}

export function findFeatureView(id: string): FeatureView | undefined {
  return featureViews().find((view) => view.id === id);
}
