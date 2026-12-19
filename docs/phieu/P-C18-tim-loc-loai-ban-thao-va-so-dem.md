# P-C18 · Tìm kiếm: lọc Loại bản thảo trước giới hạn và trả số đếm toàn phạm vi

- **Tạo lúc** 2026-12-18 10:40 (UTC+07:00)
- **Ảnh hưởng đến** `search_query` (lệnh, kiểu TS sinh), màn B5 của [P-B27](P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md), [P-B29](P-B29-noi-man-tim-lenh-that.md).
- **Bản sửa của** Không có. Tách từ dòng Cần chốt (a), (b) của P-B27, chủ dự án chốt 18/12. Sửa 18/12 (TL) theo lượt kiểm 13:30 và 14:30 đã đối chiếu với main `d273c9e`.

- **Làn** C · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Thường · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** —; **Mở khóa** [P-B29](P-B29-noi-man-tim-lenh-that.md)

## Mục lục đọc

**3 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C18`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 30–315 | 30–315 | 1.076 |
| 2 | `docs/thiet-ke/van-ban/B5-Tim-toan-kho.md` | Kết quả và số đếm | 69–87 | 381 |
| 3 | `docs/phieu/P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md` | Miền hỗ trợ › khối Đã chốt 18/12 | 59–67 | 177 |

## Mục tiêu

Dòng đếm của màn Tìm đúng khi kết quả vượt giới hạn: phạm vi có 120 đoạn khớp ở 7 Chương (trên 40) và 3 Nháp, giới hạn 50, lọc «Chương» → trả 50 hit, `segments` 120 − số đoạn của Nháp, `chapters_matched` 7, `chapters_in_scope` 40.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` (query, `resolve_doc` và bộ thử). Kiểu TS sinh lại nếu đổi kiểu công khai.

## Hợp đồng

- `SearchQueryReq` thêm `doc_kinds: Option<Vec<SearchDocKind>>` theo `[n5.search] doc_kind` (`chapter`, `draft`). Kiểu riêng `SearchDocKind` (TL 18/12), không dùng `n3_editor::DocKind` (prose, outline, material, body). `chapter` là Doc `prose` vai `main` hoặc `part` trong `chapter_docs`; `draft` là Doc `prose` chỉ đặt ở `doc_placements`, không thuộc Chương nào. Doc dàn ý, tư liệu và Doc vai `translation` không thuộc giá trị nào: có `doc_kinds` thì bị lọc bỏ, `None` thì giữ như hiện nay; không vào `counts` trong mọi trường hợp. Lọc trong lõi, trước khi cắt `limit`. Hit không phải Doc (hồ sơ Wiki…) không bị lọc bởi trường này.
- Hit của Doc thuộc Chương đã Lưu trữ bị bỏ khỏi danh sách hit và mọi số đếm, cùng điều kiện với mẫu số. Hiện `resolve_doc` chỉ lọc `lifecycle` của Doc, không lọc Chương; sửa ở đó (TL 18/12).
- Kết quả thêm `counts`: `segments` (tổng đoạn Doc khớp sau lọc), `chapters_matched` (số Chương có ít nhất một đoạn khớp), `chapters_in_scope` (số Chương chưa Lưu trữ trong phạm vi, mẫu số; không đổi theo `doc_kinds` hay điều kiện khác, B5 sửa theo nghĩa này), `drafts_matched` (số Nháp có khớp; không vào mẫu số). Tính trên toàn phạm vi trong cùng ảnh chụp đọc với danh sách hit, không trên phần đã cắt.
- Tên kiểu Rust của `counts` người làm chọn; tên trường JSON đúng như trên (`lenh_nen_v0.toml`, TL 18/12). Không đổi `SearchHit`.

## Miền hỗ trợ

Chỉ các mã MHT (MHT-02, MHT-04). Chỉ mục đang dựng lại: số đếm theo chỉ mục hiện có như danh sách hit, không chờ.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Lọc Loại bản thảo trong truy vấn
- [x] Số đếm toàn phạm vi
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu: giới hạn 50, 120 đoạn khớp → 50 hit, số đếm đúng toàn phạm vi; lọc `chapter` không còn hit Nháp và `drafts_matched` = 0.
- [x] Lọc `draft` khi 60 hit Chương đứng trước hit Nháp trong thứ tự xếp: vẫn trả đủ hit Nháp (lọc trước giới hạn).
- [x] Chương đã Lưu trữ không vào `chapters_in_scope`; phạm vi Quyển chỉ đếm Chương của Quyển đó.
- [x] Một Chương đã Lưu trữ có đoạn khớp (Doc của nó vẫn `active`): không có hit, `chapters_matched` và `segments` không tính.
- [x] Doc dàn ý của Chương 2 có đoạn khớp: lọc `chapter` không trả hit này; `segments` không tính nó.
- [x] Truy vấn rỗng: không hit, mọi số đếm 0.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giờ cập nhật chỉ mục; «n chỗ khớp trong đoạn»; Toàn kho; lệnh Tauri (P-B29); giao diện (P-B27).

## Bàn giao

- **Đã đọc** 12/12 mục bước + 3/3 mục phiếu và 1/1 mục Rust. Đọc thêm Hợp đồng, Nghiệm thu, khung Bàn giao, mục tự duyệt và mẫu PR để làm và bàn giao đúng phiếu. Tra `SO_HUU.toml`, các dòng danh mục/hợp đồng N5 và DDL SQLite 0001/0002/0003/0005 để đối chiếu mã, vòng đời, vị trí. Xem giao dịch đọc trong `n1_vault/storage/mod.rs`, lối đặt Nháp trong `n3_editor/mod.rs` và `sample-search.ts` để kiểm ảnh chụp đọc, dữ liệu thử và cách màn B5 dùng bộ lọc.
- **Đã xong** Commit `8a8c136` lọc Chương/Nháp trước giới hạn, bỏ Doc của Chương đã Lưu trữ và trả bốn số đếm trên toàn phạm vi. Ca 120 đoạn trả 50 hit Chương, 105 đoạn và 7/40 Chương. Phạm vi một Doc tính Chương chứa Doc nếu có. Đã sinh kiểu TS và cập nhật bốn lời gọi M01/M02 theo phạm vi chủ dự án cho phép.
- **Kiểm** Mã cũ `be81954` đỏ 5 ca ở đúng điểm lọc, Lưu trữ hoặc số đếm còn thiếu. Truy vấn rỗng và hit chỉ khớp tiêu đề giữ hành vi cũ. Mã mới đạt 7/7 ca P-C18. `quick_check.py` đạt 10/10. `kiem_tra.py` và `kiem_hop_dong.py` đạt. Dùng bộ công cụ Cloud có sẵn vì cache mặc định của `setup_env.sh` chỉ đọc.
- **Tự kiểm** Đã đọc các quyết định hiện có trên phiếu và PR. Ca thứ tự xác nhận 60 hit Chương xếp trước Nháp. Ca Lưu trữ giữ posting và Doc active rồi mới truy vấn. Đã sửa ở chỗ đối chiếu Doc và duyệt kết quả FTS5, dùng chung giao dịch đọc cho hit và số đếm. Đã phủ các hành vi đã chốt trong phạm vi phiếu.
- **Đã gộp** PR #388 (`edac245`), lethihaha Đạt vòng 1 trên `2f04d13`, [CI 5/5](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50300046540).
- **Còn mở** P-B29 nối lệnh thật vào B5. Mảng lọc rỗng của cầu B5 cần chuyển thành `None` khi có nghĩa «mọi loại».
- **Tiêu hao** 1 phiên. Codex không cung cấp % hạn mức 5 giờ trước → sau hoặc số đo ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án** Doc `prose` tạo ngoài Quyển có thể chưa có `doc_placements`. Hiện phiếu giữ hit khi `doc_kinds: None` và chỉ tính Nháp khi có vị trí, theo Hợp đồng. Có cần một phiếu riêng để các Doc chưa có vị trí cũng được lọc và đếm như Nháp không?
