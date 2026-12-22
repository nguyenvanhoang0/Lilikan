# P-A53 · Tạo bù sao lưu: không bỏ sót phạm vi, không đẩy mất thế hệ cũ (lõi)

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** [P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md), [P-A16](P-A16-sao-luu-cuoi-phien-va-tao-bu.md) (Bất biến 5).
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-03 của PR #532 (rà soát app 21/12 20:44, #521). TL tra khi viết phiếu: mốc phủ của P-A16 so `commit_seq` của **cả kho**, nên sửa một Truyện làm mọi Truyện khác thành `pending`. Nối thẳng tạo bù theo mốc này thì mỗi lần mở kho sao lưu lại mọi Truyện, và sau năm lần, năm thế hệ của một Truyện không ai sửa đều là bản giống nhau.

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A16](P-A16-sao-luu-cuoi-phien-va-tao-bu.md), [P-A22](P-A22-moc-commit-seq-ben-cua-workspace.md) đã gộp); **Mở khóa** [P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md)

## Mục lục đọc

**4 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A53`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 28–325 | 28–325 | 1.197 |
| 2 | `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql` | dòng 88–130 | 88–130 | 222 |
| 3 | `docs/phieu/P-A16-sao-luu-cuoi-phien-va-tao-bu.md` | Bất biến | 26–40 | 622 |
| 4 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.3. Tự sao lưu, nhất quán và dung lượng đỉnh | 630–643 | 624 |

## Mục tiêu

Kho có Truyện A, B, C, mỗi Truyện đủ năm thế hệ từ năm ngày khác nhau. Tác giả chỉ sửa A rồi đóng mở app sáu lần. Kết quả: A có thế hệ mới; B và C vẫn giữ nguyên năm thế hệ cũ của năm ngày đó, trạng thái `up_to_date`.

## Bất biến

1. **Không bỏ sót.** Mọi thay đổi có trong gói của một phạm vi (gồm dữ liệu mô-đun không phát sự kiện) đều dẫn tới một thế hệ mới ở lượt tự động kế tiếp. Nghi ngờ thì chụp lại, không đoán là chưa đổi.
2. **Không công bố bản trùng.** Lượt tự động chụp ra nội dung giống thế hệ hiện hành (cùng bản ghi và cùng tệp; bỏ qua mốc chụp, giờ và ID thế hệ) thì không công bố thế hệ mới và không dọn thế hệ cũ.
3. **Phủ được nhớ bền.** Sau lượt so trùng, phạm vi đọc ra `up_to_date` ở mốc vừa so và lượt mở kế tiếp không chụp lại khi kho chưa đổi. Thông tin này mất thì chỉ dẫn tới chụp lại dư, không dẫn tới báo phủ sai.
4. **Thứ tự và số lượt.** Hàm trả danh sách phạm vi cần xét: phạm vi có sửa gần nhất trước, rồi tới các phạm vi còn lại; gồm Truyện và Bản thảo độc lập (`LibraryItem`), bỏ phạm vi trống theo 17 §6.10. Vẫn một lượt tự động mỗi kho tại một thời điểm (`[goi] sao_luu_tu_dong_dong_thoi`).
5. **Sao lưu tay không đổi.** `Manual` và `FullLibrary` luôn công bố thế hệ mới như hiện nay.
6. Nhật ký kèm theo (`journal.in_backup`) đổi mà nội dung Truyện không đổi thì không tính là đổi khi so trùng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Chỉ đổi một cảnh Timeline của B (không sửa bản văn) | B có thế hệ mới |
| 3 | Đổi hồ sơ Wiki Dùng chung mà B tham chiếu | B có thế hệ mới (P-A16 bất biến 6) |
| 4 | Truyện mới chưa có thế hệ nào, đã có chữ | công bố thế hệ đầu |
| 5 | Truyện trống, bản thảo trống | không có trong danh sách |
| 6 | Hủy hoặc ngắt giữa lúc so trùng | thế hệ và độ phủ cũ còn nguyên, lượt sau xét lại |
| 7 | Mở kho lần hai, không sửa gì | không chụp lại phạm vi nào |
| 8 | Sửa rồi hoàn tác về đúng nội dung cũ | đúng Bất biến 2 nếu gói giống; có revision mới thì tính là đổi |
| 9 | Sao lưu tay khi nội dung chưa đổi | có thế hệ mới |
| 10 | Thế hệ hiện hành hỏng trên đĩa | không coi là trùng; công bố thế hệ mới |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/` và bộ thử; `n1_vault/package/` chỉ khi kế hoạch chứng minh cần để tính dấu nội dung. Cần cột hoặc bảng mới thì kế hoạch nộp DDL cho TL duyệt trước.

## Hợp đồng

- Hàm lõi mới trả danh sách phạm vi cần xét cho lượt tự động; tên người làm chọn. `Backup::run` giữ chữ ký; lượt tự động gặp nội dung trùng trả thế hệ hiện hành.
- Kế hoạch nêu cách tính dấu nội dung và chi phí đo được trên kho 20 Truyện, mỗi Truyện 100 Chương: thời gian một lượt mở khi chỉ một Truyện đổi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-09, MHT-10, MHT-11.
- Ngoài miền: tệp trong nơi lưu bị chương trình khác sửa hoặc xóa giữa lượt so trùng (chỉ cần không báo phủ sai).

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] So trùng, độ phủ và danh sách phạm vi
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa (ca 3, 9 là ca hồi quy).
- [x] Bộ ca của P-A16 vẫn đạt.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Gọi lượt tự động khi rời Studio, đóng và mở kho ([P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md)); đổi số thế hệ giữ lại.

## Bàn giao

- **Đã đọc** 12/12 mục bắt đầu, 5/5 tiếp tục, 6/6 sửa góp ý, 4/4 phiếu, 1/1 Rust và toàn bộ xác nhận kèm điều kiện #556. Đọc thêm 17 §6.10 và N2/empty_items, N3/empty_drafts để loại mục trống, DDL Timeline và bộ thử package để dựng dữ liệu, package/{manifest,mod} để kiểm gói, backup/{runner,publications} để sửa luồng, rebuild/restore và bộ thử để tái hiện B1, mẫu PR để bàn giao.
- **Đã xong** `Backup::automatic_scopes` xếp theo sự kiện gần nhất rồi ID, xét cả phạm vi thiếu sự kiện. Kiểm cảnh Timeline bằng codec thử trên bảng thật. Hai chính sách tự động so manifest đã kiểm cùng dấu phụ thuộc, bỏ ID lượt, giờ, mốc và byte nhật ký riêng. Chỉ so với thế hệ hiện hành đã xác thực, buộc công bố nếu bản mới nhất hỏng. `coverage.json` ghi nguyên tử mốc đã so, ràng buộc với thông tin công bố bằng SHA-256. Cả mốc manifest và mốc so trùng chỉ cho bỏ chụp khi khớp khóa kết quả nội bộ của việc đã hoàn tất trong Workspace hiện tại. Phục hồi giữ ID và mốc, thiếu bằng chứng thì xét lại.
- **Kiểm** Cargo fmt, Clippy, test, SQLite, hợp đồng, mọi check_*.py, pnpm check, lint, format:check đạt. 11 ca đỏ trước sửa, 2 hồi quy xanh (3, 9), cả 13 đạt sau sửa. B1 chạy `cargo test -p lilikan-core --lib catch_up::restored` trên 8c09b531, hai ca phục hồi trùng mốc dấu hoặc manifest đều đỏ (UpToDate, 0 lần chụp, thiếu Chương). Sau sửa cả hai xanh (Pending, 1 lần chụp, đúng Chương), bộ backup đạt 56 ca. Đạt cả ca ngắt, mở lại, giữ thế hệ và hàng đợi P-A16.
- **Đo** Trước sửa B1, Linux debug, một lượt mỗi bản, 20 Truyện × 100 Chương có tiêu đề, chỉ đổi tên một Truyện. Từ mở lại tới callback Viết tiếp của bộ thử rồi hết hàng đợi tuần tự với danh sách cố định. Trước 37,84 ms và 26,19 s (xét/chụp/công bố 20/20/20), sau 36,74 ms và 30,16 s (20/20/1). Có biên dịch đồng thời. Không đo giao diện.
- **Còn mở** PR #556 Hà Đạt vòng 3, CI 5/5, gộp `8d1ed8c` 22/12. Vẫn chụp đủ khi mốc kho đổi. Nối vòng đời thuộc P-B61.
- **Tiêu hao** 3 phiên. Không có số liệu hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không còn câu hỏi.
