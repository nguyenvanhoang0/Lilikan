// Tác giả có đang ở màn của việc nhập hay xuất không (phiếu P-F42, Phần 2 hàng 2b). Vắng mặt thì ô ở góc dưới nói
// thay cho thẻ; kết quả đã thấy tại màn thì ô không nhắc lại.
import { nextWorkOrder } from "../../shell/work-slot";
import { PARAMS } from "../../types/gen/params";

export class Presence {
  order = 0;
  #here = false;
  #seen = true;
  #wake: () => void = () => undefined;

  enter(): void {
    this.#here = true;
    this.#seen = true;
    // Vừa quay lại thì hỏi ngay, không chờ hết nhịp thưa.
    this.#wake();
  }

  leave(): void {
    this.#here = false;
  }

  started(): void {
    this.order = nextWorkOrder();
  }

  stopped(): void {
    this.#seen = this.#here;
  }

  // Ô ở góc dưới có phải nói về việc này không.
  away(active: boolean): boolean {
    return !this.#here && (active || !this.#seen);
  }

  // Chờ tới lượt hỏi tiến độ kế. Cửa sổ thu nhỏ thì thôi hỏi, trở lại thì hỏi ngay, như `JobRun` của Cài đặt.
  pause(): Promise<void> {
    const { chu_ky_hoi_tien_do, chu_ky_hoi_khi_thu_gon } = PARAMS.goi;
    return new Promise((resolve) => {
      let timer: ReturnType<typeof setTimeout> | undefined;
      const wake = () => {
        clearTimeout(timer);
        document.removeEventListener("visibilitychange", onvisibility);
        resolve();
      };
      const onvisibility = () => {
        if (document.hidden) clearTimeout(timer);
        else wake();
      };
      document.addEventListener("visibilitychange", onvisibility);
      this.#wake = wake;
      if (!document.hidden)
        timer = setTimeout(
          wake,
          this.#here ? chu_ky_hoi_tien_do : chu_ky_hoi_khi_thu_gon,
        );
    });
  }
}
