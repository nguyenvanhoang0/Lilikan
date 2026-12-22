// Những gì mở được trong Soạn thảo nhiều tab (phiếu P-B63). Nơi đặt màn đưa vào qua props;
// phiếu nối dây thay bản mẫu bằng Doc thật và danh sách màn của vỏ.
import type { DocContent } from "../../editor/create-editor";
import type { FeatureView } from "../../shell/registry";
import type { NewFrame } from "./tabs";

export interface StudioDoc extends NewFrame {
  // Dòng nhỏ trên tên tài liệu, ví dụ «Mùa gió chướng › Quyển 2».
  readonly kicker: string;
  readonly lang: string;
  readonly content: DocContent;
}

// Màn mở được thành tab: phần của `FeatureView` mà Soạn thảo cần.
export type StudioView = Pick<FeatureView, "id" | "titleKey" | "component">;
