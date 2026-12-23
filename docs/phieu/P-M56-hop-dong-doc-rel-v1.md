# P-M56 · Hợp đồng đọc Quan hệ `rel.v1` chạy trên dữ liệu thật

- **Tạo lúc** 2026-12-23 10:00 (UTC+07:00)
- **Ảnh hưởng đến** M7 quan hệ theo mốc (9-5), tìm theo quan hệ ([P-T07](P-T07-thiet-ke-canvas-tim-chuyen-sau.md)), tab Quan hệ của hồ sơ.
- **Bản sửa của** Không có. Hàng 8A-5 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 23/12 09:24. TL đã viết hợp đồng, schema, bản giả và truy vấn tham chiếu cùng phiếu này.

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M42](P-M42-quan-he-truc-tiep.md) đã gộp); **Mở khóa** 9-5 (Kế hoạch đợt 4)

## Mục lục đọc

**6 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M56`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/doc/rel.v1.toml` | toàn tệp | 1–32 | 314 |
| 2 | `docs/phat-trien/hop-dong/kiem_hop_dong.py` | dòng 244–293 | 244–293 | 358 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/data.rs` | dòng 21–94 | 21–94 | 263 |
| 4 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 152–194 | 152–194 | 263 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/tests/wiki_reader.rs` | dòng 80–150 | 80–150 | 201 |
| 6 | `crates/lilikan-core/src/contracts/fixture.rs` | dòng 1–60 | 1–60 | 183 |

## Mục tiêu

M7 và Tìm kiếm đọc được quan hệ của Hạnh qua `rel.v1` mà không chạm bảng `rel_`. Trên dữ liệu mẫu, kết quả trùng từng ca của `gia/rel.v1.json`.

## Phạm vi sửa

`crates/lilikan-core/src/contracts/rel.rs` (mới), `contracts/mod.rs`, `contracts/fixture.rs` và bộ thử của chúng (ngoại lệ làn TL, phiếu cho phép); `crates/lilikan-core/src/modules/m03_rel/` (bên cung cấp, bộ thử). Không sửa `docs/phat-trien/hop-dong/`; thấy hợp đồng lệch dữ liệu thật thì dừng và hỏi TL.

## Hợp đồng

- Trait `RelationProvider<Tx>` với ba phương thức của `rel.v1.toml`, kiểu theo `rel.v1.schema.json`, chạy trong giao dịch của bên gọi. Khuôn: `contracts/wiki.rs` và `wiki_reader.rs`.
- Cùng một tập với `list_relations`: hai bên dùng chung một câu truy vấn, không chép điều kiện lọc.
- `ids` ngoài 1–500: `input.invalid` (`ids`); ID trùng trả một lần. Nhánh không có: `notfound.object`.
- `wiki.prof` hoặc `wiki.rel` tắt ở Truyện: `contract.provider_off`.
- Bản giả `FixtureProvider` nhận thêm `rel.v1`.

## Miền hỗ trợ

MHT-01, MHT-02, MHT-05. Hồ sơ tới 500 quan hệ.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Trait, bản giả, bên cung cấp; Bàn giao

## Nghiệm thu

- [ ] Mọi ca của `gia/rel.v1.json` chạy trên kho dựng từ dữ liệu mẫu, kết quả trùng và đạt schema.
- [ ] Hồ sơ đã gộp: gọi bằng ID cũ ra cùng kết quả với ID mới.
- [ ] Loại không hướng: `direction` là `both` ở cả hai hồ sơ. Loại có tên nghịch: chiều vào ghi tên nghịch.
- [ ] Quan hệ có một đầu đang Lưu trữ: không có ở `relations_of`, còn ở `relation_get`. Quan hệ đang Lưu trữ: `relation_get` trả `archived`.
- [ ] Đủ năm chế độ biên của khoảng, gồm phút thế giới có phần lẻ.
- [ ] Quan hệ không đặt `important`: theo loại; đặt `0` khi loại là `1`: `false`.
- [ ] Tắt `wiki.rel`, rồi tắt `wiki.prof`: `contract.provider_off` ở cả ba phương thức.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Sự kiện đổi quan hệ (thêm khi có bên đọc lưu kết quả); ghi quan hệ; lệnh Tauri.

## Bàn giao
