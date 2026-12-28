// Phần của khung viết `DocPane` mà đầu trang và menu ⋯ của Studio đọc (phiếu P-B95).
import type { EdDocOpenRes } from "../lib/types/gen/EdDocOpenRes";

export interface SavedBody {
  readonly revisionId: string;
  readonly plainText: () => string;
}

export interface DocPaneApi {
  openedDoc(): EdDocOpenRes | null;
  openingLine(): string;
  isUnsaved(): boolean;
  hasUnsaved(): boolean;
  revisionId(): string | undefined;
  canFind(): boolean;
  find(withReplace: boolean): Promise<void>;
  savedBody(): Promise<SavedBody | null>;
}
