// Đọc danh sách giấy phép đi cùng bản dựng (phiếu P-C39). Tệp do `tools/gen_licenses.py` sinh, văn bản trùng gộp một.
import type { SoftwareLicense } from "./settings";

interface BundledLicenses {
  readonly packages: readonly (Omit<SoftwareLicense, "texts"> & {
    readonly texts: readonly number[];
  })[];
  readonly texts: readonly { readonly text: string }[];
}

export async function loadLicenses(): Promise<readonly SoftwareLicense[]> {
  const response = await globalThis.fetch("/licenses.json");
  if (!response.ok) throw new Error("Cannot load licenses");
  const { packages, texts } = (await response.json()) as BundledLicenses;
  return packages.map((item) => ({
    ...item,
    texts: item.texts.map((index) => texts[index]?.text ?? ""),
  }));
}
