# P-A82 · Chữ đang gõ vẫn lưu được khi Quyển chứa nó vào Lưu trữ

- **Tạo lúc** 2026-12-29 03:45 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; Lưu trữ và xóa Quyển ([P-A66](P-A66-xoa-quyen-con-ban-thao.md)).
- **Bản sửa của** Không có. Tách từ mô phỏng [#1049](https://github.com/nguyenvanhoang0/Lilikan/pull/1049), câu 1 (TL 29/12): lỗi sẵn có của `lib_volume_delete`. Ca bản thảo bỏ theo mô phỏng [#1057](https://github.com/nguyenvanhoang0/Lilikan/pull/1057), câu 2. Mô phỏng [#1065](https://github.com/nguyenvanhoang0/Lilikan/pull/1065); [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0430.md), mục 1.

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N4, N6) · **Mô phỏng** #1065 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A82`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n4_versions/storage.rs` | dòng 130–154 | 130–154 | 160 |
| 2 | `crates/lilikan-core/src/foundation/n4_versions/mod.rs` | dòng 203–240 | 203–240 | 112 |
| 3 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 78–134 | 78–134 | 183 |
| 4 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 264–308 | 264–308 | 187 |
| 5 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 342–368 | 342–368 | 84 |
| 6 | `crates/lilikan-core/src/foundation/n4_versions/restore.rs` | dòng 95–125 | 95–125 | 117 |
| 7 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 759–794 | 759–794 | 128 |

## Mục tiêu

Tác giả đang gõ ở Chương 12, sang trang Truyện đưa Quyển chứa Chương 12 vào Lưu trữ, rồi quay lại gõ tiếp. Lần tự lưu kế tiếp vẫn vào đúng Chương 12; khôi phục Quyển thì đủ chữ. Hôm nay lần lưu đó trả `notfound.archived`, chữ không vào kho.

**Nguyên nhân đã thấy trong mã:** lưu nội dung đọc thiết lập `ver.main_auto` theo Quyển (`read_main_auto`), mà đường đọc thiết lập từ chối phạm vi ở Lưu trữ. Doc của Chương vẫn `active`.

## Bất biến

1. **Chữ của Doc còn `active` thì lưu được,** dù Chương hay Quyển chứa nó ở Lưu trữ. Doc của Chương vẫn `active` khi Chương vào Lưu trữ; bản thảo thì chính Doc của nó thành `archived`.
2. **Thiết lập hiệu lực không đổi vì Lưu trữ:** Quyển đặt `ver.main_auto = false` thì khi ở Lưu trữ vẫn đọc ra `false`, không rơi về mặc định của Truyện.
3. **Chỉ nới cho đường đọc nội bộ của N4.** Lệnh đọc, ghi thiết lập của Quyển ở Lưu trữ vẫn trả `notfound.archived` như nay.
4. **Phạm vi đã xóa vĩnh viễn hoặc không có** vẫn là lỗi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, qua `Editor` và `lib_volume_delete` thật | lưu được; khôi phục Quyển thì đủ chữ |
| 2 | Bản thảo trong Quyển, lưu sau khi Quyển vào Lưu trữ | `notfound.archived` như nay |
| 3 | Chương vào Lưu trữ riêng, Quyển còn dùng | như nay |
| 4 | Quyển có `ver.main_auto = false`, Truyện có `true`; Doc có hai phiên bản, đang viết bản số 2, bản chính là số 1 | lưu được, bản chính vẫn là số 1 |
| 5 | Tạo phiên bản, đặt bản chính, khôi phục một mốc khác chữ khi Quyển ở Lưu trữ | khôi phục mốc được; hai việc kia như nay |
| 6 | Lệnh đọc và đặt thiết lập của Quyển ở Lưu trữ | `notfound.archived` như nay |
| 7 | Doc đã chọn bản chính bằng tay | lưu được như nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/configuration/` (đường đọc nội bộ), `n4_versions/storage.rs`, bộ thử của N2, N4, N6. Không migration, không lệnh, không giao diện.

## Hợp đồng

- Trên đường **lưu nội dung** chỉ có một chỗ gọi `read_scope_setting`: `read_main_auto` ở `n4_versions/storage.rs`. Chỗ khác giữ nguyên.
- Không bỏ phép kiểm Lưu trữ khỏi `scope_path`; thêm một đường đọc riêng, tên nói rõ là đọc cả phạm vi ở Lưu trữ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** Truyện vào Lưu trữ (chưa có lệnh); nhật ký viết của các lượt gõ sau khi Quyển vào Lưu trữ (bộ ghi đọc `journal.enabled` của Quyển nên bỏ qua: thiếu số đo, không mất chữ); bản thảo đi cùng Quyển vào Lưu trữ (Doc `archived`, vẫn từ chối; [P-E33](P-E33-luu-tru-tu-trang-truyen.md) lưu chữ đang chờ trước khi gửi lệnh); hiện cho tác giả biết Chương đang mở nằm trong Quyển ở Lưu trữ; xóa vĩnh viễn.

## Tiến độ

- [x] Kế hoạch (phiên tự động viết mã ngay; danh sách chỗ gọi ở Hợp đồng)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 4 và phần khôi phục mốc của ca 5 đỏ trên mã cũ (ca nào không đỏ thì ghi ở Bàn giao).
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1111 đã duyệt Đạt).
- [ ] Bộ thử thiết lập và Lưu trữ sẵn có đạt, không sửa kỳ vọng.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1111 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1111 đã duyệt Đạt.

## Không làm

Nút, câu báo ở Soạn thảo; đổi luật Lưu trữ.

## Bàn giao

- **Đã đọc 7/7** mục phiếu, 12 mục `bat-dau`, 1 mục `ma-rust` và báo cáo mô phỏng #1065. Đọc thêm `n4_versions/main_version.rs`, `n6_framework/configuration/local.rs` để viết ca 5, 6. Số dòng ở Mục lục đọc đã chỉnh theo mã mới.
- **Đã xong.** Chữ gõ ở Chương vẫn vào kho sau khi Quyển chứa nó vào Lưu trữ; khôi phục Quyển thì đủ chữ. `read_main_auto` nay gọi `read_scope_setting_including_archived`, đường đọc riêng chỉ mở trong phần nền. `scope_path` và các lệnh thiết lập vẫn từ chối phạm vi ở Lưu trữ.
- **Bộ thử.** `n4_versions/tests/archived_volume.rs` (ca 1–5, 7) và `n6_framework/configuration/tests/archived_scope.rs` (ca 6, bất biến 2–4).
  - Đỏ trên mã cũ, đều vì `notfound.archived`: ca 1, ca 4, khôi phục mốc ở ca 5, và hai ca kề bên (Chương cùng Quyển ở Lưu trữ; Quyển không đặt riêng thì theo Truyện).
  - Hồi quy, xanh trên mã cũ: ca 2, 3, 7, tạo phiên bản và đặt bản chính ở ca 5. Ca 6 đỏ khi thử nới thẳng `scope_path`.
- **Kiểm.** `cargo fmt`, `clippy`, `kiem_tra.py`, `kiem_hop_dong.py` và mọi `tools/check_*.py` đạt. `cargo test`: chỉ ba ca `p_c13_…` chỉ đọc đỏ vì máy chạy bằng root; chạy lại cả nhóm `p_c13` bằng người dùng thường thì 21/21 đạt. Không sửa kỳ vọng nào sẵn có.
- **Còn mở.** Không có. Nhật ký viết của các lượt gõ này vẫn không ghi, đúng mục Ngoài miền.
- **Tiêu hao.** Một phiên; không có số đo hạn mức.

**Câu hỏi cho chủ dự án.** Không có.

**Đóng phiếu (TL, 29/12):** PR #1111 đã gộp vào `main` qua PR ghép #1143.
