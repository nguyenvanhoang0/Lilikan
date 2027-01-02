# P-G64 · Một Truyện đăng ở nhiều nơi: ghi, xem và đếm riêng từng nơi

- **Tạo lúc** 2026-12-31 10:15 (UTC+07:00)
- **Ảnh hưởng đến** Tiến độ, Phiên bản, Soạn thảo.
- **Bản sửa của** Không có. Chủ dự án chốt 31/12 10:05, câu 14 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). Đặc tả 09 dòng 1206 xếp nhiều đích vào Nâng cao: nay có từ bản đầu, ở mọi mức. TL sửa 31/12 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1030.md). TL sửa 31/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1230.md). TL sửa 31/12 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1430.md). TL sửa 1/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0830.md). Hàng 13, 14 từ [đối chiếu mục đích 1/1 10:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/1010-tien-do-dang.md). TL sửa 1/1 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1130.md). TL sửa 1/1 theo mô phỏng [#1865](https://github.com/nguyenvanhoang0/Lilikan/pull/1865). Ca 13, 14 cũ chuyển sang [P-G96](P-G96-ghi-da-dang-lai-nhieu-chuong.md). TL sửa 1/1 theo mô phỏng [#1872](https://github.com/nguyenvanhoang0/Lilikan/pull/1872). TL sửa 1/1 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1930.md). TL sửa 2/1 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1330.md).

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Hợp đồng, UI/UX · **Mô phỏng** #1872 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F57](P-F57-ghi-lan-dang-dung-ban.md) ([P-G61](P-G61-chuong-da-sua-sau-khi-dang.md) đã gộp #1848); **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G64`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 330–370 | 330–370 | 105 |
| 2 | `crates/lilikan-core/src/modules/m09_pub/targets.rs` | dòng 60–125 | 60–125 | 247 |
| 3 | `crates/lilikan-core/src/modules/m09_pub/snapshot.rs` | dòng 80–240 | 80–240 | 618 |
| 4 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 60–126 | 60–126 | 216 |
| 5 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 179–272 | 179–272 | 261 |
| 6 | `crates/lilikan-core/src/modules/m09_pub/corrections.rs` | dòng 112–195 | 112–195 | 326 |
| 7 | `crates/lilikan-core/src/modules/m09_pub/summary.rs` | dòng 112–123 | 112–123 | 48 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 73–105 | 73–105 | 132 |
| 9 | `docs/phat-trien/sqlite/workspace/m09_pub/0001_khoi_tao.sql` | dòng 20–45 | 20–45 | 149 |
| 10 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 46–80 | 46–80 | 83 |

## Mục tiêu

Truyện đăng ở «Trang tác giả» và «Diễn đàn». Tối nay đăng Chương 12 lên cả hai: một hộp, đánh dấu hai nơi, dán hai liên kết, ghi một lần. Tiến độ đang xem «Trang tác giả» ghi «32 đã đăng · 4 trong kho»; đổi sang «Diễn đàn» ghi «28 đã đăng · 8 trong kho». Nay chỉ ghi được vào nơi mặc định, nên phải đổi mặc định qua lại.

## Bất biến

1. Mỗi nơi có lần đăng, kho và cờ «đã sửa sau khi đăng» riêng; số của nơi này không lẫn nơi kia.
2. Ghi vào nhiều nơi trong một lượt là một giao dịch, một Hoàn tác.
3. Truyện chỉ có một nơi: màn và số y như trước phiếu này.
4. Nơi mặc định chỉ là nơi chọn sẵn, không giới hạn việc ghi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Hộp Ghi lần đăng, Truyện có từ hai nơi (một nơi thì không có ô đánh dấu, ghi vào nơi đó như nay) | mỗi nơi một ô đánh dấu, chọn sẵn các nơi của lần ghi trước ở Truyện này, lần đầu thì nơi mặc định; nơi nào Chương này **đã có** lần đăng thì không chọn sẵn, tác giả tự đánh dấu mới là bản cập nhật; mỗi nơi một ô liên kết; ngày dùng chung, đổi riêng được; bản chọn sẵn tính **theo từng nơi** (ca 2b) |
| 2b | Chương 12 xác nhận sẵn sàng v1 cho «Trang tác giả», sửa thêm rồi xác nhận v2 cho «Diễn đàn»; đánh dấu cả hai | «Trang tác giả» chọn sẵn v1, «Diễn đàn» v2; hai nơi khác bản thì phần chọn bản của từng nơi tự mở ra |
| 3 | Chương đã đăng ở một trong hai nơi | nơi đó ghi rõ «đã đăng v1 · 01/12»; ghi tiếp là bản cập nhật ở nơi đó |
| 4 | Đầu trang Tiến độ khi có từ hai nơi | ô chọn nơi, nhớ theo Truyện; số, nhóm, lọc theo nơi đang chọn |
| 5 | Một Chương ở hai nơi khác bản nhau | trang đọc kê từng nơi: «Trang tác giả · v2», «Diễn đàn · v1 · đã sửa sau khi đăng» |
| 6 | Xác nhận sẵn sàng | chọn được nhiều nơi; thu hồi riêng từng nơi |
| 6b | Sẵn sàng ở «Trang tác giả», rồi sẵn sàng ở «Diễn đàn»; hoàn tác lần sau | cả hai kho đều có Chương; hoàn tác thì kho của «Trang tác giả» còn nguyên |
| 6c | Xác nhận hai nơi, lỗi giữa chừng; Hoàn tác | không nơi nào đổi; một lần thu hồi cả hai, mốc cũ của từng nơi trở lại |
| 6d | Mốc «Sẵn sàng đăng» không ghi nơi, đặt lúc Đăng kỳ còn tắt; xác nhận cho một nơi | được thay, như nay |
| 7 | «Ghi nhiều Chương đã đăng…» | chọn một nơi như P-F57, bất kỳ nơi nào; đổi nơi trong hộp thì xem trước tính lại |
| 7b | 32 Chương đã đăng ở «Trang tác giả», nay ghi cả 32 cho «Diễn đàn» | không Chương nào bị bỏ ra |
| 8 | Dấu «Đã đăng» ở trang Truyện, trang Quyển, cột Phiên bản | có khi đã đăng ở ít nhất một nơi; chú giải kê các nơi |
| 9 | Đổi tên nơi; đặt mặc định khác | lần cũ giữ nguyên nơi |
| 10 | Hoàn tác khi một trong hai lần đã được sửa ngày, liên kết hay bản | `conflict.state`, nêu nơi đó, không bỏ nửa lượt |
| 11 | Gửi lại cùng `op_id`; sao lưu, phục hồi, nhập gói | một lượt; đủ mọi nơi; lần xác nhận đầu tiên ở một nơi (không thay mốc nào) sao lưu rồi phục hồi được |
| 12 | 5 nơi, 3.000 Chương | thời gian đọc không quá 1,2 lần nay |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/`, `crates/lilikan-core/src/foundation/n2_library/progress.rs` và bộ thử; `src-tauri/src/` (tệp lệnh Đăng); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả các lệnh `pub_*`, hai lệnh ở Hợp đồng, phiếu cho phép); `app/src/lib/features/progress/`, `app/src/lib/features/versions/`, `app/src/lib/features/library/`, `app/src/lib/features/structure/` (chú giải của dấu), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; **một** migration ở `docs/phat-trien/sqlite/workspace/m09_pub/`; tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Lõi phải đổi **ba** chỗ: bỏ điều kiện «Target is not the story default» ở `records.rs`; `replace_progress` của N2 nay thu hồi mốc «Sẵn sàng đăng» theo Chương và ngôn ngữ, phải chỉ thay mốc của **cùng nơi**; `current_ready` ở `summary.rs` chọn một mốc cho mỗi cặp Chương và nơi. N2 không đọc bảng của M9: bên gọi truyền danh sách mốc phải thay.
- Hoàn tác từ thông báo gửi kèm giá trị lúc ghi của từng nơi, lõi so rồi mới bỏ cả lượt: `PubRecordVoidReq` thêm `expected` không bắt buộc, mỗi phần tử gồm mã lần đăng, ngày, múi giờ, liên kết, bản. Một phần tử lệch thì `conflict.state`, `fields` nêu nơi đó. `matches_recorded` để nhận ra lượt gửi lại, đã xét cả lần cập nhật: giữ nguyên. «Bỏ lần ghi nhầm…» ở trang đọc giữ như nay.
- Lệnh mới `pub_readiness_confirm_targets`: nhiều nơi trong một giao dịch, mỗi nơi một ID mốc riêng, chung mã lượt; `pub_readiness_revoke` nhận cả mã lượt. `pub_readiness_confirm` giữ nguyên.
- **Migration:** mã lượt dùng `work_progress.batch_id` đã có từ P-G61, chung với [P-G96](P-G96-ghi-da-dang-lai-nhieu-chuong.md); `pub_readiness` chỉ thêm mã mốc bị thay, để thu hồi một lượt thì trả lại mốc cũ của từng nơi (ca 6c); gói cũ vắng trường đó thì để trống. Trường trống thì **không ghi khóa đó** vào gói: phép kiểm gói từ chối một mã trống.
- **Nhớ nơi đã chọn (ca 2, 4):** `localStorage` của app, khóa gắn mã kho và mã Truyện, khuôn `features/library/vault-notices.ts`. Đây chỉ là lựa chọn bày sẵn trên máy này, không đi theo kho; đọc không được thì coi như lần đầu. Nơi đã xóa thì bỏ qua. Không thêm khóa cấu hình ở lõi.
- `pub_record_add_targets` trả mã lượt **và** từng nơi: mã lần đăng, ngày, múi giờ, liên kết, bản, để thông báo Hoàn tác gửi lại làm `expected`. `pub_readiness_revoke` nhận `pick` (một mốc hay cả lượt), khuôn `PubRecordVoidReq`.
- Thu hồi trả lại đúng mốc cũ theo mã M9 đã lưu, bằng một hàm của N2 nhận cặp (mốc thu hồi, mốc trả lại), không đoán theo giờ. Mốc cũ đã bị một lần xác nhận sau thay tiếp: `conflict.state`, nêu nơi đó.
- `codec.rs`: phép điền trường vắng của gói cũ mở rộng sang `pub_readiness`.
- Hộp chọn nhiều nơi là thành phần riêng, không viết thêm vào `ProgressPage.svelte`.
- Lệnh mới `pub_record_add_targets` ghi một Chương vào nhiều nơi trong một lượt, cùng mã lượt để `pub_record_void` hoàn tác cả lượt.
- Câu hỏi «chuyển Chương sẵn sàng sang nơi mặc định mới» ở P-F57 ca 5 bỏ khi phiếu này gộp: mỗi nơi giữ kho của mình.
- A26 mục 4 vẽ một Đích và «Chọn đích»: dùng lại chỗ đó, phần thêm ghi Chỗ lệch.
- Ít nhất một ca so cầu mẫu với lõi thật.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; tối đa 20 nơi.
- **Ngoài miền:** lịch đăng; gỡ rồi đăng lại sau khi gỡ; nơi đăng cho bản dịch; tự đăng lên web.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần 1: lõi và lệnh
- [ ] Phần 2: màn
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 10 qua lệnh thật.
- [ ] Bộ thử của P-G22, P-F57 đạt, trừ ca «chỉ nơi mặc định», kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Kết nối tới trang đăng truyện.

## Bàn giao

Điền trước khi mở PR.
