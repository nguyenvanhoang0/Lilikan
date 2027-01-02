// Nơi đang viết cho công cụ trên ray và thanh nổi (phiếu P-B48). Soạn thảo đặt một lần; công cụ mới chỉ đăng ký ở
// `features/*/register.ts` rồi đọc ở đây, không thêm trường vào `FeatureViewProps`.
import type { Editor } from "@tiptap/core";
import { getContext, setContext } from "svelte";
import type { OpenedScene } from "../shell/registry";
import type { AppError } from "../types/gen/AppError";
import type { Chapter } from "../types/gen/Chapter";
import type { DocTarget } from "../types/gen/DocTarget";
import type { LibDocPlaceGetRes } from "../types/gen/LibDocPlaceGetRes";
import type { Volume } from "../types/gen/Volume";

export interface DocHome {
  // Null khi chưa đọc xong hoặc đọc lỗi.
  readonly place: LibDocPlaceGetRes | null;
  readonly error: AppError | null;
  // Chương của Truyện chứa Doc, theo thứ tự kể; null khi chưa đọc xong.
  readonly chapters: readonly Chapter[] | null;
  // Lượt đọc danh sách Chương gần nhất bị lỗi; khi đó `chapters` rỗng chứ không phải Truyện chưa có Chương.
  readonly chaptersError: AppError | null;
  readonly volumes: readonly Volume[];
}

export interface StudioContext {
  // Doc của khung có focus gần nhất còn thấy trên màn; không có thì khung đang sửa, rồi bản chính.
  readonly target: DocTarget;
  // Trình soạn của khung đó, kể cả khung chỉ đọc; null khi bài chưa mở xong.
  readonly editor: Editor | null;
  // Khung đang sửa và còn thấy trên màn, dù focus ở khung khác; null khi không khung nào sửa được (phiếu P-E29).
  readonly writing: {
    readonly target: DocTarget;
    readonly editor: Editor;
  } | null;
  homeOf: (doc: DocTarget) => DocHome;
  // Đọc lại chỗ của Doc, hoặc danh sách Chương của Truyện chứa nó, sau khi lỗi.
  retryHome: (doc: DocTarget) => void;
  // Chốt từ đang ghép rồi lưu khung đang sửa. Trả revision vừa lưu; lỗi thì ném, nơi dùng đổi
  // bằng `toAppError`.
  save: () => Promise<string>;
  // Cho thấy Doc trên màn, mở nó khi chưa khung nào giữ. `false`: không mở được, chỗ cũ giữ nguyên.
  show: (doc: DocTarget) => Promise<boolean>;
  // Như `show`, kèm tô và cuộn tới đoạn của một cảnh khi có. Đầu dải tab có nút về tab đang đứng, mang nhãn `back`.
  openScene: (
    doc: DocTarget,
    scene: OpenedScene | null,
    back: string,
  ) => Promise<boolean>;
}

const STUDIO = Symbol("studio");

export const provideStudio = (studio: StudioContext) =>
  setContext(STUDIO, studio);

// Màn mở được cả ngoài Soạn thảo thì nhận `undefined` ở đó.
export const studioIfOpen = (): StudioContext | undefined =>
  getContext<StudioContext | undefined>(STUDIO);

export function studioContext(): StudioContext {
  const studio = studioIfOpen();
  if (studio === undefined)
    throw new Error("studioContext() needs provideStudio() in a parent.");
  return studio;
}
