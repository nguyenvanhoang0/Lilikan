# P-M35 · Timeline đi qua sao lưu và phục hồi: codec gói của M4

- **Tạo lúc** 2026-12-18 22:40 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu và nhập gói có cảnh, lệnh Timeline (P-B43, chờ phiếu này), [P-M21](P-M21-timeline-phan-canh-co-neo.md).
- **Bản sửa của** Không có. Sửa 19/12 theo [mô phỏng #411](https://github.com/nguyenvanhoang0/Lilikan/pull/411) (chủ dự án đồng ý 14:04): kiểm neo ở `load`, bản ghi tự đủ, ca 7 hai tầng mã lỗi, ca 8, `document_ids`, mục lục N1. Mở theo lượt kiểm 20:30 18/12 (🔴 sao lưu thất bại khi Truyện có cảnh: chưa có codec M4), chủ dự án đồng ý 22:23. Sửa 19/12 theo báo cáo định kì 14:30–16:30 (#409), chủ dự án đồng ý 20:38.

- **Làn** D · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M21](P-M21-timeline-phan-canh-co-neo.md) (cột neo, `tl_anchor_issues`), [P-M34](P-M34-codec-goi-wiki.md) (quy tắc ref ngoài gói), [P-A42](P-A42-nhap-goi-nap-ca-nhom-ban-ghi-mo-dun.md) (nạp theo nhóm) ([P-M20](P-M20-timeline-canh-du-kien-arc.md), [P-A32](P-A32-diem-noi-vong-doi-quyen.md) đã gộp); **Mở khóa** P-B43 (dự kiến)

## Mục lục đọc

**8 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M35`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M34-codec-goi-wiki.md` | Bất biến | 26–35 | 534 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 25–125 | 25–125 | 457 |
| 3 | `docs/phat-trien/sqlite/workspace/m04_tl/0001_khoi_tao.sql` | dòng 1–137 | 1–137 | 781 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 1–100 | 1–100 | 333 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 186–208 | 186–208 | 51 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/package/reader.rs` | dòng 128–148 | 128–148 | 56 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/payload.rs` | dòng 46–61 | 46–61 | 51 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 435–465 | 435–465 | 97 |

## Mục tiêu

Truyện A có Timeline chính, Quyển 1 có hai cảnh dự kiến (một có Arc «Trả kiếm»), một cảnh ở «Chưa phân bổ». Sao lưu Truyện A rồi phục hồi vào kho mới: đọc lại đủ ba cảnh cùng ID, thứ tự, Quyển, Arc và thành viên Arc. Hiện sao lưu báo «Missing module exchange record».

## Bất biến

1. M4 cung cấp `PackageCodec` và `RestoreCodec` tên `m04_tl`, phiên bản codec 1, theo khuôn P-M34. Mọi bản ghi có `"id"` UUID và `"kind"`, và nạp theo nhóm sau [P-A42](P-A42-nhap-goi-nap-ca-nhom-ban-ghi-mo-dun.md) (cần có trước): nhóm vẫn đến theo thứ tự chuỗi JSON, nên `load` tự xếp phụ thuộc (Timeline, loại cảnh, làn trước cảnh; cảnh trước thành viên Arc), như đường dựng lại.
2. Chụp trong giao dịch đọc của lượt chụp: Timeline, loại cảnh, làn, cảnh, phần cảnh, Arc, thành viên Arc, hàng Cần gắn lại (`tl_anchor_issues`) và nhắc tên (`tl_mentions`) của phạm vi. Neo (`text_anchors`, `anchor_revisions`) đã đi theo gói của N1 (`snapshot/document_records.rs`), chỉ cho Doc có trong gói: codec chỉ ghi ID neo và số lần gắn, và đưa Doc chứa neo vào `ModuleRecords.document_ids`. **`load` kiểm** neo có trong `anchor_revisions` của giao dịch nạp (N1 đã nạp phần tham chiếu trước codec); thiếu thì `io.unreadable`, không nạp phần cảnh mất neo lặng lẽ. Ngoại lệ: neo thiếu vì Doc chứa nó là `keep_local` hoặc chưa quyết định khi nhập: nạp phần cảnh không có neo vai đó và mở hàng `tl_anchor_issues` (Cần gắn lại); chỉ trả `io.unreadable` khi Doc không có trong gói lẫn kho. `validate` chỉ thấy một bản ghi nên không kiểm được điều này (`codecs.rs:92`, mô phỏng #411).
2b. Làn góc nhìn và nhắc tên trỏ hồ sơ Wiki ngoài gói: dùng đúng quy tắc ref ngoài gói của P-M34 (Bất biến 2b).
3. Nạp trong giao dịch dựng kho hoặc nhập của N1, giữ ID và thời điểm nguồn, không tự commit, kể cả khi Timeline tắt. Dòng sổ `objects` có sẵn khớp loại và phạm vi thì dùng lại, khác thì `db.integrity` và rollback.
4. Cảnh trỏ Quyển không có trong gói: nạp vào «Chưa phân bổ» của Truyện, như P-A32.
5. `validate` từ chối bản ghi sai hợp đồng bằng `io.unreadable`. Không import mô-đun khác.

## Bảng ca

| # | Gói | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | phục hồi đủ, cùng ID, thứ tự, Arc |
| 2 | Timeline tắt ở Truyện A | vẫn chụp và nạp |
| 3 | Cảnh góp vào hai Arc | hai thành viên Arc còn sau phục hồi |
| 4 | Cảnh trỏ Quyển không có trong gói | về «Chưa phân bổ» |
| 5 | Phần cảnh có neo Dàn ý và Bản văn | neo và lần gắn còn sau phục hồi |
| 5b | Gói sửa tay bỏ neo của phần cảnh | `io.unreadable`, không ghi |
| 5c | Có hàng Cần gắn lại và nhắc tên | còn sau phục hồi |
| 5d | Làn góc nhìn trỏ hồ sơ Truyện khác | như ca 12 của P-M34 |
| 6 | Bản ghi cảnh sai trường | `io.unreadable`, không ghi |
| 7 | Dòng sổ cùng ID khác loại | `codec.load` trả `db.integrity`, rollback; qua đường dựng lại thì thấy `io.unreadable` (`rebuild/payload.rs` đổi mã) |
| 8 | Nhập gói Truyện A vào kho khác, bản ghi cảnh đứng trước Timeline theo thứ tự chuỗi | nạp đủ, không lỗi khóa ngoại |
| 9 | Nhập gói Truyện A vào kho có Chương 1 sửa khác, chọn «Giữ bản ở máy» | cảnh nạp đủ; phần cảnh của Chương 1 vào Cần gắn lại |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` (codec, nạp, bộ thử). Đăng ký codec vào registry của adapter thuộc phiếu lệnh Timeline (P-B43) và P-B24; phiếu này kiểm bằng registry dựng trong bộ thử.

## Hợp đồng

Tên codec `m04_tl`, phiên bản codec 1. Không đổi lệnh, không migration. Định dạng bản ghi ghi vào Bàn giao.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Codec chụp, kiểm, nạp
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười hai ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Ghi neo (N1 đã mang); lệnh Tauri; giao diện.

## Bàn giao
