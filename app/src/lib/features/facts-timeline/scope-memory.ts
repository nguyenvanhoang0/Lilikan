// Phạm vi xem của từng Truyện, giữ tới khi đóng app (phiếu P-F68).
import { WHOLE_STORY } from "./facts";

const scopes = new Map<string, string>();

export function lastScope(storyId: string): string {
  return scopes.get(storyId) ?? WHOLE_STORY;
}

export function rememberScope(storyId: string, scope: string): void {
  scopes.set(storyId, scope);
}
