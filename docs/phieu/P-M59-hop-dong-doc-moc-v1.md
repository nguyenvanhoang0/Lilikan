# P-M59 · Hợp đồng đọc Dữ kiện theo mốc `moc.v1` chạy trên dữ liệu thật

- **Tạo lúc** 2026-12-23 10:00 (UTC+07:00)
- **Ảnh hưởng đến** tìm trạng thái theo mốc TK-07 ([P-T07](P-T07-thiet-ke-canvas-tim-chuyen-sau.md)), màn Wiki × Timeline (9-7).
- **Bản sửa của** Không có. Hàng 9-8 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 23/12 09:24. TL đã viết hợp đồng, schema, bản giả và truy vấn tham chiếu cùng phiếu này.

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M58](P-M58-lich-su-thay-doi-du-kien.md) ([P-M47](P-M47-trang-thai-theo-moc.md) đã gộp); **Mở khóa** 9-7 (Kế hoạch đợt 4)

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M59`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/doc/moc.v1.toml` | toàn tệp | 1–37 | 435 |
| 2 | `docs/phat-trien/hop-dong/kiem_hop_dong.py` | dòng 295–383 | 295–383 | 633 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 22–66 | 22–66 | 145 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 218–258 | 218–258 | 152 |
| 5 | `crates/lilikan-core/src/contracts/fixture.rs` | dòng 1–60 | 1–60 | 183 |

## Mục tiêu

Tìm kiếm hỏi «ai từng làm nghề chài lưới từ Chương 1 tới Chương 5» và nhận Cha Hạnh, đơn vị 1 tới 2, kèm bản ghi làm căn cứ. Hồ sơ chưa đủ dữ kiện nằm riêng ở `unresolved`, không bị bỏ qua lặng lẽ.

## Phạm vi sửa

`crates/lilikan-core/src/contracts/facts.rs` (mới), `contracts/mod.rs`, `contracts/fixture.rs` và bộ thử (ngoại lệ làn TL, phiếu cho phép); `crates/lilikan-core/src/modules/m07_facts/`. Không sửa `docs/phat-trien/hop-dong/`; lệch thì dừng và hỏi TL.

## Hợp đồng

- Trait `FactsProvider<Tx>` với `state_at`, `fact_history`, `states_query` theo `moc.v1.toml`, kiểu theo `moc.v1.schema.json`. `state_at`, `fact_history` gọi thẳng hàm của P-M47, P-M58.
- Đơn vị kể là cặp `chapter_id`, `scene_id`, đúng một ID: sai thì `input.invalid`; ID không có vị trí: `notfound.object`. `from` sau `to`: `input.invalid` (`to_chapter_id` hoặc `to_scene_id`).
- `states_query` tính bằng đúng quy tắc phủ của `state_at`, tại mọi đơn vị trong khoảng; đọc bản ghi một lượt, không gọi lại cơ sở dữ liệu theo từng đơn vị.
- `wiki.time` hoặc `tl.lin` tắt: `contract.provider_off` (không phải `module.off`).

## Miền hỗ trợ

MHT-01, MHT-02, MHT-05. 500 hồ sơ, 5.000 bản ghi của một thuộc tính, 3.000 đơn vị kể.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Trait, bản giả, bên cung cấp; Bàn giao

## Nghiệm thu

- [ ] Mọi ca của `gia/moc.v1.json` trên kho dựng từ dữ liệu mẫu, kết quả trùng và đạt schema.
- [ ] Dãy của P-M47 (sáu đơn vị). Cha: chài lưới `[Ch.1, cảnh 2.2)`, buôn ghe từ cảnh 2.2. Mẹ: chài lưới từ Ch.3. Ông: đầu `unknown` tới Ch.3. Kết quả:

| Hỏi, từ Ch.1 tới Ch.5 | hits | unresolved |
|---|---|---|
| `sometime`, mọi giá trị | Cha chài lưới 1–2, Cha buôn ghe 3–6, Mẹ chài lưới 4–6 | Ông |
| `sometime`, chài lưới | Cha 1–2, Mẹ 4–6 | Ông |
| `changed`, mọi giá trị | Cha buôn ghe 3, Mẹ chài lưới 4 | Ông |
| `throughout`, từ Ch.3 | Cha buôn ghe 4–6, Mẹ chài lưới 4–6 | — |

- [ ] Đơn vị Cần đối chiếu không thành hit, hồ sơ nằm ở `unresolved`.
- [ ] Hồ sơ Lưu trữ không có trong `states_query`, vẫn đọc được bằng `fact_history`.
- [ ] Đo ở cỡ của Miền hỗ trợ, ghi thời gian vào Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nối vào trang Tìm kiếm; thời gian thế giới, nhiều dòng; quan hệ theo mốc (9-5); ai biết, tiết lộ.

## Bàn giao
