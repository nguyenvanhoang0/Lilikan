# P-F87 · Hồ sơ Wiki có «Tên theo ngôn ngữ», đọc và ghi vào chính bảng Thuật ngữ

- **Tạo lúc** 2026-12-31 11:15 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, Thuật ngữ.
- **Bản sửa của** Không có. [đối chiếu mục đích 31/12 10:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1021-ban-dich.md), MD-256. A15 vẽ mục «Tên theo ngôn ngữ», chưa phiếu nào nhận; TL chọn không thêm chỗ lưu thứ hai. TL sửa 31/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1130.md).

- **Làn** B · **Bước** Đợt 5 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F76](P-F76-thuat-ngu-danh-sach-va-trang-doc.md); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F87`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A28-Thuat-ngu-ban-dich.md` | dòng 118–132 | 118–132 | 198 |
| 2 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 18–28 | 18–28 | 186 |

## Mục tiêu

Lập hồ sơ «Kiếm Tâm», ghi luôn tên tiếng Anh «Heart Sword» ngay ở hồ sơ. Lúc bắt đầu dịch, bảng Thuật ngữ đã có sẵn. Nay ghi vào «Tên khác» thì Thuật ngữ vẫn báo «chưa có tên đích», phải gõ lại 60 tên.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Thuật ngữ bật; hồ sơ có thuật ngữ gắn | Tổng quan có dòng «Tên theo ngôn ngữ»: «EN · Heart Sword · Đã duyệt»; bấm thì mở đúng mục ở Thuật ngữ |
| 1b | Chưa có thuật ngữ mà Wiki đã có tên loại «bản dịch» (`translated`) | «EN · Heart Sword · Tên ở Wiki» kèm nút «Đưa vào thuật ngữ…»; có cả hai mà khác nhau thì hiện cả hai, thuật ngữ đứng trước |
| 2 | Bấm «Thêm…» | hộp Thêm thuật ngữ, điền sẵn tên gốc và hồ sơ; lưu xong dòng hiện ngay |
| 3 | Hồ sơ «chưa có tên đích» ở Thuật ngữ mà đã có «Tên khác» | hộp Thêm gợi ý các tên đó để bấm chọn; không tự chọn |
| 4 | Nhiều ngôn ngữ, nhiều cách dịch cho một ngôn ngữ | mỗi cách một dòng, Đã duyệt đứng trước |
| 5 | Thuật ngữ tắt; kho chỉ đọc; hồ sơ Dùng chung | ẩn; mờ kèm lý do; ẩn, vì Thuật ngữ không nhận hồ sơ Dùng chung |
| 6 | Truyện có ba ngôn ngữ đích, mỗi bảng 2.000 thuật ngữ, chọn lần lượt 20 hồ sơ | mỗi bảng chỉ đọc một lần, giữ theo Truyện, đọc lại khi thuật ngữ đổi |

## Phạm vi sửa

`app/src/lib/features/wiki-browse/`, `app/src/lib/features/translation-terms/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust: các lệnh thuật ngữ sẵn có đủ dùng.

## Hợp đồng

- Hai màn không import nhau: hộp Thêm mở qua sổ màn.
- Không chép tên về Wiki, không thêm chỗ lưu.
- Ít nhất một ca so cầu mẫu với lõi thật.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.

## Tiến độ

- [ ] Ca đỏ
- [ ] Màn
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 qua lệnh thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Tự dịch tên.

## Bàn giao

Điền trước khi mở PR.
