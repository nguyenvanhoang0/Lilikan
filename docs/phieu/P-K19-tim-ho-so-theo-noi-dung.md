# P-K19 · Tìm hồ sơ bằng điều đã ghi trong hồ sơ, không chỉ bằng tên

- **Tạo lúc** 2026-12-29 22:50 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, Tìm kiếm.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 22:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2212-ho-so-wiki.md), MD-34. Đặc tả 09 xếp Cơ bản.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md) ([P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) đã gộp #1314) ([P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md) đã gộp #1344); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K19`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/search.rs` | dòng 1–144 | 1–144 | 543 |
| 2 | `app/src/lib/features/wiki-browse/browse.ts` | dòng 1–60 | 1–60 | 240 |
| 3 | `docs/phieu/P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md` | dòng 40–70 | 40–70 | 643 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 474–478 | 474–478 | 119 |

## Mục tiêu

Nhớ có một nhân vật phụ «bị sẹo ở cổ tay» mà quên tên. Gõ «sẹo cổ tay» ở danh sách Wiki: ra đúng hồ sơ, kèm mẩu chữ khớp.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, cả không dấu | như Mục tiêu |
| 2 | Khớp tên và khớp nội dung cùng lúc | khớp tên đứng trước |
| 3 | Chữ nằm trong tóm tắt, trường kiểu chữ, bài của mục, mục đang ẩn | bốn nơi đầu ra; mục ẩn thì ra kèm chữ «mục ẩn» |
| 4 | Vừa sửa hồ sơ | ra theo bản mới khi chỉ mục bắt kịp; đang cập nhật thì nói |
| 5 | Hồ sơ ở Lưu trữ, đã gộp | không ra |
| 6 | Kho có chỉ mục cũ | tự dựng lại một lần ở nền |
| 7 | 5.000 hồ sơ, 18 mục | dưới 200 ms trên máy đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/search.rs` và bộ thử; `src-tauri/src/wiki.rs`; `app/src/lib/bridge/`, `app/src/lib/features/wiki-browse/`, `app/src/lib/i18n/vi.json`, `app/tests/`; mô tả lệnh; tệp sinh.

## Hợp đồng

- Bộ chiếu thêm tóm tắt, giá trị trường kiểu chữ và bài của mục. Bài của mục cũng đang nằm ở nguồn `n3`: đọc cách P-B87 xử lý trước, không chiếu hai lần.
- Tách từ như Phần 2 của [P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md): khớp đủ mọi từ. Nhãn ô tìm đổi thành «Tìm theo tên hoặc nội dung».
- Màn Tìm kiếm chung có nhóm «Hồ sơ Wiki» trên dữ liệu thật, cùng nguồn này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-08.
- **Ngoài miền:** tìm theo quan hệ, theo mốc; ảnh.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 7 có số đo.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách tìm bản văn.

## Bàn giao

Điền trước khi mở PR.
