# P-C13 · Khôi phục và dựng lại chỉ mục

- **Làn** C · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N7) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** [P-C11](P-C11-cap-nhat-fts5-sau-khi-ghi.md) (bộ chạy nền và sổ bộ chiếu), [P-A21](P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md); **Mở khóa** P-B24 (lệnh `search_index_rebuild`), P-B29

## Mục lục đọc

**5 mục · khoảng 3.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C13`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.2. Kho chỉ mục tách khỏi kho nghiệp vụ | 329–349 | 810 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 602–619 | 725 |
| 3 | `docs/phieu/P-C11-cap-nhat-fts5-sau-khi-ghi.md` | Bất biến | 25–37 | 490 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/index.rs` | toàn tệp | 1–301 | 1.031 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/jobs.rs` | toàn tệp | 1–256 | 813 |

Ngoài bảng: Bàn giao của P-C11 và P-A21 sau khi gộp; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` dòng `search_index_rebuild`.

## Mục tiêu

Chỉ mục `index.sqlite3` hỏng, thiếu hoặc sai ID kho thì dựng lại hoàn toàn từ `workspace.sqlite3` trong nền, có tiến độ, hủy được và chạy lại được; sau khi kho được dựng lại hoặc khôi phục từ gói (P-A17), chỉ mục được lập lại. Tìm kiếm báo "đang cập nhật" suốt lúc dựng và chỉ nhận kết quả sau khi dựng xong. Kiểm bằng: xóa tệp `index.sqlite3`, mở kho, chạy dựng lại → tìm lại thấy mọi Doc.

## Bất biến

1. **Dựng lại từ nguồn nghiệp vụ duy nhất.** Chỉ mục không phải nguồn sự thật; dựng từ `workspace.sqlite3` và byte nội dung, không đọc chỉ mục cũ. Ví dụ: `index.sqlite3` hỏng giữa chừng → xóa và dựng lại, kết quả tìm giống kho dựng từ đầu.
2. **Công bố nguyên tử theo thế hệ.** Dựng ở tệp tạm cạnh `index.sqlite3`, công bố bằng đổi tên khi xong và ghi dấu nguồn cùng thế hệ; kết quả cũ chỉ bị thay khi thế hệ mới đủ. Ví dụ: ngắt giữa lúc dựng → vẫn dùng `index.sqlite3` cũ (hoặc "đang cập nhật" nếu nó vốn hỏng); không có chỉ mục nửa vời.
3. **Việc nền chạy lại.** Có `job_id`; ngắt hay hủy ở biên lô, chạy lại tiếp được hoặc từ đầu mà kết quả như nhau (`op.cancelled` khi hủy). Ví dụ: hủy sau 100 Doc trong 250 → chạy lại ra đủ 250.
4. **Sau dựng, bên nhận bắt kịp.** Con trỏ `search` đặt ở đầu sự kiện tại mốc đọc lúc dựng; sự kiện đến trong lúc dựng được xử lý sau. Ví dụ: mốc đọc 41, trong lúc dựng commit 42 → sau dựng bộ chạy nền xử lý 42, tìm thấy chữ của 42.
5. **Quyền và phạm vi không đổi.** Dựng lại giữ cách ẩn nguồn của mô-đun tắt (đã có), kết quả chỉ ở bản chính hoặc đích được chỉ định. Ví dụ: Wiki tắt → dòng vẫn có trong chỉ mục, không hiện ở kết quả.
6. **Lỗi hệ tệp giữ nguyên chỉ mục cũ.** Đầy ổ hoặc khóa khi dựng (P-A21) → báo lỗi theo ánh xạ của P-A21, `index.sqlite3` cũ không đổi. Ví dụ: ổ đầy ở byte 400 của tệp tạm → tệp tạm bị dọn, chỉ mục cũ nguyên.

## Bảng ca

| # | Tình huống | Kết quả bắt buộc |
|---|---|---|
| 1 | Xóa `index.sqlite3`, mở kho, dựng lại | Tìm thấy mọi Doc; thế hệ mới |
| 2 | Index mang ID kho khác | Dựng lại; không dùng kết quả cũ |
| 3 | `analyzer_version` cũ | Dựng lại bằng quy tắc mới |
| 4 | Ngắt giữa lúc dựng | Chỉ mục cũ còn dùng được (hoặc báo đang cập nhật nếu cũ hỏng); không nửa vời |
| 5 | Hủy sau 100 trong 250 Doc | `op.cancelled`; chạy lại ra đủ 250 |
| 6 | Commit mốc 42 trong lúc dựng ở mốc 41 | Sau dựng, 42 được xử lý; tìm thấy chữ của 42 |
| 7 | Wiki tắt, có hồ sơ | Dòng có trong chỉ mục; ẩn khỏi kết quả |
| 8 | Đầy ổ khi ghi tệp tạm (**P-A21**) | Lỗi theo P-A21; chỉ mục cũ nguyên; tệp tạm dọn |
| 9 | Khóa chia sẻ ở bước đổi tên công bố, hết thử lại (**P-A21**) | Lỗi; chỉ mục cũ nguyên |
| 10 | Kho vừa dựng lại từ gói (P-A17) | Lập chỉ mục tự chạy; `updating` đúng |
| 11 | Hai lệnh dựng lại gửi liên tiếp | Một lượt chạy; lượt hai nhận lại `job_id` đang chạy |
| 12 | `search_query` trong lúc dựng | Báo đang cập nhật; kết quả chỉ từ chỉ mục đã công bố |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` (tệp mới cho dựng lại theo lệnh; dùng lại hàm dựng có sẵn ở `index.rs`) và bộ thử. Không chạm `n1_vault/` (dùng `jobs.rs` có sẵn), `src-tauri/`, `app/`, migration.

## Hợp đồng

Không đổi: lệnh `search_index_rebuild` (trả `job_id`) đã có; lỗi `op.cancelled`, `io.disk_full`, `io.permission` đã có.

## Dữ liệu

Không migration. Ghi `index.sqlite3` qua tệp tạm; ghi `op_jobs`.

## Miền hỗ trợ

- Trong miền: kho cỡ tiểu thuyết (N7: đo hiệu năng ở đợt 5, không tự đặt số); chỉ mục trên ổ cục bộ.
- **Ngoài miền:** kho rất lớn và đo thời gian dựng (đợt 5); chỉ mục trong thư mục đồng bộ (MHT-09); tắt tìm theo phạm vi.

## Tiến độ

- [ ] Kế hoạch (phiếu Cơ chế, phien-code.md §2)
- [ ] Dựng lại ở tệp tạm, công bố theo thế hệ (ca 1–4)
- [ ] Việc nền: hủy, chạy lại, một lượt (ca 5, 11)
- [ ] Bắt kịp, ẩn nguồn, lỗi hệ tệp (ca 6–9, 12)
- [ ] Lập chỉ mục sau dựng kho (ca 10); ghi Bàn giao

## Nghiệm thu

- [ ] 12 ca có bộ thử, đỏ trước khi sửa
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Lệnh Tauri (P-B24); tìm mới (P-C12); dựng kho (P-A17); bộ chạy nền sau ghi (P-C11).

## Bàn giao

(Người làm điền khi xong)
