# P-G62 · Mô-đun đọc được trạng thái ngay trước khi mạch kể đổi (điểm gọi ở lõi)

- **Tạo lúc** 2026-12-31 09:50 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện; Mệnh đề, Dữ kiện theo mốc về sau.
- **Bản sửa của** Không có. [Báo cáo định kỳ 31/12 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0830.md), mục 9: N2 chỉ báo **sau khi** đã ghi vị trí mới, nên P-E51 Phần 2 và P-G55 không đọc được giá trị cũ. TL sửa 31/12 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1030.md).

- **Làn** A · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N2) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-G13](P-G13-chuyen-nguoi-giu-va-bao-khi-doi-chuong.md), [P-E51](P-E51-nen-tren-man-menh-de.md), [P-G55](P-G55-doi-chuong-ma-trang-thai-khac-truoc.md)

## Mục lục đọc

**3 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G62`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 40–140 | 40–140 | 286 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 1–200 | 1–200 | 838 |
| 3 | `docs/phieu/P-A84-diem-noi-chung-cua-lenh.md` | dòng 24–80 | 24–80 | 1.317 |

## Mục tiêu

Một mô-đun đăng ký nghe mạch kể. Tác giả dời Chương 24 lên trước Chương 22: mô-đun được gọi hai lần trong **cùng** giao dịch, trước khi ghi (đọc ra thứ tự cũ) và sau khi ghi (thứ tự mới), và lần sau nhận lại đúng thứ nó đã giữ ở lần trước.

## Bất biến

1. Lần gọi trước không ghi gì, và chạy trước mọi thay đổi vị trí, Lưu trữ hay khôi phục của lượt.
2. Lượt không đổi mạch kể thì không gọi lần sau; thứ đã giữ bị bỏ.
3. Mô-đun không khai lần gọi trước thì chạy y như nay, không thêm câu SQL nào.
4. Lỗi ở lần nào cũng quay lui cả lượt.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Dời một Chương; dời nhiều Chương; dời mọi Chương của một Quyển bằng `lib_chapters_move` | mỗi lượt một cặp gọi, biết trước các Chương sẽ đổi chỗ |
| 1b | Đổi chỗ hai Quyển trong danh sách (P-A96) | không gọi: mạch kể không đổi |
| 2 | Lưu trữ, khôi phục Chương, Quyển; lấy lại Quyển | như ca 1 |
| 3 | Đảo hai cảnh trong Chương, dời cảnh sang Chương khác | một cặp gọi ở điểm nối của cảnh; lần trước đọc ra thứ tự cũ |
| 4 | Dời về đúng chỗ cũ; gửi lại cùng `op_id` | không gọi lần sau; không gọi lần nào |
| 5 | Hoàn tác lượt dời | là một lượt mới, có đủ cặp gọi |
| 6 | Mô-đun ở lần gọi trước báo lỗi | không gì được ghi |
| 7 | 3.000 Chương, không mô-đun nào khai | số câu SQL và thời gian như nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (`narrative.rs`, `chapter.rs`, `chapter_moves.rs`, `volume*.rs`), `crates/lilikan-core/src/modules/m04_tl/` (chỗ báo dời cảnh), `crates/lilikan-core/src/contracts/scene_change.rs`, `src-tauri/src/module_hooks.rs` và bộ thử. Không mô-đun nào dùng ở phiếu này, trừ một mô-đun giả trong bộ thử. Không migration, không lệnh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Có **hai** điểm nối: Chương đi qua `NarrativeChangeHook`, cảnh đi qua `SceneChangeHook`. Thêm cùng một kiểu hàm có thân mặc định vào cả hai, để mô-đun đang có không phải sửa. Thứ được giữ giữa hai lần sống trong lượt gọi, không lưu xuống kho.
- [P-A99](P-A99-chia-chuong-loi.md) chia Chương cũng đổi mạch kể: bên gộp sau dùng điểm gọi này.
- Với cảnh, `with_scene_hooks` chỉ biết cảnh nào đổi sau khi đã ghi: lần gọi trước chỉ nhận ngữ cảnh, mô-đun tự giữ phần nó cần.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06.
- **Ngoài miền:** xem trước khi đang kéo.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3 với kho nhiều Quyển.
- [ ] Bộ thử của P-A84, P-M69, P-M70 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Mở việc nào ở Cần xử lý.

## Bàn giao

Điền trước khi mở PR.
