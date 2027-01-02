# P-K43 · Đặt nhãn cả lượt và đặt nhãn từng Chương cùng gắn vào bản chính

- **Tạo lúc** 2027-01-02 03:19 (UTC+07:00)
- **Ảnh hưởng đến** Tiến độ, trang Quyển.
- **Bản sửa của** Không có. [kiểm định mã nguồn 2/1 1:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/0148.md), mục 1. Tách từ [P-C50](P-C50-don-sau-cac-dot-01-01.md) hàng 13. TL sửa 2/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0330.md).

- **Làn** A · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-E91](P-E91-sap-lai-trang-quyen.md)

## Mục lục đọc

**2 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K43`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n4_versions/latest.rs` | dòng 1–65 | 1–65 | 349 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/progress_batch.rs` | dòng 245–390 | 245–390 | 601 |

## Mục tiêu

Chọn v1 làm bản chính rồi viết tiếp ở v2. Đặt «Đã biên tập» cho 16 Chương: nhãn gắn vào bản lưu mới nhất của v1, như khi đặt riêng từng Chương. Nay lượt đặt nhiều Chương gắn vào v2, nên vừa đặt xong dòng của Chương đã báo «đã sửa sau đó».

## Luật (TL chốt)

Nhãn nói về bản sẽ xuất, sẽ đăng, nên luôn gắn vào bản lưu mới nhất của **bản chính**. Chữ đang viết ở phiên bản khác không làm nhãn cũ đi. A26 ghi «Nhãn tiến độ của bản đang viết»: ghi Chỗ lệch. Cờ «sửa sau khi xác nhận» theo cùng luật, thay Bất biến 1 của P-G61 cho riêng cờ đó.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | hai cách đặt nhãn ra cùng một mốc |
| 2 | Chỉ có một phiên bản | như nay |
| 3 | Phiên bản chính vừa tạo, chưa viết gì | lấy mốc mà nó tách ra, thay luật để trống của P-A85; tách từ Chương trắng thì vẫn trống |
| 4 | Lần ghi sau cùng chữ với lần trước, mốc sau đã bị dọn | vẫn là «chưa sửa» |
| 5 | Đổi bản chính từ v1 sang v2 | nhãn cũ báo «đã sửa sau đó» khi chữ khác |
| 6 | Ảnh chụp lúc đăng (`m09_pub`) | cùng hàm, cùng mốc |
| 7 | Ô chọn bản khi ghi lần đăng ở Tiến độ | vẫn đủ v1 và v2, cùng các mốc mà nhãn và lần đăng trỏ tới |
| 8 | v1 là bản chính, đang viết v2, vừa xác nhận «Sẵn sàng đăng» | không báo «đã sửa sau khi xác nhận»: cờ này so với **bản chính**, cùng luật với nhãn. Cờ «sửa sau khi đăng» giữ như nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/` (một hàm), `n2_library/progress_batch.rs`, `crates/lilikan-core/src/modules/m09_pub/` (`snapshot.rs`, `edited.rs`) và bộ thử; `app/src/lib/bridge/` (`sample-stage-batch.ts`, chỗ tính `chapterTargets`); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả, phiếu cho phép). Không migration, không lệnh mới.

## Hợp đồng

- Một hàm ở `n4_versions/` **nhận một phiên bản**, trả mốc mới nhất của phiên bản đó. Nhãn gọi với bản chính; `revisions` gọi với từng phiên bản và giữ nguyên danh sách trả về. Bộ thử `labels_attach_to_the_version_being_written_not_the_main_one` đổi kỳ vọng và đổi tên theo luật trên.

## Miền hỗ trợ

- Trong miền: MHT-05; 3.000 Chương.
- **Ngoài miền:** nhãn riêng cho từng phiên bản.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn đặt nhãn nhiều Chương (P-E91).

## Bàn giao

Điền trước khi mở PR.
