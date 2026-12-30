// Hai lệnh dời mục trong menu ⋯, dùng cho cả mục lớn và mục nhỏ (A15 §3 «Thứ tự mục», phiếu P-E31).
import { t } from "../../i18n/translate";
import type { MenuItem } from "../../ui/overlay/menu";

const STEPS = { "move-up": -1, "move-down": 1 } as const;

export const moveStep = (command: string): -1 | 1 | undefined =>
  command === "move-up" || command === "move-down" ? STEPS[command] : undefined;

// `names` là tên các mục đang hiện theo thứ tự; menu ghi rõ đổi chỗ với mục nào.
export function moveItems(
  names: readonly string[],
  index: number,
  disabled: boolean,
): MenuItem[] {
  const above = names[index - 1];
  const below = names[index + 1];
  return [
    {
      id: "move-up",
      label: t("wiki_edit.live.move_up"),
      detail:
        above === undefined
          ? undefined
          : t("wiki_edit.live.move_swap", { section: above }),
      disabled: disabled || above === undefined,
      separatorBefore: true,
    },
    {
      id: "move-down",
      label: t("wiki_edit.live.move_down"),
      detail:
        below === undefined
          ? undefined
          : t("wiki_edit.live.move_swap", { section: below }),
      disabled: disabled || below === undefined,
    },
  ];
}
