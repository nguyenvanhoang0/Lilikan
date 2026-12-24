// Tải danh sách ảnh theo lượt cho hộp đổi bìa (phiếu P-B58). Mỗi thay đổi báo ra một bản chụp mới.
import type { LibImageListRes } from "../../types/gen/LibImageListRes";
import type { LibraryImage } from "../../types/gen/LibraryImage";

export interface ImagePagesView {
  readonly images: readonly LibraryImage[];
  readonly loading: boolean;
  readonly error: unknown;
  // Lượt đầu của chữ lọc hiện tại đã về; trước đó chưa nói được là không có ảnh.
  readonly ready: boolean;
  // Còn ảnh chưa tải.
  readonly more: boolean;
}

export const NO_IMAGE_PAGES: ImagePagesView = {
  images: [],
  loading: false,
  error: null,
  ready: false,
  more: true,
};

export class ImagePages {
  #view = NO_IMAGE_PAGES;
  // Vị trí tải kế, tính theo bản ghi đã nhận chứ không theo ảnh đang hiện (có thể đã bỏ ảnh trùng).
  #received = 0;
  #filter = "";
  // Tăng khi tải lại từ đầu; kết quả của lượt cũ về muộn thì bỏ.
  #generation = 0;
  readonly #load: (offset: number, filter: string) => Promise<LibImageListRes>;
  readonly #publish: (view: ImagePagesView) => void;

  constructor(
    load: (offset: number, filter: string) => Promise<LibImageListRes>,
    publish: (view: ImagePagesView) => void,
  ) {
    this.#load = load;
    this.#publish = publish;
  }

  // Tải lại từ đầu, khi đổi chữ lọc hoặc khi ảnh vừa nhập đẩy lệch các lượt sau.
  restart(filter = this.#filter): Promise<void> {
    this.#generation += 1;
    this.#filter = filter;
    this.#received = 0;
    this.#view = NO_IMAGE_PAGES;
    return this.#fetch();
  }

  // Cuộn gần cuối. Đang tải thì bỏ qua; lượt trước lỗi thì chờ tác giả bấm «Thử lại».
  next(): Promise<void> {
    const { ready, loading, more, error } = this.#view;
    return ready && !loading && more && error === null
      ? this.#fetch()
      : Promise.resolve();
  }

  async retry(): Promise<void> {
    if (!this.#view.loading) await this.#fetch();
  }

  #change(change: Partial<ImagePagesView>): void {
    this.#view = { ...this.#view, ...change };
    this.#publish(this.#view);
  }

  async #fetch(): Promise<void> {
    const generation = this.#generation;
    this.#change({ loading: true, error: null });
    try {
      const page = await this.#load(this.#received, this.#filter);
      if (generation !== this.#generation) return;
      const { images } = this.#view;
      const known = new Set(images.map((image) => image.asset_id));
      this.#received += page.images.length;
      this.#change({
        images: [
          ...images,
          ...page.images.filter((image) => !known.has(image.asset_id)),
        ],
        // Lượt rỗng cũng là hết, để không hỏi mãi khi `total` lệch.
        more: page.images.length > 0 && this.#received < page.total,
        ready: true,
        loading: false,
      });
    } catch (error) {
      if (generation === this.#generation)
        this.#change({ error, loading: false });
    }
  }
}
