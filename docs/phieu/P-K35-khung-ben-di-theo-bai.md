# P-K35 · Mở lại một bài thì các khung bên của bài đó mở lại theo

- **Tạo lúc** 2027-01-01 22:55 (UTC+07:00)
- **Ảnh hưởng đến** Người viết với hồ sơ mở bên cạnh; người viết hai Truyện song song.
- **Bản sửa của** Không có. [đối chiếu mục đích 1/1 22:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/2216-viet-hang-ngay.md), MD-384. Chốt A1.2 #64 (24/11), 09 dòng 294. TL sửa 1/1 theo mô phỏng [#1907](https://github.com/nguyenvanhoang0/Lilikan/pull/1907). TL sửa 1/1 theo mô phỏng [#1918](https://github.com/nguyenvanhoang0/Lilikan/pull/1918).

- **Làn** B · **Bước** Đợt 6 (sau beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), UI/UX · **Mô phỏng** #1918 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F39](P-F39-ket-qua-tim-mo-canh-chuong.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 3.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K35`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 170–196 | 170–196 | 105 |
| 2 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 488–560 | 488–560 | 384 |
| 3 | `app/src/lib/features/studio-tabs/saved-layout.ts` | dòng 1–105 | 1–105 | 446 |
| 4 | `app/src/lib/features/studio-tabs/saved-layout.ts` | dòng 199–272 | 199–272 | 355 |
| 5 | `app/src/lib/workspace/open-layout.ts` | dòng 1–156 | 1–156 | 732 |
| 6 | `app/src/lib/workspace/layout-keeper.ts` | dòng 1–82 | 1–82 | 377 |
| 7 | `app/src/app/StudioPage.svelte` | dòng 399–415 | 399–415 | 190 |
| 8 | `app/src/app/StudioPage.svelte` | dòng 665–687 | 665–687 | 103 |
| 9 | `docs/phieu/P-E68-soan-thao-nho-bo-cuc.md` | dòng 31–81 | 31–81 | 1.002 |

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
| 2 | Mở bài chưa từng mở, **cùng Truyện**; hai bản thảo cùng ở Thư viện | — | giữ các khung đang có |
| 3 | Mở bài chưa từng mở của **Truyện khác**; từ bản thảo ở Thư viện sang Chương và ngược lại | — | một khung, không chớp khung cũ rồi mới đóng |
| 4 | Mở bài đã nhớ bố cục, mà khung bên đang được sửa | khi lưu chưa xong | lưu xong mới thay; lưu lỗi thì giữ khung đó, báo như nay |
| 5 | Bố cục nhớ có hồ sơ đã vào Lưu trữ | — | bỏ đúng khung đó, các khung khác mở; câu báo đếm đúng số đã mở. Hồ sơ đã cất vẫn đọc được (`archived: true`), không ném lỗi |
| 5b | Khung nhớ là Chương 3, nay đang mở ở tab khác | — | bỏ khung đó, Chương 3 ở yên tab kia |
| 5c | Ở Chương 80 tự đóng hết khung bên rồi rời; đóng tab | — | lần sau mở một khung: «đã đóng hết» khác «chưa từng mở» |
| 6 | Cửa sổ hẹp hơn lúc nhớ | — | theo luật thu hẹp sẵn có |
| 7 | Lối mở từ Tìm kiếm của [P-F39](P-F39-ket-qua-tim-mo-canh-chuong.md) | — | theo phiếu đó, không đụng bố cục đã nhớ của bài đang viết |
| 8 | Đóng app, mở lại | — | đúng như [P-E68](P-E68-soan-thao-nho-bo-cuc.md) và P-F39 |
| 9 | 3.000 Chương đã mở qua | — | chỉ nhớ 200 bài gần nhất; tệp không vượt `bo_cuc_toi_da` |

## Phạm vi sửa

`app/src/lib/features/studio-tabs/`, `app/src/lib/workspace/` (`open-layout.ts`, `layout-keeper.ts`), `app/src/app/App.svelte`, `app/src/app/StudioPage.svelte`, `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (số 200, phiếu cho phép) và tệp sinh, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không mã Rust.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Nhớ lúc **rời** bài ở khung Chính. Tệp bố cục của P-E68 thêm một phần «theo bài»; bản cũ không có phần đó thì như nay, giữ `v: 1`. Khóa là `doc_id`, để bản thảo thành Chương không mất bố cục. Chỉ lưu mã, loại khung, cách chia, tỉ lệ; không lưu tên: đủ cả tên thì 200 bài đã hơn 200 KB, trần là 256 KB.
- `layout-keeper.ts` nay coi là đã lưu cả khi lệnh trả `saved: false`: sửa kèm, và không gửi lại mãi cùng một bố cục đã bị từ chối.
- Bản thảo ở khung nhớ đã thành Chương thì `context_id` cũng đổi: dùng lại chỗ P-E68 đang dời (`movedDocs`).
- Kiểm mục còn hay không **lúc mở bài**, không kiểm cả 200 bài lúc mở kho. Khung nhớ thay hết khung bên đang có; biết bài đích thuộc Truyện nào rồi mới đổi khung.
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
