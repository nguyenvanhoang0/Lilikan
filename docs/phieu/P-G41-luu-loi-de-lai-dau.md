# P-G41 · Lưu, sao lưu, phục hồi lỗi thì để lại một dòng để tìm nguyên nhân

- **Tạo lúc** 2026-12-30 19:50 (UTC+07:00)
- **Ảnh hưởng đến** Tệp báo lỗi.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1710-rieng-tu.md), MD-182 (05 DL-03, DL-04, DL-09); tách khỏi P-G11 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1830.md) mục 6.

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-G26](P-G26-chi-muc-loi-de-lai-dau.md) đã gộp #1409); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**4 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G41`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | dòng 320–420 | 320–420 | 295 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/storage.rs` | dòng 225–300 | 225–300 | 161 |
| 3 | `app/src/lib/workspace/autosave.ts` | dòng 1–120 | 1–120 | 852 |
| 4 | `src-tauri/src/editor.rs` | dòng 1–120 | 1–120 | 454 |

## Mục tiêu

Người thử báo «thỉnh thoảng chưa lưu được rồi tự hết». Mở tệp báo lỗi thấy đúng tối đó có ba đợt: mã lỗi gì, bao lâu thì hết. Nay không còn dấu nào.

## Bất biến

1. Việc lưu không bao giờ chờ, chậm hay lỗi vì phần này.
2. Tệp báo lỗi không chứa chữ của truyện, tên, ID hay đường dẫn.
3. Một đợt lỗi cho đúng một dòng, dù thử lại bao nhiêu lần.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Lưu lỗi năm lượt trong 40 giây rồi được | **một** dòng cho cả đợt: mã lỗi đầu tiên, 40 giây, loại «đã qua» |
| 2 | Lưu lỗi tới lúc đóng kho | một dòng, loại «chưa qua» |
| 3 | Hai bài cùng lỗi | mỗi bài một đợt riêng |
| 4 | Mã lỗi đổi giữa đợt | vẫn một dòng, theo mã đầu |
| 5 | Sao lưu lỗi; phục hồi lỗi | một dòng mỗi lượt |
| 6 | Tác giả tự hủy; thư mục kho vắng nên chờ | không ghi, vì không phải lỗi |
| 7 | Không ghi được tệp báo lỗi | bỏ qua, việc lưu không chậm hơn và không lỗi theo |
| 8 | Đọc lại tệp | không có chữ của truyện, tên Truyện, ID hay đường dẫn |

## Phạm vi sửa

`src-tauri/src/editor.rs`, `backup.rs`, `jobs.rs`, `state.rs` (đóng kho) và bộ thử; `crates/lilikan-core/src/foundation/n6_framework/diagnostics/`; `docs/phat-trien/sqlite/danh_muc_ma.toml` (loại mẫu mới, phiếu cho phép); tệp sinh. Không migration, không giao diện, không lệnh mới.

## Hợp đồng

- Nhịp thử lại nằm ở giao diện, adapter chỉ thấy từng lượt lưu: giữ **trong bộ nhớ** một đợt cho mỗi bài. Lượt lỗi đầu mở đợt; lượt lưu được, hay lúc đóng kho, đóng đợt và ghi.
- Mỗi dòng có một mã và một khoảng thời gian; «đã qua», «chưa qua», «sao lưu», «phục hồi» là các loại mẫu. Không ghi số lần thử.
- Theo khuôn `search_index` của P-G26, kể cả cách đổi mã lạ thành `internal.bug`.
- [P-E93](P-E93-tu-thu-lai-khi-luu-loi.md) đổi nhịp thử lại: không ảnh hưởng, vì đợt tính theo kết quả từng lượt.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-11.
- **Ngoài miền:** gửi báo lỗi đi; hiện số này trong app.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 5 đỏ trước khi sửa.
- [ ] Bộ thử đóng phiên (b17, b33) không chậm hơn.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi nhịp lưu.

## Bàn giao

Điền trước khi mở PR.
