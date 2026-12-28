// Phần của khung viết `DocPane` mà Studio dùng (phiếu P-B95): nhận quyền sửa, và những gì đầu trang, menu ⋯ đọc.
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
  canFind(): boolean;
  find(withReplace: boolean): Promise<void>;
  savedBody(): Promise<SavedBody | null>;
}
