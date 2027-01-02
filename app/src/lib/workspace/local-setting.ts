// Đọc, ghi một thiết lập trên máy có hạn chờ (phiếu P-G98, ca 6b): lõi im lặng thì thành `op.timeout`, màn không
// khóa mãi. Dùng chung cho Cài đặt chung và tab «Hoạt động trên máy này».
import type { WritingCommands } from "../bridge/commands";
import type { CfgLocalSetReq } from "../types/gen/CfgLocalSetReq";
import type { CfgLocalTarget } from "../types/gen/CfgLocalTarget";
import { toAppError } from "./autosave";
import { answered } from "./idea-writes";

export type LocalSettingReader = Pick<WritingCommands, "cfgLocalGet">;

export async function readLocalSetting(
  commands: LocalSettingReader,
  key: string,
  target: CfgLocalTarget | null = null,
) {
  return (await answered(commands.cfgLocalGet({ key, target }))).value;
}

// Một lượt gửi. `false` là chưa rõ đã vào kho chưa: gửi lại đúng yêu cầu này, cùng `op_id` (MHT-06). Cầu IPC ánh xạ
// lỗi vận chuyển sang `internal.bug`; lỗi dứt khoát như đầy đĩa thì ném ra ngay.
export async function sendLocalSetting(
  commands: Pick<WritingCommands, "cfgLocalSet">,
  request: CfgLocalSetReq,
): Promise<boolean> {
  try {
    await answered(commands.cfgLocalSet(request));
    return true;
  } catch (error) {
    const { code } = toAppError(error);
    if (code === "op.timeout" || code === "internal.bug") return false;
    throw error;
  }
}
