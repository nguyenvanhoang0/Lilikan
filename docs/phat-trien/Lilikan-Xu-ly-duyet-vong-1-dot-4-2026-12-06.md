# Lilikan · Xử lý kết quả duyệt vòng 1, đợt 4

- **Tạo lúc** 2026-12-06 21:00 (UTC+07:00)
- **Ảnh hưởng đến** [PR #69](https://github.com/nguyenvanhoang0/Lilikan/pull/69) (P-B05, mục 6: tách P-B10, phiếu P-A13, P-C09, `tham_so_mac_dinh.toml`), Duyệt vòng 1 của [PR #61](https://github.com/nguyenvanhoang0/Lilikan/pull/61) (P-A09, mục 3: 09 "Mở tài liệu và Viết tiếp", MHT-05, Hợp đồng giao tiếp §2), [PR #58](https://github.com/nguyenvanhoang0/Lilikan/pull/58), [#61](https://github.com/nguyenvanhoang0/Lilikan/pull/61), [#64](https://github.com/nguyenvanhoang0/Lilikan/pull/64) (mục 4: duyet-pr.md §7, 16 §3, danh mục `version.created`, phiếu P-A08), [PR #57](https://github.com/nguyenvanhoang0/Lilikan/pull/57) (P-A12), [#58](https://github.com/nguyenvanhoang0/Lilikan/pull/58) (P-B03, nháp), [#59](https://github.com/nguyenvanhoang0/Lilikan/pull/59) (P-B09), [#60](https://github.com/nguyenvanhoang0/Lilikan/pull/60) (P-C04): trả lời 6 câu hỏi. Sửa cùng PR: [duyet-pr.md](../quy-trinh/duyet-pr.md) §7 (không duyệt PR nháp), [17 §6.2](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) (căn cước kho của N5, tắt tìm theo phạm vi), [Tổng hợp quyết định](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md) XII (phím chữ ở bộ chọn có ô lọc, phạm vi bảo đảm của `foldVi`).
- **Bản sửa của** Không có.

**Đã chốt 06/12.** Chủ dự án đồng ý các đề xuất dưới đây; câu trả lời đã đăng trên từng PR.

## 1. Kết quả

| PR | Phiếu | Kết luận | Xử lý |
|---|---|---|---|
| #57 | P-A12 | Đạt | Đã gộp (`d4d2f67`) |
| #59 | P-B09 | Đạt | Đã gộp (`9ea3a79`) |
| #60 | P-C04 | Cần sửa, 4 Chặn | Bốn lỗi có căn cứ và trong miền; sửa theo người duyệt và 17 §6.2 |
| #58 | P-B03 | Nháp, chưa có mã | Không tính là vòng duyệt; thêm luật "không duyệt PR nháp" |
| #61 | P-A09 | Chưa duyệt | — |

## 2. Trả lời câu hỏi

| Câu | Quyết định | K |
|---|---|---|
| A12-Q1 · Chương tạo trước P-A12 chưa có Doc | Giữ `conflict.state`. Chưa có kho thật nào có Chương như vậy (P-A03 gộp cùng ngày); ngoài miền, không mở phiếu | K1 |
| A12-Q2 · phạm vi Thư viện tạo khi tạo Truyện đầu | Giữ cho v0. Đặt mặc định trước Truyện đầu tiên tính khi làm màn cài đặt | K1, K5 |
| B09-Q1 · phím chữ ở dropdown dài | Có ô lọc thì phím chữ chỉ lọc; nhảy chữ đầu chỉ ở danh sách không có ô lọc. Ghi ở Tổng hợp quyết định XII | K3 |
| B09-Q2 · bảng Unicode tham chiếu | Bảo đảm khớp `bo_dau.py` v1 trên `bo_dau_mau.json`; ngoài bộ mẫu theo bảng của runtime, ngoài miền | K1 |
| C04-2 · ID kho tạm | N5 chỉ khởi động sau khi `vault_open` có ID kho (P-A09); bỏ giai đoạn ID tạm | K1, K3 |
| C04-3 · tắt tìm theo phạm vi | v0 không có (`search.all` mức lõi, một con trỏ chung). Để đợt sau | K1, K5 |

## 3. Duyệt vòng 1 P-A09 (PR #61)

Bốn lỗi Chặn. Hai lỗi nằm ở mép miền, chi phí sửa không tương xứng ở v0, nên thu hẹp miền.

| Mục | Quyết định | K |
|---|---|---|
| A09-1 · Viết tiếp trả vị trí của revision A cùng nội dung B | Giữ Chặn, thu hẹp hướng: mở đích Mở thông thường, dò vị trí theo `paragraph_id` trên revision đang mở; ba giá trị trả về cùng một revision (09 "Mở tài liệu và Viết tiếp", quyết định 06/12) | K3 |
| A09-2 · thư mục khác ở chỗ cũ | Hạ Nên sửa: v0 nhận diện thư mục bộ tệp theo đường dẫn; ngoài miền tới bước 5 (MHT-05) | K1 |
| A09-3 · gửi lại `ed_doc_open` đếm hai lần | Hạ Nên sửa: lệnh đọc ghi lịch sử mở cục bộ, không cần chống trùng (Hợp đồng §2) | K1 |
| A09-4 · đồng hồ lùi đảo Mở gần nhất | Giữ Chặn: xếp theo thứ tự ghi bền, UTC chỉ để hiển thị (MHT-04) | — |
| A09-Q2 · Doc dự phòng ở cấp không gian | N3 lấy từ `local_panes` theo `workspace_key` | K3 |
| A09-Q3 · ai dò vị trí gần nhất | N3, trả kèm cờ đã dò lại | K3 |

## 4. Lượt duyệt tối 06/12 (P-B03, P-A05, P-A09)

| Mục | Quyết định | K |
|---|---|---|
| Quy trình · duyệt lại commit chưa đổi (#61) | Từ vòng 2, diff rỗng thì không viết báo cáo, không tính vòng ([duyet-pr.md](../quy-trinh/duyet-pr.md) §7). Lượt "vòng 2" của #61 không tính | — |
| B03 · cỡ trang | 16 §3 đổi lựa chọn thành 12/24/48, mặc định 24 theo `lib.page_size`; một nguồn với danh mục | K2 |
| B03 · cận dưới cửa sổ vỏ | 760 px, như P-B07 (Tổng hợp quyết định XII) | K7 |
| A05-Q1 · sự kiện tạo phiên bản | Thêm `version.created` vào danh mục. Phát ở [P-A08](../phieu/P-A08-don-lich-su-va-so-sanh.md); khôi phục đổi nội dung phát `doc.saved`, cùng byte thì không phát | K8, K5 |
| A05-Q2 · `main_auto` khi chưa ghi nội dung | Giữ như PR; giá trị hiệu lực của `ver.main_auto` đọc tại thời điểm lưu | — |
| A05-Q3 · bản căn cứ sau khi dọn | P-A08 bảo vệ revision mới nhất có `is_content_write = 1` của mỗi Doc và nhánh, suy ra từ dữ liệu sẵn có | K1, K7 |
| A05 · quyền sửa khung và `updated_utc_ms` khi khôi phục | Giao P-A08: N4 gọi ca dùng của N3 trong cùng giao dịch. Màn Lịch sử thuộc đợt sau | K5 |
| A05 · số phiên bản theo nhánh (A13) | Để phiếu Nhánh, không sửa migration cũ | K5 |

## 5. Lượt duyệt sáng 07/12 (P-A09 vòng 2, P-A05 duyệt lại, P-B03 vòng 3)

| Mục | Quyết định | K |
|---|---|---|
| Quy trình · Đạt khi chưa chạy bộ thử (#64) | Lượt Đạt của #64 không chạy được bộ thử và bỏ sót hai lỗi Chặn. Thêm luật: chỉ ghi Đạt khi đã chạy bộ thử; không chạy được thì ghi "Duyệt hạn chế", kết luận tạm ([duyet-pr.md](../quy-trinh/duyet-pr.md) §7) | — |
| A09-5 · offset rơi giữa cặp surrogate | Giữ Chặn. Sau khi kẹp, đưa offset về biên ký tự gần nhất trong đoạn; thêm ca gõ và lưu tiếp sau phục hồi | — |
| A05-B2 · khôi phục vào phiên bản đã Lưu trữ | Giữ Chặn. Kiểm vòng đời phiên bản đích trước khi ghi, trả `notfound.archived` | — |
| A05-B1 · đổi bản chính không chuyển điểm Viết tiếp | Giao [P-A08](../phieu/P-A08-don-lich-su-va-so-sanh.md) (cần ca dùng N3 của P-A09, chưa gộp). Trong lúc đó Viết tiếp vẫn mở bản chính và dò vị trí theo quyết định A09-1; P-A08 cần thêm P-A09 | K5 |
| A05 · `main_auto` theo cấu hình hiệu lực | Sửa cùng vòng: theo A05-Q2, đọc `ver.main_auto` hiệu lực khi lưu | — |
| N5 bỏ qua `doc.main_changed` | Lỗi ở mã P-C04 đã gộp: phiếu mới [P-C08](../phieu/P-C08-tim-theo-ban-chinh.md) | K5 |
| P-B03 · Dừng vá vòng 3 (R4, R5) | Không phải lỗi thiết kế: bản sửa chưa áp quyết định cỡ trang và mới áp vùng bấm cho thanh Gọn. Ghi hai bất biến của vỏ ở Tổng hợp quyết định XII; vòng 4 sửa theo bất biến. Vòng 4 còn Chặn thì gộp phần đạt, tách phần còn lại sang phiếu nhỏ | K3 |

## 6. P-B05 dừng ở nửa phiếu: tách phiếu và trả lời B05-Q1 đến Q8 (07/12)

Phiên đầu của P-B05 ([PR #69](https://github.com/nguyenvanhoang0/Lilikan/pull/69), nháp) dừng vì ngữ cảnh sau khi xong adapter Tauri và vòng tự lưu; phần giao diện chưa làm. Phiếu ghép adapter Rust, vòng lưu và bốn màn giao diện là quá to cho một phiên. Tách: P-B05 giữ adapter và vòng tự lưu (sửa phiếu trên nhánh #69); phần giao diện B05-R1 đến R4 và hai ca Người kiểm sang [P-B10](../phieu/P-B10-noi-giao-dien-luong-viet.md), thêm `app/src/app/` vào phạm vi.

| Câu | Quyết định | K |
|---|---|---|
| B05-Q1 · thư mục bản làm việc | Mỗi kho một thư mục con `app_local_data_dir/vaults/<vault_id>/`; `diagnostics.sqlite3` theo máy ở thư mục con `diagnostics/` (P-F28, 30/12; trước đó ở gốc). Kiểu IPC của `vault_open` bỏ `workspace_directory`, adapter tự điền (như `EdDocSaveReq`) | K7 |
| B05-Q2 · sức chứa hàng đợi chẩn đoán | `[chan_doan] hang_doi_chan_doan = 8` trong `tham_so_mac_dinh.toml` | K8 |
| B05-Q3 · chẩn đoán luôn bật, chỉ `cold` | Chấp nhận cho v0 (dữ liệu cục bộ). `warm`, `after_sleep` để sau | K1 |
| B05-Q4 · tham số `[luu]` chưa có ở TS | Phiếu [P-C09](../phieu/P-C09-sinh-tham-so-ts.md) sinh `params.ts`; tới lúc đó giữ hằng tạm có chú thích dẫn nguồn | K5 |
| B05-Q5 · `lib_chapter_list` thiếu `doc_id` | Phiếu [P-A13](../phieu/P-A13-chuong-tra-doc-id.md), trước P-B10 | K5 |
| B05-Q6 · kiểu `samples/` đòi trường lõi không có | Trang Thư viện gõ kiểu theo giao diện đọc hẹp ở `features/library`; không bịa giá trị | K1 |
| B05-Q7 · `workspace_key` | Nhãn cửa sổ, v0 là `main` | — |
| B05-Q8 · lỗi IPC thành `internal.bug` rồi gửi lại | Gửi lại cùng `op_id` tối đa `[luu] gui_lai_toi_da = 3` lần, sau đó dừng vòng lưu, giữ chữ, báo lỗi; tránh vòng gửi lại vô hạn khi lõi lỗi thật. Từ 30/12 (P-E93) chỉ `internal.bug` theo luật này: lỗi `retry = true` không dừng, gửi lại theo nhịp `[luu] thu_lai_khi_loi_dau`, gấp đôi tới `thu_lai_khi_loi_tran` | K1, K8 |

## 7. Câu hỏi duyệt vòng 1 P-A08 và P-B05 (07/12)

| Câu | Quyết định | K |
|---|---|---|
| A08-Q1 · kỳ giữ, ghép phiên | Ngày UTC, tuần ISO từ thứ Hai; ghép trong ngữ cảnh/Doc/phiên bản; UTC trùng hoặc lùi theo thứ tự ghi bền. Không thêm nhận diện phiên ([17 §5.3](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)) | K1, K7 |
| A08-Q2 · `ver_compare` khi đổi chỗ | Thêm nhóm `moved` (ngoài dãy con tăng dài nhất của thứ tự ID chung); mỗi mục có `paragraph_id`, vị trí trước, sau | K3 |
| B05-Q9a · nhiều kho lúc khởi động | Tự mở kho mở thành công gần nhất theo sổ đăng ký kho trên máy; không mở được mới hiện hộp chọn ([Hợp đồng §2](Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md)) | — |
| B05-Q9b · kho khác đang khóa | Tra sổ trước dưới khóa ngắn riêng, rồi lấy khóa đúng kho; mục ghi sau khi dựng xong. Một bản làm việc mỗi kho, `vault.locked` chỉ cho kho được yêu cầu ([MHT-05](../quy-trinh/mien-ho-tro.md)). Sửa luôn C1, C2 | K3 |
| B05-Q9c · Hủy hộp chọn | `{ status: "cancelled" }` là kết quả bình thường, không phải lỗi | — |
| B05-Q9d · lượt lưu IPC treo | Hạn chờ ở vòng lưu, `[luu] cho_ket_qua_toi_da = 15000 ms`; quá hạn gửi lại cùng `op_id`, tính vào `gui_lai_toi_da` | K8 |

## 8. Lượt duyệt chiều 07/12 (P-A08, P-B05 Dừng vá; P-C08 vòng 1)

| PR | Lỗi | Quyết định | K |
|---|---|---|---|
| #71 · P-A08 | A08-B7 · điểm trên revision cũ của bản chính làm Viết tiếp ghi sang v2 | Dừng vá. Mã lệch quyết định 06/12 ở 09: chọn đích ghi bằng revision của điểm. Vòng 4 viết lại theo **bất biến chọn đích Viết tiếp** (09, 07/12): chọn đích ghi không đọc điểm; dò neo là bước riêng; bảng ca bắt buộc | K3, K6 |
| #69 · P-B05 | C4–C7 · lệch quyết định #75 | Dừng vá. Commit được duyệt đẩy trước khi #75 gộp; bốn lỗi là bốn quyết định chưa áp. Vòng 4 rebase, thay cơ chế quét bằng sổ đăng ký kho (MHT-05, thêm: không mở bản làm việc kho khác để dò), `cancelled`, hạn chờ ở vòng lưu; bảng ca C4–C7. Vòng 4 còn Chặn thì tách sổ đăng ký kho sang phiếu riêng | K3 |
| #70 · P-C08 | C1 · chỉ mục do bản trước P-C08 dựng vẫn lệch sau cập nhật | Hạ Nên sửa: trước bản phát hành đầu, dữ liệu dẫn xuất do bản phát triển cũ tạo nằm ngoài miền, dựng lại là đủ (MHT-02, 07/12). Không dùng `analyzer_version` để ép dựng lại. PR không còn Chặn | K1 |
