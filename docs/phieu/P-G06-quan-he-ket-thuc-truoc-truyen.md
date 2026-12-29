# P-G06 · Quan hệ đã kết thúc trước khi truyện bắt đầu (lõi)

- **Tạo lúc** 2026-12-30 00:55 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, sao lưu và nhập gói.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 0:20](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0020-quan-he.md), MD-49. Theo khuôn «Nền» của [P-K03](P-K03-menh-de-bat-dau-o-nen.md).

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Schema, Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M84](P-M84-codec-goi-quan-he.md), [P-G05](P-G05-quan-he-gia-dinh-theo-moc.md); **Mở khóa** [P-E38](P-E38-noi-man-quan-he.md)

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G06`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql` | dòng 55–80 | 55–80 | 161 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 112–146 | 112–146 | 125 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/graph.rs` | dòng 84–110 | 84–110 | 98 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 30–110 | 30–110 | 247 |
| 5 | `docs/phieu/P-K03-menh-de-bat-dau-o-nen.md` | dòng 24–75 | 24–75 | 918 |

## Mục tiêu

Vợ trước của Sơn mất mười năm trước Chương 1. Tác giả ghi quan hệ vợ chồng đó là «Trước truyện»: hồ sơ Sơn hiện «vợ (đã kết thúc trước truyện)», vợ sau ghi được, và Hạnh không có hai «thím». Nay «Chưa rõ» vẫn tính là vợ hiện tại, «Luôn có» thì chặn vợ sau.

## Bất biến

1. Quan hệ «Trước truyện» không có hiệu lực ở mọi Chương, mọi cảnh.
2. Không tính vào tối đa của loại, không tính là đang cùng tồn tại; vẫn tính khi xét vòng.
3. Kho và gói cũ đọc như trước, không khoảng nào đổi nghĩa.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, kể cả khi Truyện chưa có Chương nào | như Mục tiêu |
| 2 | Vợ chồng «Trước truyện», hỏi gia đình và xưng hô, có mốc và không mốc | `former`, không suy tiếp qua cạnh đó |
| 3 | Cha nuôi «Trước truyện» | hiện ở danh sách, không ở cây tại mốc nào |
| 4 | Vừa «Trước truyện» vừa có Chương hay cảnh ở cùng khoảng; hai khoảng của một quan hệ, một «Trước truyện», một từ Chương 40 | `input.invalid`; hợp lệ, chỉ có hiệu lực từ Chương 40 |
| 5 | Đổi «Chưa rõ» thành «Trước truyện» rồi đổi lại; `seen` lệch | theo luật của `replace_spans`; `conflict.stale` ở lệnh |
| 6 | Sao lưu, phục hồi, nhập gói vào kho có và không có quan hệ đó; gói cũ | giữ nguyên; gói cũ đọc được |
| 7 | Dữ kiện theo mốc (M7) hỏi quan hệ ở Chương 1 | không có hiệu lực, không báo «quá số lượng» |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` và bộ thử, gồm codec của P-M84; `crates/lilikan-core/src/contracts/rel.rs` và JSON Schema tương ứng (một trường, phiếu cho phép); `docs/phat-trien/sqlite/workspace/m03_rel/` (một migration mới, số kế tiếp); `crates/lilikan-core/src/modules/m07_facts/relations.rs` nếu phép xét khoảng nằm ở đó; đặc tả 30/11 §4.3 (một câu).

## Hợp đồng

- Trong kho: thêm cột cờ `before_story` ở `rel_spans`, mặc định 0. Khi bằng 1 thì hai đầu là `unknown` và không có Chương, cảnh hay giờ. Không đổi `CHECK` của `start_mode`, `end_mode`, nên không dựng lại bảng.
- Trong mã: một dạng riêng của khoảng, không phải cặp «Chưa rõ, Chưa rõ» kèm cờ dễ quên.
- `rel.v1` trả `before_story`; bên đọc cũ không gặp trường này thì vẫn chạy.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** năm cụ thể trước truyện (chờ Lịch); quan hệ kết thúc rồi nối lại trước truyện.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 4 đỏ trước khi sửa.
- [ ] Bộ thử của P-M42, P-M71, P-M84, P-G05 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Ô chọn trên màn ([P-E38](P-E38-noi-man-quan-he.md)).

## Bàn giao

Điền trước khi mở PR.
