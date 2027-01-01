# P-G96 · Đăng lại 30 Chương đã sửa thì ghi một lượt; chữ vừa nhập chính là chữ đã đăng

- **Tạo lúc** 2027-01-01 18:34 (UTC+07:00)
- **Ảnh hưởng đến** Tiến độ xuất bản.
- **Bản sửa của** Không có. Tách 1/1 từ [P-G64](P-G64-nhieu-noi-dang-cung-luc.md) ca 13, 14 theo mô phỏng [#1865](https://github.com/nguyenvanhoang0/Lilikan/pull/1865). MD-349, MD-350.

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng, UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md), [P-F57](P-F57-ghi-lan-dang-dung-ban.md), [P-G61](P-G61-chuong-da-sua-sau-khi-dang.md); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G96`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m09_pub/batch.rs` | dòng 59–160 | 59–160 | 257 |
| 2 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 179–272 | 179–272 | 261 |

## Mục tiêu

Sửa văn cả Quyển rồi đăng lại 30 Chương. Lọc «đã sửa sau khi đăng», bấm «Ghi đã đăng lại 30 Chương…», chọn một ngày, xong. Nay phải mở từng Chương, khoảng 120 lần bấm.

Chuyển sang Lilikan bằng cách nhập 32 Chương từ đúng tệp đã đăng: ghi được ngay rằng chữ vừa nhập là chữ độc giả đang đọc.

## Bất biến

1. App không tự đoán bản đã đăng: mọi bản đều do tác giả chọn hoặc thấy chọn sẵn trước khi ghi.
2. Một lượt là một giao dịch, một Hoàn tác.
3. Lần đăng cũ giữ nguyên; đăng lại là lần mới nối vào lần cũ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Đang lọc «đã sửa sau khi đăng», 30 Chương vừa đăng lại (MD-349) | «Ghi đã đăng lại 30 Chương…»: hộp ghi nhiều Chương, một ngày, mỗi Chương chọn sẵn mốc theo ngày, bỏ ra được từng Chương; một Hoàn tác. Nay phải ghi từng Chương, 120 lần bấm |
| 2 | Một Chương trong lượt chưa từng đăng, hoặc chữ không đổi từ lần đăng | bị bỏ ra, nêu tên và lý do trước khi ghi |
| 3 | Một Chương không có mốc nào trước ngày đăng lại | không chọn sẵn, tác giả tự chọn hoặc bỏ ra |
| 4 | Ghi xong, Hoàn tác | cờ «đã sửa sau khi đăng» của mọi Chương trở lại |
| 5 | Nhập 32 Chương từ đúng tệp đã đăng rồi ghi đã đăng (MD-350) | nút thứ ba cho cả danh sách: «Chữ đã nhập là chữ đã đăng», chọn mốc nhập của mỗi Chương; chỉ hiện khi có Chương không có bản nào trước ngày đăng. «Gắn bản…» ở Chương đó chọn sẵn mốc nhập. App không tự chọn |
| 6 | Đã sửa vài Chương sau khi nhập rồi mới ghi | mốc nhập vẫn chọn được; Chương đã sửa có cờ «đã sửa sau khi đăng» |
| 7 | Gửi lại cùng `op_id`; kho chỉ đọc; 3.000 Chương | một lượt; mờ kèm lý do; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/` và bộ thử; `src-tauri/src/` (tệp lệnh Đăng); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một trường ở Hợp đồng, phiếu cho phép); `app/src/lib/features/progress/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `pub_record_add_many` nay chặn mọi Chương đã có lần đăng ở nơi đó (`BatchOutcome::Blocked`). Thêm trường `republish` (vắng là như nay): bật thì mỗi Chương ghi một lần `republish`, nối vào lần đăng đang dùng.
- Mốc nhập là mốc đầu tiên do lượt nhập của P-G35 ghi; người làm nêu cách nhận ra nó ở kế hoạch, không suy từ giờ.
- Dùng lại hộp ghi nhiều Chương của P-F57. Bên gộp sau với P-G64 nối ô chọn nơi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** ghi cho nhiều nơi trong một lượt (P-G64); lần đăng của bản dịch.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4 qua lệnh thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Tự đăng lên web.

## Bàn giao

Điền trước khi mở PR.

## Bàn giao

Điền trước khi mở PR.
