# P-K28 · Chương hồi tưởng: «ai biết gì» tính theo lúc chuyện xảy ra (lõi)

- **Tạo lúc** 2027-01-01 07:45 (UTC+07:00)
- **Ảnh hưởng đến** Mệnh đề, bảng ai biết gì.
- **Bản sửa của** Không có. Chủ dự án chốt 1/1 07:20, câu 52 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). MD-331. Cùng luật với Phần 2 của [P-K01](P-K01-du-kien-theo-moc-the-gioi.md). TL sửa 31/12 theo mô phỏng [#1804](https://github.com/nguyenvanhoang0/Lilikan/pull/1804). TL sửa 1/1 theo mô phỏng [#1827](https://github.com/nguyenvanhoang0/Lilikan/pull/1827). TL sửa 2/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1230.md).

- **Làn** D · **Bước** Đợt 6 (sau beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N5), Hợp đồng · **Mô phỏng** #1827 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K01](P-K01-du-kien-theo-moc-the-gioi.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K28`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 1–130 | 1–130 | 515 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/narrative_place.rs` | dòng 1–61 | 1–61 | 274 |
| 3 | `docs/phieu/P-K01-du-kien-theo-moc-the-gioi.md` | dòng 75–118 | 75–118 | 818 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/closings.rs` | dòng 405–480 | 405–480 | 319 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/reader.rs` | dòng 100–130 | 100–130 | 76 |
| 6 | `crates/lilikan-core/src/modules/m06_prop/answers.rs` | dòng 121–166 | 121–166 | 125 |
| 7 | `crates/lilikan-core/src/modules/m06_prop/commands/closings.rs` | dòng 95–141 | 95–141 | 127 |
| 8 | `docs/phat-trien/hop-dong/doc/prop.v1.toml` | dòng 46–61 | 46–61 | 312 |
| 9 | `crates/lilikan-core/src/contracts/calendar.rs` | dòng 20–35 | 20–35 | 81 |

## Mục tiêu

Hạnh biết ông Sáu là cha mình ở Chương 5 (ngày 300). Chương 9 kể lại chuyện ngày 10. Hỏi «ở Chương 9 Hạnh biết chưa»: chưa. Hỏi cho Độc giả: đã biết, vì đã đọc Chương 5. Nay cả hai đều «đã biết».

## Bất biến

1. **Độc giả luôn theo thứ tự kể.** Mọi nhân vật theo lúc chuyện xảy ra, khi đủ giờ.
2. Không trộn hai cách trong một câu trả lời: xét theo **cả mệnh đề**, như P-K01 xét theo cả trường. Riêng hai lượt trùng ngày mà chưa đủ giờ thì thứ tự kể phá hòa giữa hai lượt đó, có dấu (ca 5).
3. Chỉ đổi cách đọc. Ghi lượt, xét vòng, chỗ đóng, «lượt mất cảnh» giữ thứ tự kể như nay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; Chương 10 (ngày 302) | như Mục tiêu; Hạnh đã biết |
| 2 | Chương 9 chưa có giờ; Chương 5 chưa có giờ | cả mệnh đề theo số Chương, có dấu |
| 3 | Hạnh biết **trong** hồi tưởng ở Chương 9 (ngày 10); hỏi Chương 1 (ngày 290), Chương 8 | đã biết ở cả hai: theo giờ cô biết từ ngày 10; Độc giả ở Chương 8: chưa. Nay hỏi Chương đứng trước điểm bắt đầu theo thứ tự kể thì `input.invalid`: chỉ còn giữ lỗi đó khi phần **nhân vật** của mệnh đề so theo thứ tự kể |
| 4 | Lượt ở «Nền» | luôn sớm nhất |
| 5 | Hai lượt cùng ngày, chưa đủ giờ | theo thứ tự kể giữa hai lượt đó, có dấu |
| 6 | Lượt gắn cảnh; lượt gắn cả Chương | giờ của cảnh; giờ đầu của cảnh đầu tiên đã có bản văn và không thuộc hồi tưởng, cách lấy **biên đầu** ở Bất biến 1 của P-K01 (tra tại Chương thì P-K01 lấy cảnh cuối) |
| 7 | Mệnh đề đã đóng ở Chương 20, hỏi Chương 9 hồi tưởng | lượt sau chỗ đóng không tính, như nay; phần còn lại theo giờ |
| 8 | Tắt Thời gian thế giới; Truyện chưa cảnh nào có giờ; cảnh ở dòng thời gian khác | y như nay, không có dấu |
| 9 | Bảng Mệnh đề theo cột Chương | mỗi ô tính theo luật này; hàng Độc giả theo thứ tự kể |
| 10 | 300 mệnh đề, 3.000 Chương | ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` và bộ thử; `crates/lilikan-core/src/contracts/prop.rs`, bản giả, mô tả và schema của `prop.v1`; `src-tauri/src/proposition.rs`, `module_hooks.rs` (nối Lịch); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (chỉ trường mới của lệnh đọc, phiếu cho phép); `app/src/lib/features/propositions/` (chỉ dấu ở ô), `app/src/lib/bridge/`, `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4): đường nối Lịch và cách dùng lại phép so của P-K01. Mô-đun không import mô-đun khác: phép so dùng chung do P-K01 đặt ở `contracts/`.
- Câu trả lời thêm cách đã so (`by_time`, `by_order`, `by_order_no_time`), cùng mã với `moc.v1`, là trường mới, **không bắt buộc**, trên **từng** phần tử của `answers_at` (giữ `v1`; schema cấm trường lạ nên phải khai thêm); hàng Độc giả luôn `by_order`. `prop_table_get` trả cùng trường trên `PropCell`. Tên trường theo tên P-K01 chọn ở `moc.v1`, khác `basis` đã có ở `PropCell`. Mã chỉ khai ở schema, không thêm vào `danh_muc_ma.toml`.
- Tách chỗ cắt do **đóng** mệnh đề (theo thứ tự kể) khỏi chỗ cắt do **nơi hỏi** (nhân vật theo giờ, Độc giả theo thứ tự kể): nay `closings.rs` trộn hai thứ làm mất lượt hồi tưởng.
- Nối Lịch bằng hàm tạo mới như P-K01, cách dựng cũ coi như Lịch tắt. Đọc giờ cảnh theo lô tối đa 500.
- «Cả mệnh đề» gồm chỗ đang hỏi và mọi lượt đang dùng của **nhân vật**; lượt của Độc giả không tính vào việc đủ giờ hay không.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06; một dòng thời gian.
- **Ngoài miền:** nhánh, du hành thời gian; quan hệ theo mốc ở hồi tưởng.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 3, 7 đỏ trước khi sửa. Bộ thử của P-M64, P-M92 đạt, đổi kỳ vọng chỉ ở ca có giờ.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách ghi lượt.

## Bàn giao

Điền trước khi mở PR.
