# P-A98 · Đổi được chỗ Quyển trong danh sách, và Quyển gom sau đứng đúng chỗ (lõi)

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** danh sách Quyển, số «Quyển N».
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 20:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2012-cau-truc.md), MD-20, và câu 3 của người duyệt [#1197](https://github.com/nguyenvanhoang0/Lilikan/pull/1197).

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N2) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-E92](P-E92-trang-quyen-co-tab-va-menu.md)

## Mục lục đọc

**3 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A98`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 80–150 | 80–150 | 219 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/empty_items.rs` | dòng 50–110 | 50–110 | 293 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 300–420 | 300–420 | 301 |

## Mục tiêu

Truyện 12 Chương. Gom Chương 7–12 thành Quyển trước, rồi gom 1–6: Quyển chứa Chương 1–6 đứng đầu và là «Quyển 1». Quyển tiền truyện tạo sau đưa lên đầu được. Nay Quyển luôn xếp theo lúc tạo.

## Bất biến

1. Đổi chỗ Quyển không đổi khóa thứ tự, số hay Quyển của Chương nào.
2. Mỗi Quyển giữ ID, tên, bìa; hai Quyển không trùng khóa thứ tự.
3. Một lượt là một giao dịch, có lịch sử cấu trúc như các lượt khác của N2.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Hai ca ở Mục tiêu | như Mục tiêu |
| 2 | Đưa Quyển lên trước, xuống sau; Hoàn tác | chỉ đổi chỗ Quyển; **không Chương nào đổi thứ tự kể hay số** |
| 3 | Đầu, cuối danh sách | `input.invalid`, không ghi |
| 4 | Có Quyển đang ở Lưu trữ xen giữa | bỏ qua khi tính chỗ; khôi phục về đúng chỗ tương đối |
| 5 | Quyển mới còn trống | cuối danh sách, như nay |
| 6 | Quyển chưa đặt tên, chưa có Chương nhưng có hồ sơ hoặc ý tưởng riêng, bấm «Quyển mới» | tạo Quyển mới, không mở lại Quyển ấy như Quyển trống |
| 7 | Gửi lại cùng `op_id`; sao lưu, phục hồi | không ghi lần hai; giữ thứ tự |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; `src-tauri/src/library.rs`; một lệnh mới ở `lenh_nen_v0.toml` (phiếu cho phép); `app/src/lib/bridge/`; tệp sinh. Không migration.

## Hợp đồng

- Lệnh nhận Quyển và Quyển đứng ngay sau nó (trống là cuối), trả danh sách mới; Hoàn tác là gọi lại với chỗ cũ.
- Gom vào Quyển mới: đặt Quyển theo chỗ kể của Chương đầu tiên được gom, so với Chương đầu của các Quyển khác.
- Ca 6: N2 không đọc bảng mô-đun; dùng điểm hỏi sẵn có mà xóa Quyển đang dùng để biết «còn gì trong Quyển».

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** dời Quyển kéo theo thứ tự Chương.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 6 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện: hai lệnh ở menu ⋯ của Quyển do [P-E92](P-E92-trang-quyen-co-tab-va-menu.md) nhận.

## Bàn giao

Điền trước khi mở PR.
