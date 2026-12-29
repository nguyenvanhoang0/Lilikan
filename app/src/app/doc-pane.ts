// Phần của khung viết `DocPane` mà Studio dùng (phiếu P-B95): nhận quyền sửa, và những gì đầu trang, menu ⋯ đọc.
import type { DocEditor } from "../lib/editor/create-editor";
import type { EdDocOpenRes } from "../lib/types/gen/EdDocOpenRes";
import type { EditPane } from "../lib/workspace/edit-handover";

export interface SavedBody {
  readonly revisionId: string;
  readonly plainText: () => string;
}

export interface DocPaneApi extends EditPane {
  openedDoc(): EdDocOpenRes | null;
  openingLine(): string;
  isUnsaved(): boolean;
  hasUnsaved(): boolean;
  revisionId(): string | undefined;
  // Trình soạn mà thanh định dạng tác động: khung đang sửa được và đang thấy trên màn; không thì `null`.
  formatEditor(): DocEditor | null;
  canFind(): boolean;
  find(withReplace: boolean): Promise<void>;
  savedBody(): Promise<SavedBody | null>;
}
