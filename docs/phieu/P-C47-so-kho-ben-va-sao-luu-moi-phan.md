# P-C47 · Mất điện không làm app quên kho; sửa Wiki, Timeline cũng được tự sao lưu

- **Tạo lúc** 2027-01-01 00:50 (UTC+07:00)
- **Ảnh hưởng đến** mở app, sao lưu tự động, phục hồi.
- **Bản sửa của** Không có. [kiểm định mã nguồn 31/12 23:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/2348.md), mục 1, 2, 3; chưa phiếu nào nhận. TL đã đối chiếu `vault.rs` (`save`, `peek`, `lock`), `backup/automatic.rs` (`note_saved`). TL sửa 1/1 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0130.md). Ca 12 theo [kiểm định mã nguồn 1/1 1:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/0148.md), mục 2.

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E97](P-E97-tu-sao-luu-khi-ngung-go.md) đã gộp #1637); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**6 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C47`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/vault.rs` | dòng 485–560 | 485–560 | 306 |
| 2 | `src-tauri/src/vault.rs` | dòng 715–740 | 715–740 | 66 |
| 3 | `src-tauri/src/vault/restore.rs` | dòng 160–215 | 160–215 | 192 |
| 4 | `src-tauri/src/backup/automatic.rs` | dòng 60–150 | 60–150 | 469 |
| 5 | `src-tauri/src/backup/automatic.rs` | dòng 355–500 | 355–500 | 549 |
| 6 | `docs/phieu/P-B11-phuc-hoi-tao-kho.md` | dòng 20–60 | 20–60 | 780 |

## Mục tiêu

Mở app rồi mất điện ngay: bật máy lại, app vẫn thấy kho và mở được. Để app mở ba ngày chỉ dựng Wiki và Timeline: thư mục sao lưu có bản chứa phần vừa làm. Nay sổ kho có thể thành tệp rỗng và app không vào được kho nào; còn phần Wiki, Timeline chỉ được sao lưu khi có bài viết được lưu, hoặc lần mở app sau.

## Bất biến

1. Sổ kho hỏng, rỗng hay mất thì app vẫn tìm lại được mọi kho còn trong `vaults/`; không kho nào bị xóa hay ghi đè.
2. Việc dở của một kho không chặn mở kho khác.
3. Mọi thay đổi đã ghi vào kho đều có mặt trong một bản sao lưu tự động trong thời hạn của [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md), không cần sửa bản văn.
4. Kho không đổi gì thì không có thế hệ mới.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Sổ là tệp rỗng, hoặc JSON cụt | mất điện sau khi đổi tên tệp | đọc bản sổ liền trước; mở được kho, có một dòng nhật ký chẩn đoán |
| 2 | Cả hai bản sổ đều hỏng, trong `vaults/` còn đúng một kho | — | dựng lại sổ, mở luôn kho đó; không đọc được kho nào thì nói rõ và có lối Phục hồi, không báo «lỗi ngoài dự kiến» |
| 2b | Như ca 2 nhưng còn hai kho trở lên | — | **không tự mở**: danh sách kèm lần sửa cuối, số Chương, câu «App đã dựng lại danh sách kho. Chọn kho bạn đang viết.»; dấu «bản sao» chỉ nằm ở sổ nên không đoán |
| 2c | Hai bản làm việc cùng trỏ một thư mục kho | — | nêu cả hai, không tự bỏ bản nào |
| 3 | Ngắt giữa lúc ghi sổ | sau khi ghi tệp tạm; sau khi đổi tên | bản cũ hoặc bản mới, không bao giờ dở |
| 4 | Một lượt nối thư mục, hay phục hồi, dở mà không làm nốt được (ổ đã rút) | — | mở được kho khác; lỗi chỉ báo ở kho đó, lần sau thử lại |
| 5 | Kho từng phục hồi vào thư mục A, đã nối sang B; phục hồi gói khác vào A đang trống | — | được. Nay báo «Thư mục này đang là của một kho khác trên máy» |
| 6 | Chỉ sửa hồ sơ, Timeline, Lịch, Quan hệ, Mệnh đề, ý tưởng, thuật ngữ; app không đóng | — | có thế hệ mới của đúng Truyện, trong thời hạn của P-E97 |
| 7 | Sửa hồ sơ Dùng chung, ý ở Thư viện | — | gói Toàn Thư viện so lại theo nhịp sẵn có |
| 8 | Hoàn tác một lượt rà bản dịch | — | như ghi lượt rà |
| 9 | Chỉ mở xem, đổi cỡ chữ, đổi tab | — | không thế hệ mới, không đọc lại mọi gói |
| 9b | Kho 20 Truyện, sửa một hồ sơ | — | so đúng một Truyện |
| 10 | Tắt sao lưu tự động; kho chỉ đọc; mất ổ sao lưu | — | như nay |
| 11 | Đang viết liên tục ở kho 2 triệu từ | — | không khựng; ghi số đo của lượt so |
| 12 | Mở kho 500 Truyện, mỗi Truyện 200 Chương | — | không đọc từng Truyện, từng Quyển để biết nơi nào tắt nhật ký; số câu SQL không theo số Truyện. Nay đi hết Kệ, đo thử khoảng hai giây |

## Phạm vi sửa

`src-tauri/src/vault.rs`, `vault/`, `backup/automatic.rs`, `translation.rs` (ca 8), `journal.rs` (ca 12) và bộ thử; `crates/lilikan-core/src/foundation/n6_framework/` (một hàm đọc, ca 12); `crates/lilikan-core/src/foundation/n1_vault/storage/` (chỉ thêm hàm đọc mốc ghi nếu thiếu); `app/src/lib/features/settings/` hoặc `app/src/app/` (câu ở ca 2), `app/src/lib/i18n/vi.json`, `app/tests/`; tệp sinh. Không migration, không lệnh mới.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Hai phần, mỗi phần một commit: ca 1 đến 5 và 12, rồi ca 6 đến 11.
- Ghi sổ: ghi tệp tạm, `sync_all`, giữ bản liền trước, rồi đổi tên; dùng cách ghi bền sẵn có của lõi.
- **Ca 6:** mốc ghi là của cả kho, không nói Truyện nào đổi, và tăng cả khi chỉ xem. Vì vậy: một dấu riêng bỏ qua các bảng `local_*` (điểm Viết tiếp, tab, khung, cài đặt), không đổi nghĩa mốc cũ; có đổi thì chỉ xếp lượt so cho Truyện của màn vừa rời hoặc đang mở, màn của Thư viện thì cho gói Toàn Thư viện. Lượt tạo bù lúc mở app lo phần còn lại. Không sửa từng lệnh để tự báo. Lượt so nội dung đã có ở phần sao lưu, không viết lại.
- Ca 12: một hàm đọc ở N6 trả các Truyện, Quyển đang tắt bằng một câu SQL, giữ điều kiện «đang hoạt động» như nay.
- Ca 5: chỉ xét thư mục của lượt phục hồi **chưa xong**; lượt đã xong thì theo thư mục hiện tại của kho.
- [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md) (#1689), [P-F88](P-F88-don-sau-cac-dot-31-12.md) (#1706), [P-A93](P-A93-chuyen-thu-muc-kho.md) sửa cùng vùng: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-07, MHT-09.
- **Ngoài miền:** hai app cùng mở một kho; sao lưu khi app đã đóng.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần 1, Phần 2
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 5, 6 đỏ trước khi sửa; ca 6 qua lệnh thật.
- [ ] Bộ thử sao lưu tự động, mở kho, phục hồi đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi nhịp sao lưu, đổi dạng sổ.

## Bàn giao

Điền trước khi mở PR.
