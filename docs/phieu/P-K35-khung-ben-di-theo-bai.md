# P-K35 · Mở lại một bài thì các khung bên của bài đó mở lại theo

- **Tạo lúc** 2027-01-01 22:55 (UTC+07:00)
- **Ảnh hưởng đến** Người viết với hồ sơ mở bên cạnh; người viết hai Truyện song song.
- **Bản sửa của** Không có. [đối chiếu mục đích 1/1 22:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/2216-viet-hang-ngay.md), MD-384. Chốt A1.2 #64 (24/11), 09 dòng 294.

- **Làn** B · **Bước** Đợt 6 (sau beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F39](P-F39-ket-qua-tim-mo-canh-chuong.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K35`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 490–560 | 490–560 | 372 |
| 2 | `docs/phieu/P-E68-soan-thao-nho-bo-cuc.md` | dòng 30–80 | 30–80 | 989 |

## Mục tiêu

Viết Chương 80 với hồ sơ Hạnh và Ông Sáu bên cạnh. Sang sửa một lỗi ở Chương 12, đóng hai khung cho rộng. Về Chương 80: hai hồ sơ mở lại, kèm câu «Mở lại cùng 2 khung phụ của lần trước». Nay phải gọi lại từng hồ sơ.

## Bất biến

1. Khung đang giữ quyền sửa hay còn chữ chưa lưu không bị thay trước khi lưu xong.
2. Bố cục theo bài là thiết lập trên máy, không vào gói sao lưu, không ghi gì vào bài.
3. Bố cục hỏng hay trỏ mục không còn thì bỏ đúng khung đó.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | như Mục tiêu |
| 2 | Mở bài chưa từng mở, **cùng Truyện** | — | giữ các khung đang có |
| 3 | Mở bài chưa từng mở của **Truyện khác** | — | một khung |
| 4 | Mở bài đã nhớ bố cục, mà khung bên đang được sửa | khi lưu chưa xong | lưu xong mới thay; lưu lỗi thì giữ khung đó, báo như nay |
| 5 | Bố cục nhớ có hồ sơ đã vào Lưu trữ | — | bỏ đúng khung đó, các khung khác mở |
| 6 | Cửa sổ hẹp hơn lúc nhớ | — | theo luật thu hẹp sẵn có |
| 7 | Lối mở từ Tìm kiếm của [P-F39](P-F39-ket-qua-tim-mo-canh-chuong.md) | — | theo phiếu đó, không đụng bố cục đã nhớ của bài đang viết |
| 8 | Đóng app, mở lại | — | đúng như [P-E68](P-E68-soan-thao-nho-bo-cuc.md) và P-F39 |
| 9 | 3.000 Chương đã mở qua | — | chỉ nhớ 200 bài gần nhất |

## Phạm vi sửa

`app/src/lib/features/studio-tabs/`, `app/src/app/App.svelte`, `StudioPage.svelte`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Nhớ lúc **rời** bài ở khung Chính. Tệp bố cục của P-E68 thêm một phần «theo bài»; bản cũ không có phần đó thì như nay.
- Tài liệu hợp nhất 30/11 dòng 38 bảo bài mới mở một khung, A0 giữ khung đang có: TL chọn ca 2 và 3.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** bố cục đặt tên; đồng bộ bố cục giữa hai máy.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật chia khung.

## Bàn giao

Điền trước khi mở PR.
