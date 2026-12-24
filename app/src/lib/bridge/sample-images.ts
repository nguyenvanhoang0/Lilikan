// Kho ảnh của bộ lệnh mẫu (phiếu P-B58): chỉ giữ thông tin ảnh, byte vẽ lại từ đó mỗi lần đọc để
// `sessionStorage` không phải chứa ảnh. `?images=<số>` đặt sẵn ảnh, `?image-picker=cancel` giả hộp chọn bị hủy.
import type { LibImageListReq } from "../types/gen/LibImageListReq";
import type { LibImageListRes } from "../types/gen/LibImageListRes";
import type { LibraryImage } from "../types/gen/LibraryImage";
import { PARAMS } from "../types/gen/params";

// Ảnh ngang và ảnh dọc theo Nghiệm thu, rồi một ảnh đúng khung bìa.
const SHAPES = [
  { display_name: "Cầu Bến Gió", width: 4000, height: 1000 },
  { display_name: "Tháp canh", width: 1000, height: 4000 },
  { display_name: "Mùa nước nổi", width: 400, height: 600 },
] as const;

export interface ImageSampleOptions {
  readonly count: number;
  readonly cancelPicker: boolean;
}

export function imageSampleOptions(
  params: URLSearchParams,
): ImageSampleOptions {
  return {
    count: Number(params.get("images") ?? 0),
    cancelPicker: params.get("image-picker") === "cancel",
  };
}

function sampleImage(index: number, assetId: string): LibraryImage {
  const shape = SHAPES[index % SHAPES.length] ?? SHAPES[0];
  return {
    asset_id: assetId,
    display_name: `${shape.display_name} ${String(index + 1)}`,
    width: shape.width,
    height: shape.height,
    mime: "image/png",
    byte_size: shape.width * shape.height,
    created_utc_ms: index,
  };
}

// Mới nhất trước, như lõi trả.
export function seedImages(count: number): LibraryImage[] {
  return Array.from({ length: count }, (_, index) =>
    sampleImage(
      index,
      `00000000-0000-4000-8000-${String(index + 1).padStart(12, "0")}`,
    ),
  ).reverse();
}

export function importedImage(
  images: readonly LibraryImage[],
  assetId: string,
  displayName: string | undefined,
): LibraryImage {
  const image = sampleImage(images.length, assetId);
  return { ...image, display_name: displayName ?? image.display_name };
}

// Lọc như lõi: chuẩn hóa NFC, không phân biệt hoa thường, có phân biệt dấu.
export function listImages(
  images: readonly LibraryImage[],
  req: LibImageListReq,
): LibImageListRes {
  const key = (name: string) => name.normalize("NFC").toLowerCase();
  const wanted = key(req.name_filter ?? "");
  const found = images.filter((image) =>
    key(image.display_name).includes(wanted),
  );
  const offset = req.offset ?? 0;
  const limit = req.limit ?? PARAMS.thu_vien.anh_moi_luot;
  return { images: found.slice(offset, offset + limit), total: found.length };
}

export async function drawImage(image: LibraryImage): Promise<ArrayBuffer> {
  const width = image.width ?? 1;
  const height = image.height ?? 1;
  const canvas = new OffscreenCanvas(width, height);
  const context = canvas.getContext("2d");
  if (context !== null) {
    context.fillStyle = `hsl(${String((image.created_utc_ms * 47) % 360)} 45% 45%)`;
    context.fillRect(0, 0, width, height);
    context.fillStyle = "white";
    context.fillRect(width / 4, height / 4, width / 2, height / 2);
  }
  return (await canvas.convertToBlob({ type: image.mime })).arrayBuffer();
}
