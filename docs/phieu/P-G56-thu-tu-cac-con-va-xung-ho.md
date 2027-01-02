# P-G56 · Xếp thứ tự các con để app chọn đúng «bác» hay «chú»

- **Tạo lúc** 2026-12-31 08:30 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, cây gia đình.
- **Bản sửa của** Không có. Chủ dự án chốt 31/12 08:03, câu 26 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). MD-52. TL sửa 31/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0830.md). TL sửa 1/1 theo [đối chiếu mục đích 1/1 2:22](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0222-quan-he.md). TL sửa 1/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0330.md). Phần 2 chuyển thành [P-G78](P-G78-me-ke-em-chong-co-ten-goi.md). TL sửa 1/1 theo mô phỏng [#1855](https://github.com/nguyenvanhoang0/Lilikan/pull/1855). TL sửa 1/1 theo mô phỏng [#1863](https://github.com/nguyenvanhoang0/Lilikan/pull/1863). TL sửa 1/1 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1830.md). TL sửa 1/1 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2230.md).

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Schema, Hợp đồng, UI/UX · **Mô phỏng** #1863 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E38](P-E38-noi-man-quan-he.md); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G56`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 1–120 | 1–120 | 399 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct/family/terms.rs` | dòng 1–159 | 1–159 | 506 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 90–449 | 90–449 | 1.345 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/commands/read_models.rs` | dòng 62–196 | 62–196 | 546 |
| 5 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 35–88 | 35–88 | 192 |
| 6 | `crates/lilikan-core/src/modules/m03_rel/package/wire.rs` | dòng 28–55 | 28–55 | 40 |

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
| 5 | Hai con cùng cha mẹ, xem xưng hô với nhau; hai người chỉ nối bằng «anh chị em của» | «anh», «em», «chị» đúng theo thứ tự; như nay, mời «Nối chung cha mẹ» như [P-E38](P-E38-noi-man-quan-he.md) |
| 6 | Đường xa hơn: con của bác, con của chú | «anh họ», «em họ» theo vai cha mẹ, đúng luật sẵn có của bảng xưng hô |
| 7 | Sinh đôi | xếp như thường; để trống thì hai từ |
| 8 | Gộp hồ sơ hai người con; gỡ một quan hệ cha con; khôi phục | thứ tự giữ, không trùng chỗ; Hoàn tác gộp thì thứ tự về như trước |
| 9 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện; gói cũ | đủ; trống |
| 10 | Chỉ bàn phím | «Lên», «Xuống» ở ⋯ của từng người trong nhóm con |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` gồm phần gói, và bộ thử; **một** migration ở `docs/phat-trien/sqlite/workspace/m03_rel/`; `src-tauri/src/relation.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh ở Hợp đồng, phiếu cho phép); `app/src/lib/features/relations/`, `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Thứ tự nằm ở quan hệ cha con (một cột), không ở hồ sơ.
- Một lệnh `rel_child_order_set`: `op_id`, `context_id`, `parents` (một hoặc hai ID), `ordered_child_ids`. Một người: ghi cho con của người đó; con không có trong danh sách là chưa xếp. Hai người: chỉ nhận **con chung**, ghi cả hai phía trong một giao dịch; con riêng giữ nguyên chỗ so với nhau và so với con chung gần nhất phía trước, chưa xếp thì vẫn chưa xếp.
- Hoàn tác không cần bảng mới, khuôn `cal_rebuild_undo`: lượt xếp trả `before` và `after` (mã quan hệ kèm thứ tự, mọi phía đã ghi); `rel_child_order_undo` nhận lại cả hai. Thứ tự đang có khác `after` thì `conflict.state`; đã đúng `before` thì thành công. Chỉ hoàn tác được từ thông báo, không qua lần mở app sau.
- ID trùng, hay không phải con đang dùng của (các) người đó: `conflict.state`, không ghi gì.
- **Lúc đọc:** `kinship` đã nhận sẵn phép so lớn nhỏ, nay hai nơi gọi (`read_models.rs`, `kinship_gaps` ở `family.rs`) truyền «không biết». `RelKin` và `RelFamilyGetRes` thêm dấu «hai phía trái nhau», tách khỏi `missing_seniority`, để màn không ghi nhầm «chưa biết ai lớn hơn». Quan hệ nuôi chưa tới mốc đang xem thì không tính, như cây nay.
- Mỗi chặng của đường đi (`PathStep`) thêm `adopted`, để màn ghi được «qua nhận nuôi» ở người chỉ có đường đi.
- Câu «chưa biết ai lớn hơn» của [P-E64](P-E64-gia-dinh-bac-ky-nang-noi-chon-tren-mau.md) có thêm nút «Xếp anh em».

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; tối đa 30 con.
- **Ngoài miền:** so với tuổi, ngày sinh (lõi chưa có năm sinh); thứ tự giữa các họ hàng xa theo vai vế dòng họ.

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
