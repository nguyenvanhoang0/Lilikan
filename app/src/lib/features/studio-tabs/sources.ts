// Những gì mở được trong Soạn thảo nhiều tab (phiếu P-B63). Nơi đặt màn đưa vào qua props;
// phiếu nối dây thay bản mẫu bằng Doc thật và danh sách màn của vỏ.
import type { Component } from "svelte";
import type { DocContent } from "../../editor/create-editor";
import type { NewFrame } from "./tabs";

export interface StudioDoc extends NewFrame {
  // Dòng nhỏ trên tên tài liệu, ví dụ «Mùa gió chướng › Quyển 2».
  readonly kicker: string;
  readonly lang: string;
  readonly content: DocContent;
}

// Cùng hình với `FeatureView` của vỏ (P-B62), chỉ lấy phần tab cần.
export interface StudioViewProps {
  params: URLSearchParams;
  onback: () => void;
}

export interface StudioView {
  readonly id: string;
  readonly titleKey: string;
  readonly component: Component<StudioViewProps>;
}
