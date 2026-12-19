# P-M36 · Tiến độ và đăng kỳ đi qua sao lưu và phục hồi: codec gói của M9

- **Tạo lúc** 2026-12-18 22:40 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu và nhập gói có đích đăng, lệnh Tiến độ (P-B44, chờ phiếu này), [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md).
- **Bản sửa của** Không có. Tách từ Chặn B4 của PR #332 (P-M24, dừng vá vòng 3) theo quyết định TL 18/12.

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md) đã gộp 19/12, #332); **Mở khóa** P-B44 (dự kiến)

## Mục lục đọc

**3 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M36`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M34-codec-goi-wiki.md` | Bất biến | 26–35 | 534 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 25–125 | 25–125 | 457 |
| 3 | `docs/phat-trien/sqlite/workspace/m09_pub/0001_khoi_tao.sql` | dòng 1–70 | 1–70 | 449 |

## Mục tiêu

Truyện A có đích đăng mặc định và hai lần đăng (một gắn revision r5, một chưa gắn bản). Sao lưu Truyện A và Toàn Thư viện đều công bố được; phục hồi vào kho mới đọc lại đủ đích, lần đăng, revision đã gắn và cờ chưa gắn bản. Hiện chỉ cần tạo đích đầu tiên là sao lưu báo «Missing module exchange record» (B4 của #332).

## Bất biến

1. M9 cung cấp `PackageCodec` và `RestoreCodec` tên `m09_pub`, phiên bản codec 1, theo khuôn P-M34.
2. Chụp đích, edition (`pub_editions`), lần đăng (kèm `record_kind`, `replaces_publication_id`), revision của lần đăng (kèm `position`), lịch đăng (`pub_schedule`) và mức sẵn sàng của phạm vi trong giao dịch đọc của lượt chụp. Bảng nào của M9 có dòng trong phạm vi mà codec chưa mang thì lượt chụp thất bại có lý do, không bỏ qua lặng lẽ. Revision mà lần đăng trỏ phải có trong gói; thiếu thì lượt chụp thất bại có lý do.
3. Nạp trong giao dịch dựng kho hoặc nhập của N1, giữ ID, thời điểm và `position`, không tự commit, kể cả khi `lib.pub` tắt. Dòng sổ có sẵn theo quy tắc của P-M34.
4. `validate` từ chối bản ghi sai hợp đồng bằng `io.unreadable`. Không import mô-đun khác.

## Bảng ca

| # | Gói | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, phạm vi Truyện | sao lưu công bố; phục hồi đủ |
| 2 | Ca ở Mục tiêu, Toàn Thư viện | như ca 1 |
| 3 | `lib.pub` tắt | vẫn chụp và nạp |
| 4 | Lần đăng có ba revision | `position` giữ đúng thứ tự |
| 5 | Bản ghi lần đăng sai trường | `io.unreadable`, không ghi |
| 6 | Lần đăng có `edition_id`, có lịch đăng | đủ sau phục hồi, không lỗi khóa ngoại |
| 7 | Đăng, gỡ, đăng lại | ba lần đăng và chuỗi `replaces_publication_id` còn |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/` (codec, nạp, bộ thử). Đăng ký codec thuộc phiếu lệnh Tiến độ (P-B44) và P-B24.

## Hợp đồng

Tên codec `m09_pub`, phiên bản codec 1. Không đổi lệnh, không migration.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca (ca B4 của #332 là ca 1)
- [ ] Codec chụp, kiểm, nạp
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Bảy ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Thứ tự revision sau phục hồi (P-A38); lệnh Tauri; giao diện.

## Bàn giao
