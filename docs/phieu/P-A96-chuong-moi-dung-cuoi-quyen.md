# P-A96 · Chương mới đứng đúng cuối Quyển, và Quyển đổi chỗ được trong danh sách

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, số Chương.
- **Bản sửa của** Không có. Gộp P-A98 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. TL viết 29/12 theo [đối chiếu mục đích 20:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2012-cau-truc.md), MD-16; TL đã đọc mã, đúng. **Làm sớm:** Chương mới đang nằm sau cả Quyển 2.

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-E85](P-E85-chuong-truoc-sau-trong-soan-thao.md), [P-E91](P-E91-sap-lai-trang-quyen.md)

## Mục lục đọc

**6 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A96`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 120–200 | 120–200 | 247 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 272–289 | 272–289 | 78 |
| 3 | `docs/phieu/P-A29-tao-hoac-mo-lai-muc-trong.md` | dòng 28–70 | 28–70 | 1.397 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 80–150 | 80–150 | 219 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/empty_items.rs` | dòng 50–110 | 50–110 | 293 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 300–420 | 300–420 | 301 |

## Mục tiêu

Quyển 1 có Chương 1, 2; Quyển 2 có Chương 3, 4. Thêm Chương cuối Quyển 1: ra **Chương 3**, hai Chương của Quyển 2 thành 4 và 5. Thông báo «Đã tạo Chương 3. 2 chương sau đổi số.» Nay ra Chương 5, được hiểu là kể sau Quyển 2.

## Bất biến

1. Khóa thứ tự của các Chương đã có không đổi; chỉ số hiển thị tính lại.
2. Thứ tự kể là của cả Truyện; Chương mới đứng liền sau Chương cuối của Quyển nhận.
3. Gửi lại cùng `op_id` không tạo thêm, không đổi chỗ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Quyển cuối của Truyện; Truyện không có Quyển | như nay, sau Chương cuối |
| 3 | Quyển chưa có Chương nào | như nay, sau Chương cuối của Truyện |
| 4 | Không chọn Quyển, Truyện có Quyển | như nay, sau Chương cuối của Truyện |
| 5 | Chương cuối **của Quyển đó** còn trống | mở lại Chương ấy, không tạo thêm |
| 6 | Quyển có Chương xen kẽ với Chương ngoài Quyển | sau Chương cuối của Quyển theo thứ tự kể |
| 7 | Chương kế đang ở Lưu trữ | khóa thứ tự không trùng; khôi phục về đúng chỗ |
| 8 | Bấm hai lần, gửi lại cùng `op_id` | một Chương |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; mô tả `lib_chapter_create` ở `lenh_nen_v0.toml` (phiếu cho phép); `app/src/lib/bridge/` (bộ lệnh mẫu), `app/src/lib/features/library/` (thông báo), `app/src/lib/i18n/vi.json`, `app/tests/`; tệp sinh. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Dùng chung cách tính khóa với `placement_key` ở `drafts.rs`, không viết bản thứ hai.
- Chèn vào giữa mạch là đổi mạch kể: gọi cùng điểm nối mà lượt dời Chương gọi ([P-A84](P-A84-diem-noi-chung-cua-lenh.md) đang nối cho mọi mô-đun).
- `P-A29` ca 8, 9, 23 kiểm theo cách cũ: chỉ đổi kỳ vọng ở ca có Quyển nằm sau.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 Chương.
- **Ngoài miền:** chọn chỗ chèn khi tạo.

## Phần 2 · Đổi được chỗ Quyển trong danh sách, và Quyển gom sau đứng đúng chỗ (lõi) (từ P-A98 cũ)

### Mục tiêu

Truyện 12 Chương. Gom Chương 7–12 thành Quyển trước, rồi gom 1–6: Quyển chứa Chương 1–6 đứng đầu và là «Quyển 1». Quyển tiền truyện tạo sau đưa lên đầu được. Nay Quyển luôn xếp theo lúc tạo.

### Bất biến

1. Đổi chỗ Quyển không đổi khóa thứ tự, số hay Quyển của Chương nào.
2. Mỗi Quyển giữ ID, tên, bìa; hai Quyển không trùng khóa thứ tự.
3. Một lượt là một giao dịch, có lịch sử cấu trúc như các lượt khác của N2.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Hai ca ở Mục tiêu | như Mục tiêu |
| 2 | Đưa Quyển lên trước, xuống sau; Hoàn tác | chỉ đổi chỗ Quyển; **không Chương nào đổi thứ tự kể hay số** |
| 3 | Đầu, cuối danh sách | `input.invalid`, không ghi |
| 4 | Có Quyển đang ở Lưu trữ xen giữa | bỏ qua khi tính chỗ; khôi phục về đúng chỗ tương đối |
| 5 | Quyển mới còn trống | cuối danh sách, như nay |
| 6 | Quyển chưa đặt tên, chưa có Chương nhưng có hồ sơ hoặc ý tưởng riêng, bấm «Quyển mới» | tạo Quyển mới, không mở lại Quyển ấy như Quyển trống |
| 7 | Gửi lại cùng `op_id`; sao lưu, phục hồi | không ghi lần hai; giữ thứ tự |

### Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; `src-tauri/src/library.rs`; một lệnh mới ở `lenh_nen_v0.toml` (phiếu cho phép); `app/src/lib/bridge/`; tệp sinh. Không migration.

### Hợp đồng

- Lệnh nhận Quyển và Quyển đứng ngay sau nó (trống là cuối), trả danh sách mới; Hoàn tác là gọi lại với chỗ cũ.
- Gom vào Quyển mới: đặt Quyển theo chỗ kể của Chương đầu tiên được gom, so với Chương đầu của các Quyển khác.
- Ca 6: N2 không đọc bảng mô-đun; dùng điểm hỏi sẵn có mà xóa Quyển đang dùng để biết «còn gì trong Quyển».

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** dời Quyển kéo theo thứ tự Chương.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 5, 6 đỏ trước khi sửa.
- [ ] Phần 2: Mọi ca của Bảng ca; ca 1, 6 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách đánh số.

## Bàn giao

Điền trước khi mở PR.
