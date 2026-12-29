# P-A95 · Xóa, lưu trữ Quyển có hai lựa chọn: nâng mức công cụ, cho hồ sơ và ý tưởng đi theo

- **Tạo lúc** 2026-12-29 20:10 (UTC+07:00)
- **Ảnh hưởng đến** hộp Xóa Quyển, hộp Lưu trữ cả Quyển.
- **Bản sửa của** Không có. TL viết 29/12 theo A20 mục 1, đặc tả 02/12 §3 (chốt 25/12, chép vào repo ở [#849](https://github.com/nguyenvanhoang0/Lilikan/pull/849)). Bất biến 4 của [P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md) đang luôn chuyển các mục này về Truyện.

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N6), UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E33](P-E33-luu-tru-tu-trang-truyen.md), [P-E66](P-E66-xoa-quyen-tren-kho-that.md), [P-M87](P-M87-ho-so-wiki-theo-quyen.md); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 3.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A95`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 150–330 | 150–330 | 666 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 170–300 | 170–300 | 412 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/archive_preview.rs` | dòng 1–200 | 1–200 | 694 |
| 4 | `docs/phieu/P-A60-luu-tru-chuong-va-bao-mo-dun.md` | dòng 36–62 | 36–62 | 563 |
| 5 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 60–92 | 60–92 | 406 |
| 6 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | dòng 54–74 | 54–74 | 487 |

## Mục tiêu

Quyển 3 có 2 hồ sơ, 3 ý tưởng, 1 cảnh dự kiến riêng. Lưu trữ cả Quyển, tick «Cho hồ sơ, ý tưởng, cảnh dự kiến đi theo Quyển»: chúng vào Lưu trữ cùng Quyển, khôi phục Quyển thì về lại Quyển. Xóa Quyển đang bật Timeline Nâng cao trong Truyện ở Cơ bản, tick «Nâng Timeline của Truyện lên Nâng cao»: không dữ kiện nào bị ẩn.

## Bất biến

1. **Bỏ trống cả hai thì đúng như hôm nay,** từng hàng.
2. Chọn và phần còn lại của lượt nằm trong một giao dịch; Hoàn tác, khôi phục trả lại đủ, kể cả mức công cụ.
3. Mục nào đi theo Quyển thì chỉ về cùng Quyển; mục đã Lưu trữ riêng trước đó vẫn ở Lưu trữ.
4. Chỉ nâng mức, không bao giờ hạ hay tắt công cụ của Truyện.
5. Ô không có dữ liệu liên quan thì không hiện.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Hai ca ở Mục tiêu | như Mục tiêu |
| 2 | Bỏ trống cả hai | như trước phiếu này |
| 3 | Lưu trữ kèm mục đi theo; Hoàn tác ngay; khôi phục từ trang Lưu trữ | về đúng Quyển, giữ liên kết, tên, thẻ |
| 4 | Hồ sơ của Quyển đang được Chương ở Quyển khác nhắc tới | đi theo được; bản xem trước nêu số chỗ đang nhắc |
| 5 | Nâng mức rồi Hoàn tác khi tác giả đã tự đổi mức | giữ mức tác giả đổi, nói rõ |
| 6 | Hai công cụ cùng ở mức cao hơn | mỗi công cụ một ô |
| 7 | Số ở bản xem trước đổi giữa lúc hộp mở và lúc bấm | đọc lại, hỏi lại, không ghi |
| 8 | Gửi lại cùng `op_id`; cùng `op_id` với lựa chọn khác | kết quả cũ; `conflict.state` |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/`, phần cấu hình N6 qua ca dùng sẵn có, và bộ thử; `src-tauri/src/library.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả, phiếu cho phép); `app/src/lib/features/structure/`, `features/archive/` (hai hộp), `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Cần migration thì nêu DDL ở kế hoạch.

## Hợp đồng

- Hai lệnh sẵn có thêm trường tùy chọn: danh sách công cụ cần nâng mức; cờ cho mục đi theo. Bản xem trước (`vault_archive_preview`) trả số hồ sơ, ý tưởng, cảnh dự kiến và công cụ ở mức cao hơn.
- N2 không ghi bảng của M1, M2, M4: gọi ca dùng của chủ bảng trong cùng giao dịch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px.
- **Ngoài miền:** chọn từng mục đi theo; lưu trữ nhiều Quyển một lượt.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao
## Nghiệm thu

- [ ] Mọi ca của Bảng ca; bộ thử xóa, lưu trữ, khôi phục Quyển sẵn có đạt, không sửa kỳ vọng.
- [ ] **Người kiểm:** xem hai hộp trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật bản thảo đi theo Quyển.

## Bàn giao

Điền trước khi mở PR.
