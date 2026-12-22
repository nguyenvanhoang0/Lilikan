# P-B62 · Quy ước đăng ký màn và chữ theo mô-đun

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** mọi phiếu màn mới P-B63 đến P-B86; `app/src/app/` (tuyến), `translate.ts`, Thư viện (hàng nhóm).
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 22/12 theo mô phỏng [#565](https://github.com/nguyenvanhoang0/Lilikan/pull/565), chủ dự án đồng ý 16:25.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** Claude (Hope23232)
- **Cần có trước** —; **Mở khóa** [P-B65](P-B65-wiki-danh-sach-va-trang-ho-so.md), [P-B66](P-B66-wiki-tao-va-soan-ho-so.md), [P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md), [P-B68](P-B68-trang-y-tuong.md), [P-B69](P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md), [P-B70](P-B70-tab-timeline-va-cot-arc.md), [P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md), [P-B72](P-B72-hanh-trinh-viet.md), [P-B73](P-B73-trang-tien-do-va-ghi-lan-dang.md), [P-B76](P-B76-viet-tiep-va-thanh-trang-thai.md), [P-B77](P-B77-cai-dat-giao-dien-phim-tat-tro-giup.md), [P-B78](P-B78-cai-dat-soan-thao-va-mac-dinh-truyen-moi.md), [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md), [P-B80](P-B80-luu-tru-xoa-khoi-phuc.md), [P-B81](P-B81-can-xu-ly-va-gan-lai-neo.md), [P-B82](P-B82-cot-phien-ban-va-so-sanh.md), [P-B83](P-B83-bang-lenh-va-mo-nhanh.md), [P-B84](P-B84-bo-cong-cu-cua-truyen.md), [P-B85](P-B85-man-nhap-goi-va-xuat-markdown.md), [P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md); phần đăng ký của [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md), [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md)

## Mục lục đọc

**10 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B62`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/router.ts` | toàn tệp | 1–82 | 442 |
| 2 | `app/src/app/App.svelte` | dòng 296–387 | 296–387 | 402 |
| 3 | `app/src/app/App.svelte` | dòng 536–704 | 536–704 | 308 |
| 4 | `app/src/lib/i18n/translate.ts` | toàn tệp | 1–56 | 271 |
| 5 | `app/src/lib/ui/catalog/catalog-entries.ts` | toàn tệp | 1–33 | 143 |
| 6 | `app/src/app/main.ts` | dòng 26–92 | 26–92 | 340 |
| 7 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 132–166 | 132–166 | 86 |
| 8 | `docs/thiet-ke/bang/B1-Thu-vien.dc.html` | dòng 175–182 | 175–182 | 111 |
| 9 | `app/tests/support/test-release-build.js` | toàn tệp | 1–21 | 98 |
| 10 | `app/src/app/error-messages.test.js` | dòng 1–35 | 1–35 | 146 |

## Mục tiêu

Hai người cùng dựng trang Wiki và trang Ý tưởng: mỗi người chỉ thêm một thư mục, không ai sửa `App.svelte`, `router.ts` hay `vi.json` chung. Chạy bản dev trên trình duyệt, mở `#/p` thấy danh mục mọi màn đã đăng ký theo nhóm, bấm vào xem được từng màn ở từng tình huống. Trong app Windows và bản phát hành, các màn mẫu không có mặt.

## Phạm vi sửa

`app/src/lib/shell/` (mới), `app/src/app/router.ts`, `App.svelte` (nhánh tuyến, nơi quay về trong `show()`, ngoại lệ ở `resumeAtStartup`, danh sách nhóm truyền cho Thư viện, một chỗ đặt `Toast`), `app/src/lib/i18n/translate.ts`, `app/src/lib/features/library/LibraryPage.svelte` (hàng nhóm), `vi.json` (khối `shell.*`), `app/tests/`, bộ thử bản phát hành `app/tests/support/test-release-build.js`. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao `docs/thiet-ke/bang/`: `B1-Thu-vien.dc.html` (dải tab «Mục khác trong Thư viện»), `A20-Luu-tru-xoa-khoi-phuc.dc.html` (thông báo, dải chỉ đọc); phần hình vào nợ hình.

## Hợp đồng

Các tên dưới đây cố định; phiếu sau viết theo mà không chờ mã.

- **Một phiếu, một thư mục** `app/src/lib/features/<tên>/`. Vỏ tự gom, không có danh sách chung:
  - `register.ts`: màn chạy thật, có trong mọi bản;
  - `register.sample.ts`: màn trên dữ liệu mẫu, chỉ nạp khi `import.meta.env.DEV` và không ở Tauri;
  - `vi.json`: chữ của thư mục.
- **Màn mẫu của vỏ** `app/src/lib/shell/demo/` được gom cùng cách, dù nằm ngoài `features/`: `register.sample.ts` có `demo-library` (`library`) và `demo-tool` (`tool`), `vi.json` có khóa `demo.*`. Hai màn này là mẫu cho người viết phiếu sau.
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

- **Liệt kê màn:** `featureViews(place?: FeaturePlace): readonly FeatureView[]` ở `registry.ts`, xếp theo `order` rồi `id`, gồm cả màn mẫu khi bản đang chạy có nạp. Phiếu sau dùng hàm này, không tự gom.
- **Tuyến** `#/p/<id>?<tham số>` mở một màn; `Route` thêm `{ page: "feature", id, params }`; id lạ thì như trang không tồn tại. Màn ở `register.ts` mở được ở mọi bản. Danh mục `#/p` và màn mẫu chỉ có khi `import.meta.env.DEV` và không ở Tauri; nơi khác là trang không tồn tại.
- **Mở thẳng bằng địa chỉ:** `#/p/…` được giữ như `settings` trong `resumeAtStartup`, không bị điểm Viết tiếp đổi sang Soạn thảo.
- **Quay lại:** `onback` về tuyến đã mở màn, ghi trong `show()` như Tìm kiếm; mở thẳng thì về Thư viện.
- **Khung xem theo `place`:** `page`, `library`, `story`, `settings` chiếm vùng giữa, `page` dùng hết bề ngang; `tab` có thêm một dải tab giả ở trên; `tool` hiện trong cột 320 px sát phải. Nhờ vậy phiếu bảng công cụ và phiếu tab xem được màn của mình khi [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md), [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md) chưa gộp.
- **Hàng nhóm của Thư viện** theo bản sao B1: dải tab «Mục khác trong Thư viện» nằm **dưới** Kệ Truyện, nội dung màn hiện trong `tabpanel` của dải; Truyện là khu riêng, không phải một tab. Dải chỉ lấy màn `place: "library"` ở `register.ts`; không có màn nào thì không vẽ dải, nên app thật giữ nguyên hình hiện tại. Màn mẫu không vào Thư viện, chỉ xem ở `#/p`.
- Dải là thành phần riêng, nhận danh sách qua props; `demo-library` đặt nó với hai mục mẫu để xem hình và đo. Biểu tượng, số đếm và mục «Bản thảo» của B1 chưa làm: ghi ở «Chỗ lệch bản sao».
- **Chữ:** `t()` gộp `lib/i18n/vi.json` với `features/*/vi.json`. Khóa của thư mục bắt đầu bằng tên thư mục, gạch nối đổi thành gạch dưới (`wiki_browse.empty.title`). Trùng khóa giữa hai tệp thì bộ thử đỏ và nêu tên hai tệp.
- **Tình huống:** `viewState(params)` đọc `?state=`, trả một trong `normal`, `first`, `loading`, `read_only`, `busy`, `locked`, `off`, `many`, `no_match`; giá trị lạ hoặc thiếu là `normal`. Danh mục `#/p` có ô chọn tình huống cho màn đang xem.
- **`Toast.svelte`:** props `message`, `onundo?`, `onview?` (nút «Xem trong Lưu trữ»), `ondismiss`; `role="status"`, màu theo token `--color-toast`, không lấy focus. Một chỗ giữ duy nhất: `showToast({ message, onundo?, onview? })` ở `app/src/lib/shell/`; thông báo mới thay thông báo cũ, tự ẩn sau `cua_so.thong_bao_tu_an` (đọc từ `params.ts`, không ghi số trong mã).
- **`ViewStateNotice.svelte`:** props `state`, `onretry?`, `onreopen?`; hiện dải cho `read_only`, `busy`, `locked` với câu của `loi.vault.read_only`, `loi.db.busy`, `loi.vault.locked` đã có.

Không đổi lệnh, mã lỗi hay kiểu sinh từ lõi.

## Miền hỗ trợ

- Trong miền: tên thư mục chữ thường không dấu, gạch nối; id chỉ gồm `a–z`, `0–9`, gạch nối.
- Ngoài miền: nạp màn từ ngoài gói app; đổi ngôn ngữ khi đang chạy; giữ tuyến màn mẫu khi mở app Windows.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Sổ đăng ký, tuyến, danh mục `#/p`
- [x] Chữ theo thư mục, hàng nhóm Thư viện
- [x] `Toast`, `ViewStateNotice`, màn mẫu trong `demo/`
- [x] Bộ thử bản phát hành, Bàn giao

## Nghiệm thu

- [x] Thêm một thư mục thử có `register.sample.ts` và `vi.json`: màn hiện ở `#/p` và mở được, không sửa tệp nào khác.
- [x] Bản dựng phát hành không chứa id màn mẫu hay đường dẫn `register.sample` nào (chữ trong `vi.json` thì được phép còn). Vế «`#/p/<id mẫu>` và `#/p` ra trang không tồn tại» thử bằng Node, vì Playwright chỉ chạy bản dev.
- [x] Hai màn cùng `id`, hai tệp cùng khóa chữ (kể cả `lib/i18n/vi.json` với một `vi.json` của thư mục): bộ thử đỏ, thông báo nêu đủ hai đường dẫn. Khóa không mang tiền tố của thư mục: bộ thử đỏ.
- [x] `#/p/demo-library?state=read_only` hiện dải chỉ đọc; `?state=xyz` như `normal`. `#/p/%` và `#/p/khong-co` ra trang không tồn tại.
- [x] Không có màn `library` nào ở `register.ts`: Thư viện không có dải tab dù bản dev có màn mẫu; các ca `library.spec.js` giữ nguyên và xanh. Dải với hai mục đo ở `#/p/demo-library`.
- [x] Quay lại từ một màn về đúng tuyến trước; Lùi của trình duyệt cũng vậy. Có điểm Viết tiếp mà mở thẳng `#/p/demo-library`: vẫn ở màn đó, quay lại thì về Thư viện.
- [x] Toast: Hoàn tác gọi đúng một lần khi bấm nhanh hai lần; toast mới thay toast cũ và tính lại thời gian; hết `thong_bao_tu_an` thì tự ẩn, gọi `ondismiss` một lần.
- [ ] Các lệnh kiểm ở `AGENTS.md`, ba lệnh `pnpm` ở `docs/quy-trinh/phien-code.md` mục 4 và bộ thử Node, Playwright của `app/` đạt; CI xanh. (chờ CI trên PR; phần chạy ở máy đã đạt)

## Không làm

Dải tab và khung thật ([P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md)); cột công cụ ([P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md)); màn của từng mô-đun; chuyển chữ đang có trong `vi.json` chung sang thư mục.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 10/10 mục phiếu + 1/1 mục `ma-ts`. Đọc thêm: báo cáo mô phỏng #565 (quy trình yêu cầu); phần còn lại của `App.svelte`, `LibraryPage.svelte`; `Tabs`, `Dropdown`, `tokens.css` để dùng lại; CSS `.sh-tab` (B1) và `.toast`, `.ban` (A20) để lấy số đo.
- **Đã xong** Đủ Hợp đồng. Sổ và màn mẫu ở `app/src/lib/shell/`; chép `shell/demo/` làm khuôn cho phiếu màn. Quay lại qua nhiều màn, qua Cài đặt và qua nút Lùi đều về đúng nơi mở.
- **Kiểm** `cargo fmt`, clippy đạt; `cargo test` đạt trừ ba ca `rebuild_faults::p_c13_round_*` đỏ vì phiên chạy bằng root (hệ tệp không từ chối ghi), chạy lại bằng người dùng thường thì xanh; PR không sửa Rust. `kiem_tra.py`, `kiem_hop_dong.py`, mọi `check_*.py`, `pnpm` check, lint, format:check, build đạt; Node 174/174; Playwright 415/415 trên Chromium có sẵn của máy (khác bản ghim). Ca đỏ chạy trước trên mã cũ; hai ca hồi quy xanh sẵn: trang không tồn tại, Thư viện không có dải. Bốn lần bỏ thử nhánh sửa đều làm ca đỏ.
- **Tự kiểm** (1) Đã đọc mọi quyết định ở phiếu và #565. (2) Ca đỏ thật, chạm đúng nhánh. (3) Sửa ở gốc: màn mẫu nạp đồng bộ, vì nạp chờ làm app dựng sau sự kiện `load` (`vault.spec.js` bắt được). (4) Không thấy hành vi đã chốt nào bị bỏ.
- **Chỗ lệch bản sao** (canvas `1797928071-7cbb`)
  - B1, dải tab: chưa có biểu tượng, số đếm, mục «Bản thảo» (phiếu cho phép); tab đang chọn chữ đậm theo `Tabs` có sẵn, B1 để thường.
  - A20, thông báo: chữ 12,5 px (13), bo 8 px (10), khoảng cách 12 px (14), theo token.
  - A20, dải chỉ đọc: dùng câu `loi.vault.read_only` như phiếu, không theo câu riêng từng màn; nền pha từ `--color-warm` vì chưa có token nền cảnh báo.
- **Còn mở** Phần hình đã ghi vào nợ hình. Dải tab giả của `place: "tab"` bỏ khi P-B63 gộp.
- **Tiêu hao** 1 phiên; phiên không đọc được % hạn mức và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án**

1. Khi chạy dev trong cửa sổ Tauri, mã màn mẫu vẫn được tải cùng gói nhưng không đăng ký, không mở được. Bản phát hành loại hẳn. Đã chọn vậy để app dựng kịp lúc trang tải xong; cần chặn cả việc tải không?
2. Màn nằm trong tab Thư viện không có «nơi đã mở»: `onback` đang về Thư viện, `params` rỗng. Phiếu sau có cần khác không?
