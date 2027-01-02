# P-U12 · Đổi qua lại giữa các phiên bản: tên, cảnh đã nối về đủ, và trở lại là đúng bản đang viết

- **Tạo lúc** 2027-01-02 10:34 (UTC+07:00)
- **Ảnh hưởng đến** Phiên bản, tên Wiki trong bài, cảnh, Soạn thảo.
- **Bản sửa của** Không có. [đối chiếu mục đích 2/1 10:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/1021-phien-ban.md), MD-420, MD-421, MD-423.

- **Làn** A · **Bước** Đợt 5 (trước beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N4), UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**5 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U12`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n4_versions/main_version.rs` | dòng 60–145 | 60–145 | 292 |
| 2 | `crates/lilikan-core/src/foundation/n4_versions/create.rs` | dòng 60–150 | 60–150 | 357 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 425–600 | 425–600 | 516 |
| 4 | `docs/phieu/P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md` | dòng 20–65 | 20–65 | 723 |
| 5 | `app/src/app/DocPane.svelte` | dòng 465–530 | 465–530 | 343 |

- **Gấp** (TL 2/1): dữ liệu tác giả đã xác nhận bị mất chỗ mà không tự về, đúng loại lỗi chặn beta.

## Mục tiêu

Chương 12 có 40 chỗ nhắc nhân vật đã xác nhận. Viết lại ở v2 hai tuần, không ưng, bấm «Viết bản này» ở v1. Bốn mươi chỗ và các cảnh về đúng như trước khi tạo v2. Nay tên ở mọi đoạn từng viết lại thành «mất chỗ», gõ thêm rồi lưu cũng không về.

Ghim v1 làm bản chính, đang viết v2, sang Tìm kiếm rồi Esc: về đúng v2, gõ tiếp được. Nay ra v1 chỉ đọc.

## Bất biến

1. Ba lối về một bản cũ («Khôi phục…», «Viết bản này», «Viết bản mới từ đây…») cho **cùng** kết quả với mọi chỗ nối: tên Wiki, cảnh, ý, ghi chú, dữ kiện.
2. Đi v1 → v2 → v1 → v2 không mất thêm chỗ nào so với lúc rời từng bản.
3. Đổi phiên bản và dò lại chỗ nối là một giao dịch: có đủ, hoặc chưa đổi gì.
4. Đổi phiên bản không đổi chữ của bản nào.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca đầu ở Mục tiêu, bằng «Viết bản này» | giữa lượt ghi | như Mục tiêu; không còn việc «Cần gắn lại» của các chỗ đó |
| 2 | Như ca 1, bằng «Viết bản mới từ đây…»; rồi Hoàn tác lượt tạo | — | như ca 1; Hoàn tác về đúng v2 cùng chỗ nối của v2 |
| 3 | v1 → v2 → v1 → v2 | — | Bất biến 2 |
| 4 | Tác giả đã tự gắn lại, hoặc đã từ chối một tên, khi ở v2 | — | giữ quyết định của tác giả, không ghi đè; như P-G03 |
| 5 | Chỗ nối chỉ có ở v2, về v1 | — | mất chỗ, có việc như nay; sang v2 lại thì về |
| 6 | Chương 20.000 tiếng, 500 cảnh, 500 tên | — | trong mức thời gian của lượt Khôi phục; ghi số đo |
| 7 | Gửi lại cùng lượt; kho chỉ đọc; bài đang sửa ở khung khác | — | như nay |
| 8 | Vừa Khôi phục xong, chưa gõ gì, bấm Ctrl+Z (MD-423) | — | chạy đúng Hoàn tác của lượt khôi phục; đã gõ rồi thì chỉ hoàn tác chữ vừa gõ |
| 9 | Ca hai ở Mục tiêu, bằng «Trở lại vùng viết», Esc ở Tìm kiếm, nút lùi, từ Thư viện và Cài đặt (MD-421) | — | bản **đang viết**, đúng con trỏ, gõ được |
| 10 | Mở Chương từ mục lục, trang Truyện, Mở nhanh khi ghim v1 | — | như nay: bản chính, có dải báo (P-F46 ca 12c) |
| 11 | Mở một kết quả tìm ở bản chính | — | như nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/`, `crates/lilikan-core/src/foundation/n4_versions/` và bộ thử; bộ thử chỗ nối ở `m02_wiki/`, `m04_tl/`; `src-tauri/src/` (truyền điểm nối vào hai lệnh); `app/src/app/` (`DocPane.svelte`, `App.svelte`, `StudioPage.svelte`), `app/src/lib/features/versions/`, `app/src/lib/editor/` (ca 8), `app/src/lib/bridge/`, `app/tests/`; tệp sinh. Không migration, không lệnh mới.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Hai commit: lõi (ca 1 đến 7), rồi màn (ca 8 đến 11).
- `ver_set_working` và `ver_create` gọi cùng đường dò chỗ gắn mà `Editor::with_restore` đang dùng, so bản **vừa rời** với bản vừa tới. Không viết phép dò thứ hai.
- Điểm nối lấy từ `anchor_hooks` ở `state.rs`, như khi lưu.
- [P-F99](P-F99-mo-tu-cho-gan-toi-ban-dang-viet.md), [P-F39](P-F39-ket-qua-tim-mo-canh-chuong.md) sửa cùng chỗ mở bài ở `DocPane.svelte`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; chuột, bàn phím.
- **Ngoài miền:** trộn hai phiên bản; chỗ nối ở bản dịch khi đổi phiên bản của bản gốc; tự lấy lại chỗ đã mất từ trước khi có phiếu này.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 9 đỏ trước khi sửa, qua lệnh thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** làm đúng hai chuyện ở Mục tiêu trên Windows.

## Không làm

So sánh hai bản cũ ([P-F48](P-F48-ghi-da-gui-ban-nao-cho-ai.md)).

## Bàn giao

Điền trước khi mở PR.
