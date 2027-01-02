# P-F13 · Ngoại truyện có số riêng, không làm nhảy số Chương chính

- **Tạo lúc** 2026-12-29 22:10 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, Quyển, Soạn thảo, Lưu trữ và mọi chỗ hiện số Chương.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 20:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2012-cau-truc.md), MD-21; chủ dự án chốt 29/12 22:00. Quyết định đánh số có từ 02/12 (đặc tả luồng dữ liệu §3.3), lõi đã đọc được ba cách đánh số, chưa có lệnh hay màn nào đặt. TL sửa 30/12 theo mô phỏng vòng 2 [#1279](https://github.com/nguyenvanhoang0/Lilikan/pull/1279), chốt nốt. TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md). TL sửa 31/12 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1430.md). TL sửa 31/12 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1630.md). TL sửa 31/12 theo [đối chiếu mục đích 31/12 22:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/2212-cau-truc.md), MD-303. TL sửa 1/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2330.md). TL sửa 1/1 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1430.md). TL sửa 1/1 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1630.md).

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), UI/UX, Hợp đồng · **Mô phỏng** #1279 đã duyệt 30/12 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-G81](P-G81-quyen-ngoai-truyen.md)

## Mục lục đọc

**20 mục · khoảng 3.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F13`; không mở cả tệp. Đọc đủ 20/20 mục trước khi sửa, ghi "Đã đọc 20/20" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 150–168 | 150–168 | 49 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 484–537 | 484–537 | 199 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/chapter_stages.rs` | dòng 28–60 | 28–60 | 152 |
| 4 | `app/src/lib/features/structure/labels.ts` | dòng 15–99 | 15–99 | 356 |
| 5 | `app/src/lib/features/archive/vault-rows.ts` | dòng 28–50 | 28–50 | 120 |
| 6 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | dòng 75–78 | 75–78 | 174 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 55–125 | 55–125 | 361 |
| 8 | `app/src/app/StudioPage.svelte` | dòng 713–820 | 713–820 | 574 |
| 9 | `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql` | dòng 47–56 | 47–56 | 65 |
| 10 | `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql` | dòng 105–125 | 105–125 | 113 |
| 11 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 386–466 | 386–466 | 300 |
| 12 | `crates/lilikan-core/src/foundation/n1_vault/import/items.rs` | dòng 30–62 | 30–62 | 175 |
| 13 | `crates/lilikan-core/src/foundation/n1_vault/import/items.rs` | dòng 448–464 | 448–464 | 59 |
| 14 | `crates/lilikan-core/tests/import_package/reconciliation.rs` | dòng 143–195 | 143–195 | 177 |
| 15 | `app/src/lib/features/propositions/propositions.ts` | dòng 305–320 | 305–320 | 77 |
| 16 | `app/src/lib/features/propositions/propositions.ts` | dòng 455–464 | 455–464 | 29 |
| 17 | `app/src/lib/features/timeline/timeline.ts` | dòng 248–260 | 248–260 | 59 |
| 18 | `app/src/lib/features/command-palette/palette.ts` | dòng 136–217 | 136–217 | 340 |
| 19 | `crates/lilikan-core/src/foundation/n2_library/structure.rs` | dòng 24–45 | 24–45 | 71 |
| 20 | `crates/lilikan-core/src/foundation/n2_library/structure.rs` | dòng 103–124 | 103–124 | 45 |

## Mục tiêu

Truyện đã đăng tới Chương 80. Thêm «Đêm hội đèn» sau Chương 20, bấm ⋯ › «Đánh dấu là ngoại truyện»: nó thành «Ngoại truyện 1», Chương 21 đến 80 giữ số cũ, khớp với nơi đăng. Nay Chương 21 thành 22 và mọi số phía sau lệch.

## Bất biến

1. Đánh dấu không đổi thứ tự kể, Quyển, ID hay nội dung của Chương nào; chỉ đổi số hiển thị.
2. Dãy chính liền từ số đầu của Truyện (mặc định 1, [P-G69](P-G69-hop-cai-dat-cua-truyen.md) cho đổi) theo cả Truyện, không tính ngoại truyện; ngoại truyện có dãy riêng liền từ 1.
3. Ngoại truyện vẫn tính vào thứ tự kể: Timeline, mốc, «trước, sau» như Chương thường.
4. Một nơi đã hiện số Chương thì không bao giờ gọi ngoại truyện là «Chương 1».

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; thêm ngoại truyện thứ hai ở **trước** cái đầu | như Mục tiêu; số riêng tính lại theo thứ tự kể |
| 2 | «Đổi lại thành Chương thường» ở menu | hộp nhỏ nêu «Chương 21–80 thành 22–81» trước khi đổi; đổi lại loại rồi **tính số mới** |
| 2b | Hoàn tác từ thông báo, kể cả khi đã có lượt dời xen giữa | làm ngay, **không mở hộp**; tính số mới, không trả số cũ |
| 3 | Truyện cũ, chỉ có loại `main` | loại «Ngoại truyện» được thêm ở lần đánh dấu đầu, không migration, không tự thêm khi mở kho |
| 4 | Dời, gom, Lưu trữ, khôi phục ngoại truyện | số tính đúng; hộp Gom bỏ chọn sẵn như quyết định cũ |
| 5 | Mọi nơi hiện số: Kệ, trang Truyện, trang Quyển, tab và đầu trang Soạn thảo, Mở nhanh, Tìm kiếm, Timeline, Ý tưởng, Tiến độ, Hành trình viết, Lưu trữ, Dữ kiện theo mốc | «Ngoại truyện 1 · Đêm hội đèn» |
| 6 | Tạo Chương mới khi Chương cuối là ngoại truyện | Chương thường, số kế tiếp của dãy chính |
| 6b | Tạo Chương, hay tạo từ bản thảo, ở cuối một Quyển có **ít nhất một** Chương đang dùng và mọi Chương đó đều là ngoại truyện (MD-303) | Chương mới cũng là ngoại truyện. Tạo từ bản thảo thì «Hoàn tác» ở thông báo là **bỏ lượt tạo** ([P-G44](P-G44-sao-chep-ban-thao-hoan-tac-tao-chuong.md)). Tạo Chương trống thì thông báo chỉ nói «Đã tạo Ngoại truyện 4», không có nút Hoàn tác vì chưa có lệnh bỏ; muốn đổi loại thì ⋯ › «Đổi lại thành Chương thường» |
| 6c | Quyển trống; Quyển chỉ có Chương ở Lưu trữ | Chương thường, chỗ đứng theo [P-G74](P-G74-chuong-dau-cua-quyen-trong.md) |
| 7 | Chia Quyển, đếm Chương ở Kệ | đếm mọi Chương, như nay |
| 8 | Xuất Markdown | tên tệp và dòng đầu theo ca 4 của [P-G29](P-G29-tep-xuat-mang-so-chuong.md) (`NT-001-…`); phiếu đó chưa gộp thì như nay. Danh sách chọn Chương ở màn Xuất đổi nhãn |
| 9 | Sao lưu, phục hồi, nhập gói vào máy chưa có loại này; hai bên khác loại của cùng Chương | kho trống: có đủ loại; hai bên khác loại: theo luật sẵn có của mọi trường của Chương, giữ loại ở máy này và không cho «Lấy bản gói» |
| 10 | Mất phản hồi, gửi lại cùng `op_id`; Chương ở Lưu trữ; kho chỉ đọc | không ghi lần hai; cùng `op_id` mà khác loại hay khác Chương: `conflict.state`, như `lib_chapter_move`; `notfound.archived`; mục mờ kèm lý do |
| 11 | Chương 1 và Ngoại truyện 1 cùng có dữ liệu ở Mệnh đề, Timeline; mở Mở nhanh gõ «1» | không gom chung; khoảng đúng; ra hai hàng |
| 12 | Hoàn tác khi Chương đã vào Lưu trữ | `notfound.archived`, có câu báo |
| 13 | Chương không số do nhập tệp («Mở đầu», «Vĩ thanh» của [P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md)) | ⋯ có «Đổi lại thành Chương thường» như ca 2; mọi nơi hiện tên, không hiện số |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; `n1_vault/import/items.rs` (chỉ thêm loại vào `ImportItem`), `crates/lilikan-core/tests/import_package/`; các kiểu đọc ở `crates/lilikan-core/src/modules/` đang trả `chapter_no` mà không kèm loại (chỉ thêm trường); `src-tauri/src/library.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh mới, phiếu cho phép); `app/src/lib/bridge/`, `app/src/lib/text/`, mọi thư mục `app/src/lib/features/` và `app/src/app/` có chỗ ghép số Chương, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- Lệnh `lib_chapter_kind_set` nhận Chương và `main`, `side`, hoặc `unnumbered` khi Truyện đã có loại đó (đổi về `main` được, Hoàn tác trả lại). Loại không số do P-G35 thêm: mã `unnumbered`, tên «Không số» (hiện qua khóa dịch), `counts_in_order = 1`, `numbering = none`, `builtin = 1`. Lệnh trả danh sách Chương có số mới. Hoàn tác là gọi lại với loại cũ. Thêm loại nếu thiếu, đổi loại, ghi lịch sử, phát `structure.moved` trong một giao dịch. Đã đúng loại đó: trả danh sách, không ghi, không phát. Loại `side` có sẵn mà cách đánh số khác: không ghi đè.
- Lịch sử: `renumber` mới có ở lược đồ, chưa có hàm ghi; `chapter_snapshot` thêm `kind_id`. Không gọi điểm nối của [P-A84](P-A84-diem-noi-chung-cua-lenh.md): thứ tự kể không đổi.
- Đánh dấu thì **không hỏi trước**, chỉ có thông báo «Chương 22–81 thành 21–80 · Hoàn tác» (chờ chủ dự án xác nhận, làm theo hướng này).
- Loại dựng sẵn: `side`, tên «Ngoại truyện», `counts_in_order = 1`, `numbering = own_seq`. Mã này đã dùng ở cầu mẫu và bộ thử gói. Tên hiện qua khóa dịch, không lấy tên lưu trong kho.
- **Một hàm nhãn dùng chung** cho cả app, dựng từ `chapterLabel` của `features/structure/`, đặt ở `app/src/lib/text/` (RG-06 cấm một thư mục `features/` import thư mục khác). Hàm chỉ cần `kind_id` và số: `side` là «Ngoại truyện», `none` là tên Chương, còn lại «Chương». Tìm hết chỗ ghép `library.chapter.number` và các khóa số Chương khác (khoảng 15 tệp), đổi sang hàm này; danh sách tệp ghi ở Bàn giao. Phép kiểm chặn chỗ ghép mới là một ca trong `app/tests/`, quét mã tìm khóa số Chương ngoài hàm chung.
- **Ba nơi đang dùng số làm khóa** phải đổi: Mệnh đề gom cột theo ID Chương (thêm ID vào `Scene`); Timeline ghi khoảng bằng nhãn hai đầu («Chương 20 – Ngoại truyện 1»); Mở nhanh xếp theo thứ tự kể (thêm vị trí kể và loại vào `ChapterItem`), gõ số thì Chương thường đứng trước.
- Dòng vị trí ở Soạn thảo ghi theo thứ tự kể, «21 / 81».
- Kiểu đọc nào chỉ có `chapter_no` thì thêm loại: ít nhất `VaultArchiveItem`, `IdeaUseItem`, `StoryChapter` của M9, `ImportItem`. Hợp đồng đọc `*.v1` không đổi: số ở đó vẫn là thứ tự kể.
- Menu ⋯ của Chương ở trang Truyện, trang Quyển. Kiểu danh sách sắp đổi ([P-T25](P-T25-danh-sach-va-trang-doc.md)): chỉ thêm mục vào menu, không sửa hình dòng. Menu của Soạn thảo do [P-F05](P-F05-menu-tai-lieu-du-lenh.md) thêm.
- [P-A96](P-A96-chuong-moi-dung-cuoi-quyen.md), [P-F06](P-F06-xep-thu-tu-chuong-ngoai-quyen.md) cùng sửa: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. 3.000 Chương; MHT-06.
- **Ngoài miền:** đánh dấu cả một Quyển ([P-G81](P-G81-quyen-ngoai-truyen.md)); trang chọn cách đánh số cho nhiều loại (F8 mục 1); loại Bách khoa, Ảnh minh họa; đánh dấu nhiều Chương một lượt; số đã ghi trong lần đăng.

## Chia bước

Làm trong một PR, hai chặng: (1) lõi, các kiểu đọc, hàm nhãn và ba nơi dùng số làm khóa; (2) menu, hộp, thông báo. Mệnh đề, Quan hệ, Dữ kiện theo mốc, Hành trình viết kiểm trên cầu mẫu vì chưa có màn thật hoặc chưa có số Chương.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao
## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 5, 9 đỏ trước khi sửa.
- [ ] Bộ thử đánh số và gói sẵn có đạt, không sửa kỳ vọng.
- [ ] **Người kiểm:** đánh dấu một Chương giữa Truyện 80 Chương trên Windows, đi qua các màn ở ca 5.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi số của lần đăng đã ghi.

## Bàn giao

Điền trước khi mở PR.
