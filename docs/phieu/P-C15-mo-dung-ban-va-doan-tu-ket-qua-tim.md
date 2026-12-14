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

- [ ] Kế hoạch (ca, mã `trang_thai`) — đã lập ca, chờ TL chốt mã.
- [ ] `resolve_search_target`, ca khớp và đã đổi
- [ ] Ca xóa mềm, bản cũ đã dọn, offset UTF-16
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] Mọi truy vấn mẫu của P-D04 có đích mở đúng chữ
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Lệnh Tauri và điều hướng (P-B27, P-B29); tìm mới (P-C12); sửa hợp đồng đọc của mô-đun.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 4/4 mục phiếu + 1/1 mục `ma-rust`. Tra quy tắc tài liệu, khung Bàn giao và mẫu PR để nộp kế hoạch. Đối chiếu bốn tệp TOML, API đọc N3/N4, `crate::contracts`, mẫu P-D04 và quyết định TL #161, #225 để xác định ca và điểm cần chốt.
- **Đã xong** Kế hoạch ca. Đích mở lấy từ một ảnh chụp kho nghiệp vụ. Mở mốc cũ 41 còn giữ thì trỏ đúng chữ ở mốc 41. Mở bản chính 42 thì chỉ dời vị trí nếu còn cùng chữ. Mất chữ thì về đầu Doc.
- **Ca dự kiến**
  1. Nạp hai JSON P-D04. Mỗi kết quả dương phải mở đúng Doc, mốc, đoạn và chữ; ca rỗng giữ 0 đích. Giữ hit TM-46 qua lần lưu TM-48; N5 hiện chỉ nhận tip bản chính nên không mở được mốc 41 qua đường tìm hiện tại.
  2. Sau khi chụp hit, dời Doc rồi thay bản chính. Kiểm `da_doi` khi chữ dời từ offset 5 sang 8 và khi mất chữ thì về đầu Doc. N5 hiện loại hit cũ, không trả vị trí.
  3. Chụp hit rồi xóa mềm Doc. Ca riêng giữ Doc hoạt động và dọn đúng mốc đã chụp. Kết quả phải phân biệt `bi_xoa` và `ban_cu_da_don`; N5 hiện không trả hai lý do.
  4. Kiểm biên UTF-16 trên chữ gốc với TM-10/11 (NFD) và TM-14 (`👩‍💻X`, `X` ở 5). Offset UTF-16 của chính phép tìm đã đúng trên mã cũ và là ca hồi quy.
- **Kiểm** Cổng `bat-dau` đạt trên `main`. `quick_check.py` đạt hai mục kiểm tài liệu. Ca trên là kế hoạch, chưa chạy ca đỏ hay bộ đầy đủ.
- **Còn mở** P-C15 giữ `dang_lam`, dừng ở kế hoạch theo mục Hợp đồng. P-B27 và P-B29 còn chờ.
- **Tiêu hao** Một phiên. Phiên này không có số đo hạn mức 5 giờ hay đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

- **Cần chốt** TL bổ sung mã `khop`, `da_doi`, `bi_xoa`, `ban_cu_da_don` vào danh mục bằng PR riêng.
- TL chỉ hợp đồng đọc mốc Doc được phép dùng. `crate::contracts` hiện chỉ có Wiki, Timeline và Lịch. Khi cả mốc cũ lẫn bản chính còn đọc được, đầu vào nào xác định bản cần mở và vùng chữ cần dò lại (ngữ cảnh, chế độ mở, chữ khớp hoặc cuối vùng)?
