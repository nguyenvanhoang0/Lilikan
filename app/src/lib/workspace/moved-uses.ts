// Số chỗ của Truyện sẽ nối sang bản riêng khi chép một hồ sơ Dùng chung, để mọi màn hỏi cùng một con số (phiếu P-U14).
import type { WikiMovedUses } from "../types/gen/WikiMovedUses";

export function movedUsesTotal({
  text_links,
  attribute_refs,
  skill_nodes,
}: WikiMovedUses): number {
  return text_links + attribute_refs + skill_nodes;
}
