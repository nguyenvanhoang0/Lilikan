# P-G61 · Tiến độ biết Chương nào đã sửa sau khi đăng, sau khi sẵn sàng; đặt nhãn nhiều Chương một lượt (lõi và lệnh)

- **Tạo lúc** 2026-12-31 09:50 (UTC+07:00)
- **Ảnh hưởng đến** Tiến độ, trang Quyển.
- **Bản sửa của** Không có. [Đối chiếu mục đích 31/12 9:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0912-tien-do-dang.md), MD-250, MD-251, MD-252.

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-G64](P-G64-nhieu-noi-dang-cung-luc.md)

## Mục lục đọc

**4 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G61`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m09_pub/progress.rs` | dòng 1–154 | 1–154 | 535 |
| 2 | `crates/lilikan-core/src/modules/m09_pub/snapshot.rs` | dòng 100–240 | 100–240 | 513 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/chapter_stages.rs` | dòng 1–146 | 1–146 | 475 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/progress_commands.rs` | dòng 1–140 | 1–140 | 506 |

## Mục tiêu

Sửa năm Chương đã đăng, rải từ Chương 3 đến 41: lượt đọc Tiến độ trả đúng năm Chương đó là «đã sửa sau khi đăng». Hoàn tác một câu về đúng như bản đã đăng thì Chương đó hết dấu. Đặt «Đã biên tập» cho 16 Chương bằng một lệnh, Hoàn tác trả đúng 16 nhãn cũ.

## Bất biến

1. So **theo nội dung**, không theo giờ hay số lần lưu.
2. Hai cờ chỉ để báo: không đổi nhãn, số trong kho, không mở việc.
3. Đặt nhãn nhiều Chương là một giao dịch: một Chương không đổi được thì không Chương nào đổi, trừ khi bên gọi đã bỏ nó ra.
4. Không giữ bản sao nào của chữ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Đã đăng v1, đang viết v2 khác v1 | «đã sửa sau khi đăng»; đã có lần đăng v2 thì so với lần gần nhất ở cùng nơi đăng |
| 3 | Lần đăng chưa gắn bản nào; bản đã đăng không còn đọc được | cờ trống, không đoán |
| 4 | Xác nhận sẵn sàng rồi viết thêm trong cùng buổi | cờ «đã sửa sau khi xác nhận» đúng; trả kèm giờ lưu và tên của bản đã xác nhận |
| 5 | Chỉ đổi tên Chương, thêm ghi chú | không là sửa chữ |
| 6 | Hai nơi đăng, một nơi đã có bản mới | cờ theo từng nơi |
| 7 | Đặt nhãn cho Chương trống, Chương ở Lưu trữ, Chương của Truyện khác | trả lý do từng Chương ở lượt xem trước; lệnh từ chối cả lượt nếu còn trong danh sách |
| 8 | Hoàn tác sau khi một Chương đã đổi nhãn tiếp | `conflict.state`, nêu Chương đó |
| 9 | Gửi lại cùng `op_id`, cùng và khác danh sách; kho chỉ đọc | một kết quả; `conflict.state`; `vault.read_only` |
| 10 | 3.000 Chương, 2.000 lần đăng | thời gian đọc không quá 1,2 lần nay; số câu SQL không theo số Chương |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/`, `crates/lilikan-core/src/foundation/n2_library/` (nhãn tiến độ) và bộ thử; `src-tauri/src/` (hai lệnh); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả `pub_story_progress_get`, hai lệnh ở Hợp đồng, phiếu cho phép); `app/src/lib/bridge/` (cầu mẫu); tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `pub_story_progress_get` thêm cho mỗi Chương: `edited_after_published`, `edited_after_ready`, và giờ lưu của bản đã xác nhận. So bằng `content_key` sẵn có.
- `lib_progress_confirm_many` { `op_id`, `context_id`, `chapter_ids`, `stage` } (tối đa 300) và `lib_progress_confirm_many_undo` { `op_id`, `target_op_id` }, cùng luật với lệnh một Chương.
- Màn ở [P-F57](P-F57-ghi-lan-dang-dung-ban.md) và [P-E91](P-E91-sap-lai-trang-quyen.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** xác nhận sẵn sàng đăng nhiều Chương; so với chữ trên trang web.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4 đỏ trước khi sửa.
- [ ] Bộ thử của P-G22, P-M50, P-B88 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
