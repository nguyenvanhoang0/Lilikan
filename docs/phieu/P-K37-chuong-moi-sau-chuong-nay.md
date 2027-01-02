# P-K37 · «Chương mới sau Chương này»: chèn một Chương vào giữa bằng một lệnh

- **Tạo lúc** 2027-01-02 00:44 (UTC+07:00)
- **Ảnh hưởng đến** Trang Truyện, trang Quyển, Soạn thảo.
- **Bản sửa của** Không có. [đối chiếu mục đích 2/1 0:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0010-cau-truc.md), MD-387. TL sửa 2/1 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0130.md). TL sửa 2/1 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1930.md), mục 4.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng, UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K37`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 53–230 | 53–230 | 765 |
| 2 | `app/src/lib/features/structure/ChapterRows.svelte` | dòng 100–175 | 100–175 | 210 |

## Mục tiêu

Biên tập xong Quyển 1, thấy thiếu một cảnh nối giữa Chương 12 và 13. Ở ⋯ của Chương 12 chọn «Chương mới sau Chương này»: trang viết mở ra ở Chương 13 mới, báo «Đã tạo Chương 13. 28 chương sau đổi số.» Nay phải tạo ở cuối Quyển rồi dời về, mười lần bấm.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, ở trang Truyện và trang Quyển | như Mục tiêu, một lượt ghi, cùng Quyển với Chương 12 |
| 2 | Chương cuối Quyển 1, Quyển 2 đứng sau | Chương mới thuộc Quyển 1 |
| 3 | Chương không thuộc Quyển nào | Chương mới cũng không thuộc Quyển nào, đứng ngay sau |
| 4 | Cuối Quyển đang có Chương trống | vẫn tạo Chương mới sau Chương 12, không mở lại Chương trống đó |
| 4b | Ngay sau Chương 12 đã có Chương trống chưa đặt tên, **cùng Quyển và cùng loại** | mở lại Chương đó, không tạo thêm; cùng điều kiện với `empty_last_chapter` ở lõi (chưa ghi chú, chưa nhãn) |
| 4b2 | Chương 12 là Chương cuối Quyển 1, Chương đầu Quyển 2 đang trống; Chương trống đứng sau khác loại | tạo mới trong Quyển 1, không mở Chương của Quyển 2 hay Chương khác loại |
| 4c | Chương 12 là ngoại truyện ([P-F13](P-F13-ngoai-truyen-so-rieng.md)) | Chương mới cùng loại với Chương đứng trước |
| 5 | Chương 12 vừa bị dời ở nơi khác; vừa bị cất | vẫn chèn ngay sau Chương 12 ở chỗ mới, thông báo nêu số và Quyển; đã cất thì `notfound.archived`, đọc lại danh sách |
| 6 | Gửi lại cùng `op_id` | một Chương |
| 7 | Bấm nhầm | không có nút Hoàn tác, như lượt tạo Chương nay; Ctrl+Z theo ca 3c của [P-F74](P-F74-ctrl-z-hoan-tac-luot-cau-truc.md) |
| 8 | Cuối bài trong Soạn thảo khi Chương không phải Chương cuối | cạnh «Chương sau · Chương 13» có cùng lệnh ở ⋯, nếu [P-E85](P-E85-chuong-truoc-sau-trong-soan-thao.md) đã gộp |
| 9 | Kho chỉ đọc; Truyện ở Lưu trữ | mờ kèm lý do |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/chapter.rs` và bộ thử; `src-tauri/src/library.rs` nếu cần; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một trường của `lib_chapter_create`, phiếu cho phép); `app/src/lib/features/structure/`, `app/src/lib/features/library/`, `app/src/lib/bridge/`, `app/src/app/App.svelte`, `StudioPage.svelte`, `DocPane.svelte` (ca 8), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- `LibChapterCreateReq` thêm `after_chapter_id` không bắt buộc; có thì Quyển lấy theo Chương đó, `volume_id` phải trống hay trùng. Chèn khóa bằng `key_after` như tạo Chương từ bản thảo.
- [P-E82](P-E82-sap-lai-trang-truyen.md), [P-E91](P-E91-sap-lai-trang-quyen.md) sửa cùng menu ⋯: bên gộp sau lấy `main`. Ca 8: phiếu này hay [P-E85](P-E85-chuong-truoc-sau-trong-soan-thao.md), bên gộp sau nối.
- A21 chưa vẽ mục này: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; chuột, bàn phím; 3.000 Chương.
- **Ngoài miền:** chèn nhiều Chương một lượt; chèn trước Chương đầu (dùng Dời).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 qua lệnh thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi chỗ của nút «Chương mới».

## Bàn giao

Điền trước khi mở PR.
