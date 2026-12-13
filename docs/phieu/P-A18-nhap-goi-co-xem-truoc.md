# P-A18 · Nhập gói có xem trước, nhập lặp không nhân đôi

- **Làn** A · **Bước** Đợt 2 (2c) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N9) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A15](P-A15-chup-bo-tep-va-hop-dong-bo-tep.md), [P-A17](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md), [P-A21](P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md), [P-A22](P-A22-moc-commit-seq-ben-cua-workspace.md) (mốc `commit_seq` đọc ở ca 20), [P-A23](P-A23-anh-xa-loi-tep-va-thu-lai-khoa-chia-se.md); **Mở khóa** P-B24

## Mục lục đọc

**7 mục · khoảng 7.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A18`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 602–619 | 725 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.2. Định dạng gói theo lô | 542–587 | 609 |
| 3 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | N1 · Nhiều bản sao dữ liệu | 624–667 | 2.398 |
| 4 | `docs/phieu/P-A15-chup-bo-tep-va-hop-dong-bo-tep.md` | Bất biến | 26–39 | 563 |
| 5 | `docs/phieu/P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md` | Bất biến | 26–36 | 369 |
| 6 | `docs/phieu/P-T01-pr-tep-dung-chung-cho-chuoi-sao-luu-tim-xuat.md` | Bàn giao › khối Quyết định 11/12 (TL, chủ dự án đồng ý) | 87–94 | 180 |
| 7 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–42 | 2.293 |

Ngoài bảng: sau khi các phiếu phụ thuộc gộp, đọc Bàn giao của P-A15, P-A17, P-A21; `docs/phat-trien/sqlite/danh_muc_ma.toml` `[n1.package]` (`import_decision`, `import_source`); `docs/phat-trien/sqlite/workspace/nen/` bảng `import_receipts`.

## Mục tiêu

Nhập một gói định dạng phiên bản 2 vào **kho đã có**: bước 1 kiểm và xem trước (chưa ghi), bước 2 dựng vùng tạm, bước 3 xử lý trùng theo quyết định của tác giả (`reuse`, `keep_local`, `take_incoming`, `copy`), bước 4 thử lại an toàn bằng biên nhận, bước 5 báo cho chỉ mục và bộ chiếu. Nhập lại gói giống hệt không nhân đôi. Kiểm bằng: nhập cùng gói hai lần ở chế độ cập nhật → lần hai báo "không có gì mới", số bản ghi không đổi.

## Bất biến

1. **Xem trước không ghi.** Bước 1 chỉ đọc gói và kho; không chạm bảng nghiệp vụ. Ví dụ: xem trước gói 3 Chương → `vault_import_preview` trả phạm vi, mốc, đích thiếu, mục trùng; `workspace.sqlite3` giữ nguyên byte.
2. **Cùng ID, cùng dữ liệu thì dùng lại (`reuse`).** Ví dụ: Chương `c1` có hash nội dung bằng bản đang có → không tạo revision mới.
3. **Cùng ID, khác dữ liệu cần quyết định.** Chọn một trong `keep_local`, `take_incoming`, `copy`; chưa có quyết định thì không nhập mục đó. `take_incoming` tạo revision mới trên chuỗi hiện có (không ghi đè); `copy` đổi ID ở đúng phạm vi và ánh xạ đích nội bộ. Ví dụ: `c1` khác nội dung, `copy` → `c1'` mới, liên kết nội bộ tới `c1` trong gói trỏ `c1'`.
4. **Cùng ID revision, khác payload là xung đột định danh.** Không tự nhập, không cho `reuse`; báo ở bước xem trước. Ví dụ: `rev_77` có `content_key` khác → đánh dấu xung đột định danh; chọn `copy` hoặc bỏ mục.
5. **Biên nhận cùng giao dịch.** Mỗi mục nhập ghi `import_receipts` trong cùng giao dịch ghi dữ liệu; thử lại cùng `job_id`, cùng dấu nhận diện gói và cùng quyết định dùng lại ánh xạ. Ví dụ: ngắt sau khi nhập 2 trong 5 mục → chạy lại bỏ qua 2 mục có biên nhận, nhập 3 mục còn lại.
6. **Giữ nguồn đến khi kho đích kiểm xong.** Vùng tạm và gói nguồn chỉ dọn sau khi kho đích kiểm lại mốc và khóa ngoại. Ví dụ: ngắt sau commit, trước dọn → chạy lại đối soát rồi dọn.
7. **Không ghi vượt quyền chủ ghi.** Dữ liệu mô-đun vào qua codec và ca dùng của chủ bảng (một chủ ghi); mô-đun đang tắt vẫn tiếp nhận dữ liệu. Ví dụ: gói có hồ sơ Wiki khi Wiki tắt → hồ sơ vào kho, ẩn khỏi giao diện.
8. **Gói không đọc được thì không ghi gì.** `io.unreadable` (hash sai, thiếu ảnh), `vault.format_newer` (phiên bản chưa hiểu), `io.legacy_encoding` (nội dung gói mang bảng mã cũ TCVN3, VNI-Windows). Ví dụ: gói thiếu 1 ảnh bắt buộc → không dòng nào thay đổi.
9. **Giới hạn giải nén.** Gói vượt giới hạn tổng byte, số tệp hay tỷ lệ nén thì dừng ở bước 1, báo `io.unreadable` với `detail.reason = "limit"`; con số lấy từ `[goi] giai_nen_*` (8 GiB, 100.000 tệp, 20:1; MHT-13).
10. **Đường dẫn tương đối an toàn.** Tên tệp trong gói không thoát ra ngoài vùng tạm (`..`, tuyệt đối, tên thiết bị Windows). Ví dụ: `assets/../../x` → từ chối ở bước 1.

## Bảng ca

| # | Thao tác | Biên / sự kiện | Kết quả bắt buộc |
|---|---|---|---|
| 1 | Xem trước gói sạch vào kho trống | không ngắt | Bản xem trước đúng; kho không đổi |
| 2 | Nhập gói sạch vào kho trống, mọi mục mới | không ngắt | Dữ liệu vào; biên nhận từng mục; chỉ mục được báo |
| 3 | Nhập lại cùng gói, cùng quyết định | không ngắt | `reuse` toàn bộ; không bản ghi mới |
| 4 | Cùng ID khác nội dung, `keep_local` | không ngắt | Giữ bản đang có; ghi biên nhận bỏ qua |
| 5 | Như 4, `take_incoming` | không ngắt | Revision mới trên chuỗi hiện có |
| 6 | Như 4, `copy` | không ngắt | ID mới, đích nội bộ ánh xạ đúng |
| 7 | Cùng ID revision khác payload | không ngắt | Báo xung đột định danh ở xem trước; không nhập mục đó |
| 8 | Ngắt sau 2 trong 5 mục | giữa nhập | Chạy lại nhập 3 mục còn lại; không trùng |
| 9 | Ngắt sau commit, trước dọn vùng tạm | cuối | Chạy lại đối soát, dọn; kho đúng |
| 10 | Gói thiếu 1 ảnh | không ngắt | `io.unreadable`; kho nguyên |
| 11 | Gói `format_version` 3 | không ngắt | `vault.format_newer`; kho nguyên |
| 12 | Gói có codec lạ cho một mô-đun | không ngắt | Nhập phần hiểu được theo lựa chọn; giữ nguồn codec lạ; báo phạm vi nhập |
| 13 | Gói có đường dẫn thoát vùng tạm | không ngắt | Từ chối ở bước 1 |
| 14 | Gói vượt giới hạn giải nén | không ngắt | Dừng ở bước 1 |
| 15 | Nội dung gói mang TCVN3 hoặc VNI-Windows | không ngắt | `io.legacy_encoding`; không ghi |
| 16 | Hủy giữa lúc nhập | biên lô | `op.cancelled`; các mục đã có biên nhận giữ nguyên; chạy lại tiếp |
| 17 | Đầy ổ hoặc khóa khi dựng vùng tạm (**P-A21**) | giữa dựng | Đầy: `io.disk_full`; khóa hết ngân sách: `op.timeout` (`share_violation`) theo P-A23; kho nguyên |
| 18 | Mô-đun Wiki tắt, gói có hồ sơ Wiki | không ngắt | Hồ sơ vào kho; ẩn giao diện; chỉ mục báo |
| 19 | Gói có Truyện dùng Wiki Dùng chung đã có ở kho | không ngắt | Xem trước nêu các truyện đang dùng; quyết định theo từng mục |
| 20 | Nhập gói thành công vào kho đang có (mốc 41), rồi nhập lại đúng gói đó | không ngắt | Lượt đầu: `workspace_commit_seq` tăng đúng k lần, k là số giao dịch ghi dữ liệu của lượt (bộ thử đếm); lượt lặp không đổi dữ liệu: mốc giữ nguyên. Ca nghiệm thu chuyển từ P-A22 (chỉ luồng N9 thật chứng minh được) |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (mô-đun mới: kiểm gói, xem trước, vùng tạm, hòa giải, biên nhận) và bộ thử; một dòng `mod` ở `n1_vault/mod.rs`. Gọi `package/` (P-A15) và `rebuild/` (P-A17) của cùng phần nền; gọi ca dùng của chủ bảng cho dữ liệu mô-đun (không ghi bảng của phần khác trực tiếp). Không chạm `src-tauri/`, `app/`, migration (bảng `import_receipts` đã có).

## Hợp đồng

Không đổi: lệnh `vault_import`, `vault_import_preview`, `vault_job_status` đã có; mã `import_decision`, `import_source`, lỗi `io.unreadable`, `io.legacy_encoding`, `vault.format_newer`, `op.cancelled`, `conflict.state` đã có.

## Dữ liệu

Không migration. Ghi `import_receipts`, `op_jobs`, `op_item_results` qua `jobs.rs`.

## Miền hỗ trợ

- Trong miền: gói định dạng phiên bản 2 do P-A15 tạo; nhập vào kho cùng phiên bản schema; tiếng Việt Unicode hợp lệ.
- **Ngoài miền:** gói phiên bản cũ hoặc mới (báo, không ghi); TCVN3, VNI-Windows (phát hiện và báo, N9); `.docx`, `.md`, `.txt` làm nguồn nhập (phiếu nhập tệp riêng); nhập từ thư mục OneDrive hoặc Dropbox (MHT-09); gói bị chỉnh tay ngoài hợp đồng; đích bị thay lúc nhập (MHT-05).
- **Đã chốt (12/12, TL):**
  1. Dòng MHT cho N9 (TCVN3, VNI-Windows) là **MHT-13** trong `mien-ho-tro.md`.
  2. Giới hạn giải nén là ba tham số `[goi]`: `giai_nen_byte_toi_da` (8 GiB), `giai_nen_so_tep_toi_da` (100.000), `giai_nen_ti_le_toi_da` (20:1); người làm chỉ dùng.
  3. Xung đột định danh dùng `conflict.state` kèm `detail.kind = "identity"`, không thêm mã (mô tả đã ghi ở `loi.toml`).

## Tiến độ

- [ ] Kế hoạch (phiếu Cơ chế, phien-code.md §2): bất biến, ca đỏ ứng 20 ca, chỗ nghi ngờ
- [ ] Bước 1: kiểm gói và xem trước (ca 1, 7, 10, 11, 13–15)
- [ ] Bước 2–3: vùng tạm và quyết định (ca 2–6, 12, 18, 19)
- [ ] Bước 4–5: biên nhận, thử lại, hủy, lỗi hệ tệp (ca 8, 9, 16, 17, 20)
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] 20 ca có bộ thử, đỏ trước khi sửa
- [ ] Nhập hai lần cùng gói: số bản ghi và hash không đổi ở lần hai
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Lệnh Tauri và hộp chọn tệp (P-B24); màn nhập (P-B26, P-B28); dựng kho mới từ gói (P-A17); nhập `.docx`, `.md`, `.txt`; phục hồi Toàn Thư viện.

## Bàn giao

(Người làm điền khi xong)
