# P-B62 · Quy ước đăng ký màn và chữ theo mô-đun

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** mọi phiếu màn mới P-B63 đến P-B86; `app/src/app/` (tuyến), `translate.ts`, Thư viện (hàng nhóm).
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-B65](P-B65-wiki-danh-sach-va-trang-ho-so.md), [P-B66](P-B66-wiki-tao-va-soan-ho-so.md), [P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md), [P-B68](P-B68-trang-y-tuong.md), [P-B69](P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md), [P-B70](P-B70-tab-timeline-va-cot-arc.md), [P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md), [P-B72](P-B72-hanh-trinh-viet.md), [P-B73](P-B73-trang-tien-do-va-ghi-lan-dang.md), [P-B76](P-B76-viet-tiep-va-thanh-trang-thai.md), [P-B77](P-B77-cai-dat-giao-dien-phim-tat-tro-giup.md), [P-B78](P-B78-cai-dat-soan-thao-va-mac-dinh-truyen-moi.md), [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md), [P-B80](P-B80-luu-tru-xoa-khoi-phuc.md), [P-B81](P-B81-can-xu-ly-va-gan-lai-neo.md), [P-B82](P-B82-cot-phien-ban-va-so-sanh.md), [P-B83](P-B83-bang-lenh-va-mo-nhanh.md), [P-B84](P-B84-bo-cong-cu-cua-truyen.md), [P-B85](P-B85-man-nhap-goi-va-xuat-markdown.md), [P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md); phần đăng ký của [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md), [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md)

## Mục lục đọc

**6 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B62`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/router.ts` | toàn tệp | 1–82 | 442 |
| 2 | `app/src/app/App.svelte` | dòng 536–715 | 536–715 | 372 |
| 3 | `app/src/lib/i18n/translate.ts` | toàn tệp | 1–56 | 271 |
| 4 | `app/src/lib/ui/catalog/catalog-entries.ts` | toàn tệp | 1–33 | 143 |
| 5 | `app/src/app/main.ts` | dòng 26–92 | 26–92 | 340 |
| 6 | `docs/quy-trinh/quy-uoc-ma.md` | dòng 82–91 | 82–91 | 248 |

## Mục tiêu

Hai người cùng dựng trang Wiki và trang Ý tưởng: mỗi người chỉ thêm một thư mục, không ai sửa `App.svelte`, `router.ts` hay `vi.json` chung. Chạy bản dev trên trình duyệt, mở `#/p` thấy danh mục mọi màn đã đăng ký theo nhóm, bấm vào xem được từng màn ở từng tình huống. Trong app Windows và bản phát hành, các màn mẫu không có mặt.

## Phạm vi sửa

`app/src/lib/shell/` (mới), `app/src/app/router.ts`, `App.svelte` (một nhánh tuyến), `app/src/lib/i18n/translate.ts`, `app/src/lib/features/library/LibraryPage.svelte` (hàng nhóm), `vi.json` (khối `shell.*`), `app/tests/`, bộ thử bản phát hành `app/tests/support/test-release-build.js`. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

Các tên dưới đây cố định; phiếu sau viết theo mà không chờ mã.

- **Một phiếu, một thư mục** `app/src/lib/features/<tên>/`. Vỏ tự gom, không có danh sách chung:
  - `register.ts`: màn chạy thật, có trong mọi bản;
  - `register.sample.ts`: màn trên dữ liệu mẫu, chỉ nạp khi `import.meta.env.DEV` và không ở Tauri;
  - `vi.json`: chữ của thư mục.
- **Kiểu** ở `app/src/lib/shell/registry.ts`; hai tệp đăng ký xuất mặc định `readonly FeatureView[]`:

```ts
export type FeaturePlace = "page" | "library" | "story" | "tab" | "tool" | "settings";
export interface FeatureViewProps {
  params: URLSearchParams; // phần sau dấu ? của tuyến
  onback: () => void;      // về nơi đã mở màn
}
export interface FeatureView {
  id: string;              // duy nhất, dùng trong tuyến
  place: FeaturePlace;     // nơi màn sẽ nằm trong app
  titleKey: string;        // khóa dịch
  order: number;
  component: Component<FeatureViewProps>;
}
```

- **Tuyến** `#/p/<id>?<tham số>` mở một màn; `#/p` là danh mục màn mẫu. `Route` thêm `{ page: "feature", id, params }`; id lạ thì như trang không tồn tại.
- **Khung xem theo `place`:** `page`, `library`, `story`, `settings` chiếm vùng giữa; `tab` có thêm một dải tab giả ở trên; `tool` hiện trong cột 320 px sát phải. Nhờ vậy phiếu bảng công cụ và phiếu tab xem được màn của mình khi [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md), [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md) chưa gộp.
- **Hàng nhóm của Thư viện:** «Truyện» rồi tới các màn `place: "library"` theo `order`. Chỉ có Truyện thì không hiện hàng này, nên app thật giữ nguyên hình hiện tại.
- **Chữ:** `t()` gộp `lib/i18n/vi.json` với `features/*/vi.json`. Khóa của thư mục bắt đầu bằng tên thư mục, gạch nối đổi thành gạch dưới (`wiki_browse.empty.title`). Trùng khóa giữa hai tệp thì bộ thử đỏ và nêu tên hai tệp.
- **Tình huống:** `viewState(params)` đọc `?state=`, trả một trong `normal`, `first`, `loading`, `read_only`, `busy`, `locked`, `off`, `many`, `no_match`; giá trị lạ hoặc thiếu là `normal`. Danh mục `#/p` có ô chọn tình huống cho màn đang xem.
- **`Toast.svelte`:** props `message`, `onundo?`, `onview?` (nút «Xem trong Lưu trữ»), `ondismiss`; `role="status"`, màu theo token `--color-toast`, không lấy focus. Thông báo mới thay thông báo cũ.
- **`ViewStateNotice.svelte`:** props `state`, `onretry?`, `onreopen?`; hiện dải cho `read_only`, `busy`, `locked` với câu của `loi.vault.read_only`, `loi.db.busy`, `loi.vault.locked` đã có.
- `app/src/lib/shell/demo/`: hai màn nhỏ (`library` và `tool`) làm mẫu cho người viết phiếu sau.

Không đổi lệnh, mã lỗi hay kiểu sinh từ lõi.

## Miền hỗ trợ

- Trong miền: tên thư mục chữ thường không dấu, gạch nối; id chỉ gồm `a–z`, `0–9`, gạch nối.
- Ngoài miền: nạp màn từ ngoài gói app; đổi ngôn ngữ khi đang chạy; giữ tuyến màn mẫu khi mở app Windows.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Sổ đăng ký, tuyến, danh mục `#/p`
- [ ] Chữ theo thư mục, hàng nhóm Thư viện
- [ ] `Toast`, `ViewStateNotice`, màn mẫu trong `demo/`
- [ ] Bộ thử bản phát hành, Bàn giao

## Nghiệm thu

- [ ] Thêm một thư mục thử có `register.sample.ts` và `vi.json`: màn hiện ở `#/p` và mở được, không sửa tệp nào khác.
- [ ] Bản dựng phát hành không chứa mã, chữ định danh của `register.sample.ts` nào; mở `#/p/<id mẫu>` ra trang không tồn tại.
- [ ] Hai màn cùng `id`, hai tệp cùng khóa chữ: bộ thử đỏ, thông báo nêu đủ hai đường dẫn.
- [ ] `#/p/demo?state=read_only` hiện dải chỉ đọc; `?state=xyz` như `normal`.
- [ ] Không có màn `library` nào đăng ký: Thư viện không có hàng nhóm, các ca `library.spec.js` giữ nguyên và xanh.
- [ ] Quay lại từ một màn về đúng tuyến trước; Lùi của trình duyệt cũng vậy.
- [ ] Toast: Hoàn tác gọi đúng một lần khi bấm nhanh hai lần; toast mới thay toast cũ.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Dải tab và khung thật ([P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md)); cột công cụ ([P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md)); màn của từng mô-đun; chuyển chữ đang có trong `vi.json` chung sang thư mục.

## Bàn giao
