# P-C15 · Mở đúng bản và đoạn từ kết quả tìm

- **Làn** C · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Thường · **Trạng thái** dang_lam · **Nhận** Nam349256
- **Cần có trước** [P-C12](P-C12-tim-co-dau-khong-dau-dung-unicode.md), [P-D04](P-D04-bo-truy-van-tim-mau.md); **Mở khóa** P-B27, P-B29

## Mục lục đọc

**4 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C15`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.2. Kho chỉ mục tách khỏi kho nghiệp vụ | 329–349 | 810 |
| 2 | `docs/phieu/P-C12-tim-co-dau-khong-dau-dung-unicode.md` | Bất biến | 25–33 | 336 |
| 3 | `docs/phieu/P-D04-bo-truy-van-tim-mau.md` | Nội dung cần làm | 21–28 | 154 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | toàn tệp | 1–313 | 1.235 |

## Mục tiêu

Từ một kết quả tìm (Doc, bản, đoạn, offset), lõi trả đúng **đích mở**: bản chính hoặc bản cũ (có kèm `rev`), đoạn và vị trí trong bản đó, hoặc một lý do cụ thể khi đích không còn (Doc đã xóa mềm, bản đã bị dọn, đoạn đã đổi). Kiểm bằng truy vấn mẫu của P-D04: đích mở của mỗi kết quả trỏ đúng chữ khớp.

## Nội dung cần làm

1. Hàm lõi `resolve_search_target` trong `n5_search/` nhận `{doc_id, rev, doan, offset_utf16}` từ kết quả, đọc bản đó từ kho nghiệp vụ (qua hợp đồng đọc của mô-đun chủ), trả `{doc_id, rev, vi_tri, trang_thai}` với `trang_thai` ∈ {`khop`, `da_doi`, `bi_xoa`, `ban_cu_da_don`} (mã từ danh mục nếu đã có; chưa có thì ghi Cần chốt).
2. Khi bản đã bị thay (đoạn trong bản chính không còn chữ khớp): trả `da_doi` kèm vị trí gần nhất theo `doan` nếu còn cùng chữ, nếu không trả đầu Doc.
3. Ca với offset UTF-16 đúng khi đoạn chứa cặp thay thế và ZWJ.
4. Bộ thử dùng `kho_mau.json` và `truy_van_mau.json` của P-D04.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` (tệp mới) và bộ thử. Không chạm `src-tauri/`, `app/`, migration, hợp đồng đọc của mô-đun khác (chỉ dùng `crate::contracts` đã có).

## Hợp đồng

Không đổi lệnh. Nếu cần mã `trang_thai` mới ở danh mục: ghi **Cần chốt** trong Bàn giao và dừng ở bước kế hoạch, TL sửa `danh_muc_ma.toml` bằng PR riêng.

## Dữ liệu

Không migration; chỉ đọc.

## Miền hỗ trợ

- Trong miền: Doc có bản chính và bản cũ; đoạn tiếng Việt NFC, NFD; Doc đã dời hoặc xóa mềm.
- **Ngoài miền:** mở bản cũ đã bị dọn theo giữ lịch sử (chỉ báo `ban_cu_da_don`); giao diện cuộn và đánh dấu (P-B27).

## Tiến độ

- [ ] Kế hoạch (ca, mã `trang_thai`)
- [ ] `resolve_search_target`, ca khớp và đã đổi
- [ ] Ca xóa mềm, bản cũ đã dọn, offset UTF-16
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] Mọi truy vấn mẫu của P-D04 có đích mở đúng chữ
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Lệnh Tauri và điều hướng (P-B27, P-B29); tìm mới (P-C12); sửa hợp đồng đọc của mô-đun.

## Bàn giao

(Người làm điền khi xong)
