// Màn đang nằm trong một tab của Soạn thảo (phiếu P-E99, A1.2 #119): tên đã ở dải tab nên màn bỏ tiêu đề lớn và nút
// quay lại, và Soạn thảo lo Esc ở gốc màn. Màn mở bằng địa chỉ riêng thì không có.
import { getContext, setContext } from "svelte";

const TAB_HOST = Symbol("tab-host");

export const provideTabHost = () => setContext(TAB_HOST, true);

export const inStudioTab = () =>
  getContext<true | undefined>(TAB_HOST) === true;
