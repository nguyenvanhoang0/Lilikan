# P-A37 · Dấu nguồn và tham chiếu Dùng chung đi qua sao lưu và phục hồi

- **Tạo lúc** 2026-12-18 11:10 (UTC+07:00)
- **Ảnh hưởng đến** gói phạm vi của N1 (sao lưu, nhập, dựng lại), [P-A34](P-A34-dung-chung-va-ban-sao-co-nguon.md), [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md).
- **Bản sửa của** Không có. Tách từ Chặn B2 của PR #354 (P-A34) theo quyết định TL 18/12. Sửa 18/12 (TL) theo lượt kiểm 13:30 và 14:30 đã đối chiếu với main `d273c9e`.

- **Làn** A · **Bước** Đợt 3 (3a) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** [P-A34](P-A34-dung-chung-va-ban-sao-co-nguon.md); **Mở khóa** luồng Dùng chung của [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md) (cùng P-M32)

## Mục lục đọc

**3 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A37`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 644–661 | 725 |
| 2 | `docs/phat-trien/sqlite/so_chu_so_huu.toml` | dòng 462–465 | 462–465 | 10 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 100–130 | 100–130 | 105 |

## Mục tiêu

Bản sao Y (Doc của Truyện B, chép từ X của Thư viện) giữ dấu nguồn sau một vòng sao lưu Truyện B rồi phục hồi: đọc lại thấy `provenance` loại `copy`, cùng ID và loại nguồn của X, kể cả khi X không nằm trong gói. Hiện gói bỏ qua bảng `provenance` (chủ `n1`, `dong_goi = "pham_vi"`) nên phục hồi đọc được 0 dấu.

## Bất biến

1. Dấu nguồn của mọi đối tượng trong gói đi cùng gói phạm vi; ID, loại nguồn, `operation_id` giữ nguyên, kể cả giá trị `NULL` hợp lệ theo DDL.
2. Nguồn nằm ngoài gói không bắt buộc có mặt: dấu vẫn ghi, không bị coi là phụ thuộc thiếu.
3. Tham chiếu `scope_shared_refs` của phạm vi đi cùng gói theo đường đã có trên main: `package/snapshot.rs` đóng gói bảng (dòng 394) và luôn kéo đối tượng được tham chiếu vào gói (dòng 126), `import/records.rs` nạp lại (dòng 71). Phiếu giữ đường này và thêm bộ thử vòng sao lưu–phục hồi. Chỉ khi gói cũ thiếu X hoặc X là `purged_stub`, và kho đích cũng không có X: xem trước liệt kê X thiếu; phục hồi vẫn nhập Truyện, không ghi tham chiếu treo, và tạo một việc Cần xử lý `shared_ref_missing` cho mỗi X (TL 18/12). Thiếu dữ liệu trong chính phạm vi gói vẫn từ chối theo 17 §7.4.
4. Gói cũ không có bản ghi dấu nguồn vẫn đọc được; kết quả có 0 dấu.

## Bảng ca

| # | Gói | Được |
|---|---|---|
| 1 | Truyện B có Y (copy từ X ở Thư viện, X ngoài gói) | phục hồi: Y có dấu `copy` đúng ID, loại nguồn |
| 2 | Dấu nguồn có `operation_id` và dữ liệu nguồn `NULL` | đi qua gói giữ nguyên `NULL` |
| 3 | Truyện B tham chiếu X của Thư viện, phục hồi vào kho có X | tham chiếu giữ nguyên |
| 4 | Gói cũ hoặc X là `purged_stub` nên gói không có X; kho đích không có X | xem trước nêu X thiếu; phục hồi Truyện B đủ, không có hàng `scope_shared_refs` tới X, một việc `shared_ref_missing` |
| 5 | Gói v2 cũ không có dấu nguồn | đọc được, 0 dấu |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/package/`, `import/`, `rebuild/` phần đọc ghi gói và bộ thử.

## Hợp đồng

Không đổi lệnh. Định dạng gói giữ `format_version = 2`; bản ghi mới thêm vào phần lõi của gói theo 17 §7.2.

## Điểm nối

- `P-A34` (#354, `10e6e15`) → `foundation/n2_library/shared_refs.rs` (`add_shared_ref`, `remove_shared_ref`, `list_shared_refs`, `list_using_scopes`), `foundation/n1_vault/provenance.rs` (`record_provenance`, `list_provenance`); gói đã chọn đối tượng được tham chiếu ở `n1_vault/package/snapshot.rs`, nạp lại ở `n2_library/rebuild_rows.rs`, `n1_vault/import/records.rs`.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [ ] Kế hoạch (phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Ghi và nạp dấu nguồn, tham chiếu Dùng chung
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Năm ca của Bảng ca đạt; ca 3 là ca hồi quy (đường đã có), các ca khác đỏ trước khi sửa.
- [ ] Ca B2 của PR #354 (Hà) chạy lại qua sao lưu và phục hồi thật: đạt.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Codec Ý tưởng (P-M32); giao diện.

## Bàn giao
