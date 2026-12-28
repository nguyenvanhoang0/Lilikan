# P-A77 · Đóng kho không chậm vì bước thả kết nối bản làm việc trên Windows

- **Tạo lúc** 2026-12-28 09:17 (UTC+07:00)
- **Ảnh hưởng đến** [P-B54](P-B54-vong-doi-worker-tim-kiem.md) (đường đóng phiên), [P-B52](P-B52-on-dinh-ca-tauri-windows-b17-b33-b34.md), [P-B89](P-B89-ca-thay-cua-so-va-duoi-thoat-tauri-windows.md) (nhóm ca b33 dùng cùng đường đóng), [P-A41](P-A41-mo-lai-kho-ngay-sau-khi-dong.md).
- **Bản sửa của** Không có. Tách từ số đo ca 7 của [P-B54](P-B54-vong-doi-worker-tim-kiem.md) (PR #484, 28/12). Mẫu đo dẫn tới phiếu này có giữ luồng 500 ms nên chưa đạt điều kiện tách đặt trước đó; chủ dự án đồng ý tách riêng 28/12 09:15 vì chỗ chậm ở N1.

- **Làn** A · **Bước** Đợt 3 (dọn CI) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A41](P-A41-mo-lai-kho-ngay-sau-khi-dong.md), [P-C23](P-C23-rut-ngan-bo-thu-loi-windows.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A77`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 45–82 | 45–82 | 170 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 134–185 | 134–185 | 183 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 742–790 | 742–790 | 207 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/storage/writer.rs` | dòng 34–60 | 34–60 | 81 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/storage/writer.rs` | dòng 92–104 | 92–104 | 43 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/storage/writer.rs` | dòng 298–304 | 298–304 | 31 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/storage/tests/reopen.rs` | dòng 1–90 | 1–90 | 275 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/backup/support.rs` | dòng 292–325 | 292–325 | 120 |
| 9 | `src-tauri/src/tests/incident.rs` | dòng 692–778 | 692–778 | 272 |

## Mục tiêu

Tác giả vừa sửa Chương xong thì đóng cửa sổ. Kho nhả khóa sớm, mở lại ngay được, và chữ vừa lưu còn đủ dù máy mất điện ngay sau đó.

Số đo ở PR #484 trên máy Windows của CI, sáu máy, 18 mẫu, mỗi mẫu có WAL bản làm việc khoảng 515 KiB:

| Mẫu | Thả kết nối bản làm việc | Nhả khóa quá 900 ms |
|---|---|---|
| N: worker nghỉ, thoát ngay | 83–519 ms | 0/6, chậm nhất 699 ms |
| C: worker nghỉ, giữ thêm 500 ms | 159–597 ms | 1/6 |
| L: giữ một lô Tìm kiếm 500 ms rồi hủy | 37–682 ms | 2/6 |

Thời gian mất trong `drop(connection)` ở luồng của `Writer`; từ đó tới lúc `join` xong không đáng kể. Mẫu nghỉ cũng có lúc mất hơn nửa giây, nên không quy được cho worker Tìm kiếm.

**Giả thuyết cần kiểm, chưa chứng minh:** kết nối cuối đóng lại thì SQLite chép cả WAL vào tệp chính, ghi bền rồi xóa WAL. Phần còn lại có thể là luồng không được cấp CPU.

## Bất biến

1. **Không giảm độ bền.** Lượt ghi đã trả thành công thì còn sau khi tiến trình bị dừng ngang hay máy mất điện, như hiện nay. `synchronous` của từng tệp giữ nguyên.
2. **Khóa nhả sau cùng.** Không nhả khóa kho khi còn kết nối ghi sống, không bỏ `join` (P-A41).
3. **Không nới hạn** 500 ms, 900 ms của nhóm ca b33, b35 và `cho_dong_worker_tim`. Không `#[ignore]`.
4. **Không chuyển chỗ chờ sang lúc gõ.** Lưu Doc không chậm hơn trước vì cách sửa.
5. **Thư mục kho vẫn chép tay được** sau khi đóng app: chép cả thư mục sang chỗ khác thì mở ra đủ dữ liệu.

## Cách làm

**Bước 1, đo rồi dừng.** Trên nhánh đo riêng, giữ dữ liệu và ba kiểu mẫu của PR #484, tách `drop` của bản làm việc thành: chép WAL, ghi bền, xóa tệp, chờ CPU. Lấy vệt I/O và lập lịch từ ngoài luồng ghi; thêm một đối chứng có WAL rỗng trước khi đóng. Mã đo không vào PR.

- **Số khung chưa chép:** gọi `PRAGMA main.wal_checkpoint(NOOP)` trên kết nối sẵn có, ngoài giao dịch, ngay trước khi đóng; lấy `log` trừ `checkpointed`, ghi cả trạng thái bận. Số âm hoặc lỗi không tính là WAL rỗng. Không dùng `PASSIVE` để đo vì nó chép thật. Cùng 515 KiB WAL vẫn có thể còn số khung khác nhau.
- **Thêm hai đối chứng:** không gắn phép đo; một kết nối đọc giữ bản cũ từ giữa loạt ghi.
- **Đo cả ba kết nối** (bản làm việc, Nhật ký, chỉ mục) ở mọi mẫu. Máy 6 mẫu L quá hạn vì Nhật ký cộng thêm 121 ms.
- Ghi commit, ảnh runner, bản SQLite. Lượt trước và sau khi CI tắt Windows Update (PR #974) không gộp chung một chuỗi.

Ghi bảng số và cách sửa chọn vào PR, chờ xác nhận kế hoạch.

**Bước 2, sửa theo số đo.** Ba hướng để so, thử theo thứ tự trong bảng, có thể kết hợp:

| Hướng | Được | Phải chứng minh |
|---|---|---|
| Chép WAL sớm lúc kho rảnh, bằng `PASSIVE` | lúc đóng còn ít việc | chỉ hẹn sau khi bản làm việc có lượt ghi, gộp nhiều tín hiệu, không chạy theo nhịp cố định; số khung còn lại khi có bên đọc giữ bản cũ (thử trên Linux: chép được 64/128); Bất biến 4; không tranh hàng ghi với lưu Doc; sao lưu đang đọc không lỗi |
| Đóng ba kết nối song song: ngắt cả ba hàng ghi, `join` cả ba, rồi mới nhả khóa | bớt phần Nhật ký cộng dồn | Bất biến 2; ba kết nối cùng ghi đĩa không làm nhau chậm hơn. Theo số đo cũ chỉ cứu 1 trong 3 mẫu quá hạn, nên không đủ một mình |
| Bản làm việc không chép WAL khi đóng (`SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE`), để lần mở sau làm | bước đóng gần như không ghi | Bất biến 1, 5; lần mở sau không chậm quá phần tiết kiệm được; `check_space` của sao lưu tính đúng khi WAL còn lại; hai lần mở chỉ đọc lúc mở kho chạy được khi còn `-wal`. Chép riêng `workspace.sqlite3` mà bỏ `-wal` thì mất phần chưa chép (đã thử: 0/128 hàng), nên chỉ chọn khi hai hướng trên không đủ, và hỏi TL trước |

Hướng thứ ba **không** áp cho Nhật ký và các tệp phụ: chúng dùng `synchronous = NORMAL`, nên bước chép lúc đóng đang là lần ghi bền cuối. Nếu số đo cho thấy phần lớn là chờ CPU thì không sửa N1, ghi kết luận và trả TL.

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Ghi khoảng 515 KiB vào WAL, đóng, đo tới lúc nhả khóa | nhanh hơn trước trên cùng máy, có số |
| 2 | Lặp 18 mẫu N, C, L của PR #484, sáu máy | không mẫu nào nhả khóa quá 900 ms |
| 3 | Đóng rồi mở lại ngay cùng tiến trình và khác tiến trình | mở được, đủ dữ liệu; P-A41 đạt |
| 4 | Dừng ngang tiến trình ngay sau lượt ghi cuối, và giữa lúc đóng | mở lại còn lượt ghi cuối, `quick_check` đạt |
| 5 | Đóng app, chép cả thư mục kho sang chỗ khác, mở bản chép | đủ dữ liệu |
| 6 | Đóng khi còn một kết nối đọc | đóng xong, không treo, không mất dữ liệu |
| 7 | Lưu Doc liên tục trong lúc chép WAL sớm (nếu chọn hướng một) | không lượt nào trả `db.busy`; thời gian lưu không tăng so với trước |
| 8 | Sao lưu ngay sau khi mở lại kho | đủ dữ liệu; kiểm dung lượng đúng |
| 9 | Đóng khi một lô Tìm kiếm bị giữ lâu hơn `cho_dong_worker_tim` (đọc từ tham số; đang là 500 ms) (nhận hạn từ ca 7 của P-B54) | nhả khóa trước 900 ms; lô rollback, con trỏ không tiến |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/storage/` và bộ thử; `backup/support.rs` nếu ca 8 đòi; `src-tauri/src/tests/search.rs` chỉ để thêm phép kiểm 900 ms của ca 9 khi P-B54 đã gộp. Nếu cần một số mới (nhịp hay ngưỡng chép WAL) thì hỏi TL, không tự đặt. Không sửa mã sản phẩm của adapter, không migration.

## Miền hỗ trợ

MHT-02, MHT-04, MHT-05. Ngoài miền: ổ mạng, thư mục đồng bộ đám mây đang khóa tệp.

## Tiến độ

- [x] Bước 1: số đo và kế hoạch, dừng chờ xác nhận
- [ ] Ca đỏ theo Bảng ca
- [ ] Sửa, đo lại trên cùng cách đo
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Có bảng tách thời gian `drop` theo bốn phần, gồm ba đối chứng: WAL rỗng, có bên đọc giữ bản cũ, không gắn phép đo.
- [ ] Chín ca của Bảng ca đạt; ca 7 chỉ áp khi chọn hướng một; ca 9 chờ P-B54 gộp, P-A77 gộp trước thì P-B54 bật. Ca 3–6 có thể xanh sẵn.
- [ ] Nhóm ca b17, b33, b34, b35 không đỏ thêm so với `main` cùng lúc đo.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Worker Tìm kiếm và hạn chờ của nó ([P-B54](P-B54-vong-doi-worker-tim-kiem.md)); các ca chập chờn do cửa sổ ([P-B52](P-B52-on-dinh-ca-tauri-windows-b17-b33-b34.md), [P-B89](P-B89-ca-thay-cua-so-va-duoi-thoat-tauri-windows.md)).

## Bàn giao

- **Đã đọc:** 5/5 mục bước `tiep-tuc`, cả tệp phiếu, mọi Quyết định TL trên PR #982. Đọc thêm `probe77.rs` và `src-tauri/src/tests/search.rs` ở nhánh đo, để hiểu các cột số.
- **Đã xong:** Bước 1. Đủ sáu máy Windows, mỗi máy 12 mẫu, không lỗi (nhánh đo #993, run 52272727820 và 52357821693). Bảng số và đề xuất ở bình luận PR #982, mã phiên 281823-25606.
  - Thời gian thả bản làm việc gần như toàn bộ là một lần ghi bền `workspace.sqlite3`; chép WAL, xóa tệp và CPU chỉ vài ms.
  - Đã tái hiện lượt chậm: 965 ms ở một mẫu `parked`, trong đó lần ghi bền mất 452 ms.
  - Đóng song song (hướng 2) không thấy nhanh hơn. Chép WAL sớm (hướng 1) chỉ giúp khi chép xong trước lúc đóng, và làm chậm lượt lưu gặp đúng lúc chép.
- **Kiểm:** `check_phieu_doc.py` và các `tools/check_*.py` khác. Chưa có mã sản phẩm trên nhánh này nên chưa chạy bộ thử Rust.
- **Còn mở:** Bước 2 chưa bắt đầu, chờ TL chọn hướng. Đã dùng hết hai chuỗi đo được phép.
- **Tiêu hao:** không đo được hạn mức trong phiên này.

**Câu hỏi cho TL:**

1. Chọn hướng 3 cho riêng bản làm việc (đề xuất), hướng 1, hay kết hợp?
2. Nếu có hướng 1: duyệt chép trên luồng `Writer` và tham số `cho_chep_wal_som` = 250 ms (suy ra, chưa đo)?
3. Nhật ký cũng có lượt thả 530 ms. Xử lý trong phiếu này, hay ca 2 chỉ xét phần bản làm việc?
