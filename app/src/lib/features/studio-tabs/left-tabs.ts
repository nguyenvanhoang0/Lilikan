// Tab đang mở ở từng mục lịch sử của Soạn thảo (phiếu P-E99). Vỏ gỡ trang này mỗi khi tác giả rời đi và ghi đè
// `history.state` khi quay lại, nên nhớ ở mô-đun theo mã mục. Nhớ màn và Truyện chứ không nhớ mã tab, vì không gian
// mới cấp lại mã từ đầu.
import {
  activateTab,
  activeTab,
  type StudioTab,
  type Workspace,
} from "../../workspace/tabs";

const left = new Map<string, Pick<StudioTab, "viewId" | "storyId">>();
const entryKey = () => globalThis.navigation.currentEntry?.key ?? "";

export function rememberTab(space: Workspace): void {
  const { viewId, storyId } = activeTab(space);
  left.set(entryKey(), { viewId, storyId });
}

// Rời đi lúc đang ở tab màn thì về tab đó; ở tab chứa khung thì `space` đã đứng ở nơi đang viết.
export function returnToTab(space: Workspace): Workspace {
  const was = left.get(entryKey());
  const tab = space.tabs.find(
    ({ viewId, storyId }) =>
      viewId !== null && viewId === was?.viewId && storyId === was.storyId,
  );
  return tab ? activateTab(space, tab.id) : space;
}
