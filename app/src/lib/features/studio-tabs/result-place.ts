// Chỗ mở một kết quả Tìm kiếm (phiếu P-F39, bảng «Chọn chỗ»): cạnh Chương đang viết khi đủ chỗ, chỉ đọc. App tự chọn,
// không hỏi. Hàm thuần và cho cùng kết quả khi tính lại, vì bộ chuyển quyền gọi lại nó trên không gian mới hơn.
import { layoutFits, type Size } from "./layout";
import {
  findHeld,
  findMain,
  openFrame,
  openFrameInNewTab,
  placeDoc,
  planRoom,
  replaceableFrame,
  replaceFrame,
  revealFrame,
  setLayout,
  showInMain,
  takeEdit,
  type NewFrame,
  type Workspace,
} from "./tabs";

// `writing`: Chương đang viết; `null` là chưa có khung nào để viết (hàng 1).
export function placeResult(
  space: Workspace,
  writing: NewFrame | null,
  result: NewFrame,
  size: Size,
): Workspace {
  if (writing === null) return placeDoc(space, result);

  const shown = (next: Workspace): Workspace => {
    const frame = findHeld(next, result)?.frame;
    return frame ? revealFrame(next, frame.id, size) : next;
  };
  const home = findHeld(space, writing)?.frame;
  const held =
    home && space.editFrameId === null ? takeEdit(space, home.id) : space;
  // Hàng 2 và 3: bài đã ở một khung. Cũng là lượt tính lại sau khi kết quả đã có chỗ, kể cả khi nó vừa thay Chương
  // đang viết ở khung Chính (hàng 8).
  if (findHeld(held, result)) return shown(held);

  const based = home ? held : placeDoc(held, writing);
  const place = findHeld(based, writing);
  if (!place) return placeDoc(based, result);
  const { tab, frame } = place;
  const viewed: NewFrame = { ...result, openedBy: "search" };
  // Hàng 4.
  const earlier = tab.frames.find(
    ({ id, role, openedBy }) =>
      openedBy === "search" && role !== "main" && id !== based.editFrameId,
  );
  if (earlier)
    return shown(
      replaceFrame(based, earlier.id, { ...viewed, split: earlier.split }),
    );
  // Hàng 5, 6 và 6b.
  const plan = planRoom(based, tab, size);
  if (plan.kind === "open")
    return shown(
      openFrame(setLayout(based, tab.id, plan.layout), tab.id, {
        ...viewed,
        split:
          plan.layout === tab.layout
            ? undefined
            : { before: tab.layout, opened: plan.layout },
      }),
    );
  // Hàng 7: cửa sổ hẹp chỉ hiện một khung thì thay khung phụ sẽ che Chương đang viết, nên theo hàng 8.
  const side = layoutFits("col2", size, based.frameGap)
    ? replaceableFrame(based, tab.id, frame.id)
    : null;
  if (side) return shown(replaceFrame(based, side.id, viewed));
  // Hàng 8.
  return findMain(based)
    ? shown(showInMain(based, viewed))
    : shown(openFrameInNewTab(based, viewed));
}
