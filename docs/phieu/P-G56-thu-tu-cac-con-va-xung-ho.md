# P-G56 · Xếp thứ tự các con để app chọn đúng «bác» hay «chú»

- **Tạo lúc** 2026-12-31 08:30 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, cây gia đình.
- **Bản sửa của** Không có. Chủ dự án chốt 31/12 08:03, câu 26 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). MD-52. TL sửa 31/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0830.md). TL sửa 1/1 theo [đối chiếu mục đích 1/1 2:22](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0222-quan-he.md).

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Schema, Hợp đồng, UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E38](P-E38-noi-man-quan-he.md); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G56`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m03_rel/direct/family/terms.rs` | dòng 1–138 | 1–138 | 437 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 1–120 | 1–120 | 413 |

## Mục tiêu

Cha Hạnh và chú Tám đều là con ông Sáu. Ở cây gia đình, tác giả kéo chú Tám xuống sau Cha Hạnh. Xưng hô của Hạnh với Tám đổi từ «bác hoặc chú» thành «chú». Không xếp thì vẫn «bác hoặc chú», không ai bắt.

## Bất biến

1. Không bắt buộc, không hỏi, không thành việc. Chưa xếp thì hiện đủ các từ có thể, như nay.
2. App không tự đoán thứ tự từ ngày tạo hồ sơ hay thứ tự nhập.
3. Thứ tự giữ theo **từng người** cha hoặc mẹ. Kéo dưới một cặp thì ghi cả hai phía cho các con chung, một giao dịch, một Hoàn tác.
4. Lúc đọc: một phía trống thì theo phía kia; hai phía trái nhau thì hiện hai từ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; kéo ngược lại; Hoàn tác | «chú»; «bác»; như trước |
| 2 | Năm người con, mới xếp ba | so được trong ba người đó; người chưa xếp vẫn hiện hai từ |
| 3 | Con cùng cha khác mẹ | theo thứ tự ở phía cha; hai phía trái nhau thì hiện hai từ, nêu lý do |
| 3b | Xếp dưới ông bà Sáu, rồi gỡ quan hệ của cả hai con với ông Sáu | thứ tự còn, theo phía bà Sáu |
| 4 | Con nuôi | xếp chung được, có dấu nuôi như nay |
| 5 | Anh chị em ruột trực tiếp | «anh», «em», «chị» đúng theo thứ tự |
| 6 | Đường xa hơn: con của bác, con của chú | «anh họ», «em họ» theo vai cha mẹ, đúng luật sẵn có của bảng xưng hô |
| 7 | Sinh đôi | xếp như thường; để trống thì hai từ |
| 8 | Gộp hồ sơ hai người con; gỡ một quan hệ cha con; khôi phục | thứ tự giữ, không trùng chỗ |
| 9 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện; gói cũ | đủ; trống |
| 10 | Chỉ bàn phím | «Lên», «Xuống» ở ⋯ của từng người trong nhóm con |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` gồm phần gói, và bộ thử; **một** migration ở `docs/phat-trien/sqlite/workspace/m03_rel/`; `src-tauri/src/relation.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh đặt thứ tự, phiếu cho phép); hợp đồng đọc quan hệ nếu xưng hô đi qua đó; `app/src/lib/features/relations/`, `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Thứ tự nằm ở quan hệ cha con (một cột), không ở hồ sơ.
- Lệnh nhận cha hoặc mẹ và danh sách ID các con đã xếp theo thứ tự mới; người không có trong danh sách là chưa xếp. Danh sách lệch với kho: `conflict.state`.
- Câu «chưa biết ai lớn hơn» của [P-E64](P-E64-gia-dinh-bac-ky-nang-noi-chon-tren-mau.md) có thêm nút «Xếp anh em».

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; tối đa 30 con.
- **Ngoài miền:** so với tuổi, ngày sinh (lõi chưa có năm sinh); thứ tự giữa các họ hàng xa theo vai vế dòng họ.

## Phần 2 · Mẹ kế, em chồng, em vợ có tên gọi (MD-320)

Một commit riêng, cùng sửa `m03_rel/direct/family.rs` và `terms.rs`. Nay những người này có trong cây mà app không nói là gì.

| # | Tình huống | Được |
|---|---|---|
| 11 | Cha Hạnh lấy vợ kế ở Chương 30; nhìn từ Hạnh | «mẹ kế»; chồng sau của mẹ là «cha dượng». Chỉ khi người đó không phải cha mẹ đã ghi |
| 12 | Anh chị em của chồng, của vợ | «anh chồng», «chị chồng», «em chồng», «anh vợ», «chị vợ», «em vợ»; chưa biết ai lớn hơn thì hai từ như ca 2 |
| 13 | Hôn nhân đã kết thúc | theo luật sẵn có của hôn nhân đã kết thúc |
| 14 | Vợ của em chồng, cụ, con riêng của mẹ kế | không có từ: trả đường đi để màn ghi như ca 11 của [P-E64](P-E64-gia-dinh-bac-ky-nang-noi-chon-tren-mau.md) |

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đỏ trước khi sửa.
- [ ] Bộ thử của P-M71, P-G05, P-G06 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Bắt nhập tuổi.

## Bàn giao

Điền trước khi mở PR.
