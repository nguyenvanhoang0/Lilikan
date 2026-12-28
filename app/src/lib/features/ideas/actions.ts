// Các lệnh trang Ý tưởng nhận qua props (phiếu P-B68); phiếu nối lệnh chỉ thay nguồn.
import type { IdeaTag } from "../../types/gen/IdeaTag";
import type { AttachTarget, IdeaUse, ScopedTag, UseCode } from "./ideas";

export interface TagActions {
  // Tên đã có trong phạm vi thì trả tag đang có.
  oncreatetag: (scopeId: string, name: string) => IdeaTag;
  // Trả `false` khi tên trùng tag khác cùng phạm vi.
  onrenametag: (tagId: string, name: string) => boolean;
  onremovetag: (tagId: string) => void;
}

// Hộp «Quản lý tag» chung cho trang mẫu và kho thật. Lệnh ghi trả câu lỗi thì hộp ở lại (phiếu P-E06).
export type AttachOutcome = string | (() => void);

type Outcome = Promise<string | undefined> | string | undefined;

export interface TagManagerActions {
  oncreate: (scopeId: string, name: string) => Outcome;
  onrename: (tag: ScopedTag, name: string) => Outcome;
  onremove: (tag: ScopedTag) => Outcome;
  // Số ý đang gắn, kể cả ý ở Lưu trữ, vì lõi xóa hết liên kết.
  oncount: (tag: ScopedTag) => Promise<number> | number;
}

export interface DetailActions {
  onbody: (ideaId: string, body: string) => void;
  onlinktag: (ideaId: string, tagId: string, linked: boolean) => void;
  oncreatetag: TagActions["oncreatetag"];
  onuse: (ideaId: string, useId: string, code: UseCode) => void;
  // Trả mã nơi dùng mới, hoặc `null` khi đích đang gắn sẵn và không có gì đổi.
  onattach: (ideaId: string, target: AttachTarget) => string | null;
  ondetach: (ideaId: string, useId: string) => void;
  // Trả nguyên nơi dùng đã gỡ; `false` khi đích đã được gắn lại (`conflict.state`).
  onrestoreuse: (useId: string) => boolean;
  onopenuse: (use: IdeaUse) => void;
  onignorename: (ideaId: string) => void;
  onrestorename: (ideaId: string) => void;
  oncreateprofile: (name: string) => void;
}
