# P-C13 · Khôi phục và dựng lại chỉ mục

- **Làn** C · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N7) · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** [P-C11](P-C11-cap-nhat-fts5-sau-khi-ghi.md) (bộ chạy nền và sổ bộ chiếu), [P-A21](P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md); [P-A23](P-A23-anh-xa-loi-tep-va-thu-lai-khoa-chia-se.md) cho nghiệm thu ca 9; **Mở khóa** P-B24 (gọi sau đăng ký kho phục hồi), P-B29 (lệnh tìm)

## Mục lục đọc

**5 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C13`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.2. Kho chỉ mục tách khỏi kho nghiệp vụ | 329–349 | 810 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 602–619 | 725 |
| 3 | `docs/phieu/P-C11-cap-nhat-fts5-sau-khi-ghi.md` | Bất biến | 25–37 | 490 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/index.rs` | toàn tệp | 1–223 | 743 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/jobs.rs` | toàn tệp | 1–325 | 1.075 |

Ngoài bảng: Bàn giao của P-C11, P-A21 và P-A23 sau khi gộp; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` dòng `search_index_rebuild`.

## Mục tiêu

Chỉ mục `index.sqlite3` hỏng, thiếu hoặc sai ID kho thì dựng lại hoàn toàn từ `workspace.sqlite3` trong nền, có tiến độ, hủy được và chạy lại được; sau khi kho được dựng lại hoặc khôi phục từ gói (P-A17), chỉ mục được lập lại. Tìm kiếm báo "đang cập nhật" suốt lúc dựng. Khi thế hệ cũ còn dùng được, truy vấn tiếp tục trả kết quả của thế hệ đã công bố; kết quả từ tệp đang dựng chỉ có sau công bố. Kiểm bằng: xóa tệp `index.sqlite3`, mở kho, chạy dựng lại → tìm lại thấy mọi Doc.

## Bất biến

1. **Dựng lại từ nguồn nghiệp vụ duy nhất.** Chỉ mục không phải nguồn sự thật; dựng từ `workspace.sqlite3` và byte nội dung, không đọc chỉ mục cũ. Ví dụ: `index.sqlite3` hỏng giữa chừng → xóa và dựng lại, kết quả tìm giống kho dựng từ đầu.
2. **Công bố nguyên tử theo thế hệ.** Dựng ở tệp tạm cạnh `index.sqlite3`, công bố bằng đổi tên khi xong và ghi dấu nguồn cùng thế hệ; kết quả cũ chỉ bị thay khi thế hệ mới đủ. Ví dụ: ngắt giữa lúc dựng → vẫn dùng `index.sqlite3` cũ (hoặc "đang cập nhật" nếu nó vốn hỏng); không có chỉ mục nửa vời.
3. **Việc nền chạy lại.** Có `job_id`; ngắt hay hủy ở biên lô, chạy lại tiếp được hoặc từ đầu mà kết quả như nhau (`op.cancelled` khi hủy). Ví dụ: hủy sau 100 Doc trong 250 → chạy lại ra đủ 250.
4. **Sau dựng, bên nhận bắt kịp.** Con trỏ `search` đặt ở đầu sự kiện tại mốc đọc lúc dựng; sự kiện đến trong lúc dựng được xử lý sau. Ví dụ: mốc đọc 41, trong lúc dựng commit 42 → sau dựng bộ chạy nền xử lý 42, tìm thấy chữ của 42.
5. **Quyền và phạm vi không đổi.** Dựng lại giữ cách ẩn nguồn của mô-đun tắt (đã có), kết quả chỉ ở bản chính hoặc đích được chỉ định. Ví dụ: Wiki tắt → dòng vẫn có trong chỉ mục, không hiện ở kết quả.
6. **Lỗi hệ tệp giữ nguyên dữ liệu và thế hệ chỉ mục cũ.** Đầy ổ hoặc khóa khi dựng → báo lỗi theo P-A23, dùng lịch lỗi P-A21 để kiểm. Ví dụ: ổ đầy ở byte 400 của tệp tạm → tệp tạm bị dọn, dữ liệu chỉ mục cũ nguyên. Với chỉ mục đã checkpoint trước khi lấy mốc so sánh, byte tệp đích giữ nguyên. Nếu chỉ mục cũ có WAL chứa commit, checkpoint có thể chuyển trang đã commit vào tệp chính. Ca này đối chiếu dữ liệu, thế hệ và con trỏ trước/sau lỗi.

## Bảng ca

| # | Tình huống | Kết quả bắt buộc |
|---|---|---|
| 1 | Xóa `index.sqlite3`, mở kho, dựng lại | Tìm thấy mọi Doc; thế hệ mới |
| 2 | Index mang ID kho khác | Dựng lại; không dùng kết quả cũ |
| 3 | `analyzer_version` cũ | Dựng lại bằng quy tắc mới |
| 4 | Ngắt giữa lúc dựng | Chỉ mục cũ còn dùng được (hoặc báo đang cập nhật nếu cũ hỏng); không nửa vời |
| 5 | Hủy sau 100 trong 250 Doc | `op.cancelled`; chạy lại ra đủ 250 |
| 6 | Commit mốc 42 trong lúc dựng ở mốc 41, kể cả qua điểm gọi sau đăng ký | Xác nhận snapshot 41, bộ chạy C11 xử lý 42; tìm đúng revision ở 42 và hết cập nhật |
| 7 | Wiki tắt, có hồ sơ | Dòng có trong chỉ mục; ẩn khỏi kết quả |
| 8 | Đầy ổ khi ghi tệp tạm (**P-A21**) | P-A21 tiêm Win32 112 ở byte 400, trả `io.disk_full`; `SQLITE_FULL` thật trả `db.disk_full`. Chỉ mục cũ nguyên; tệp tạm dọn |
| 9 | Khóa chia sẻ ở bước đổi tên công bố, hết thử lại (**P-A21**, ngân sách **P-A23**) | `op.timeout`; thế hệ, con trỏ, kết quả cũ giữ nguyên |
| 10 | Bản làm việc hợp lệ có ID kho và chưa có thế hệ Index hợp lệ sau đăng ký | Nhận `job_id`, bắt đầu dựng và `search_status.updating = true`; ca phục hồi từ gói thật do P-B24 nối và kiểm |
| 11 | Hai lệnh dựng lại gửi liên tiếp | Một lượt chạy; lượt hai nhận lại `job_id` đang chạy |
| 12 | `search_query` trong lúc dựng | `search_status.updating = true`; `search_query` chỉ trả kết quả của thế hệ đã công bố, hoặc rỗng nếu thế hệ cũ hỏng, thiếu hay sai ID kho |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` (dựng lại, trạng thái, khóa công bố và bộ thử; dùng lại đường chiếu ở `index.rs`). Phần mở rộng N1 giới hạn ở `n1_vault/storage/mod.rs`, `n1_vault/storage/writer.rs`, `n1_vault/storage/tests.rs` hoặc `n1_vault/storage/tests/` cho vòng đời Index, và `n1_vault/jobs.rs` cùng `n1_vault/storage/tests/jobs.rs` cho tiến độ việc tính ngoài giao dịch. N1 giữ quyền mở/đóng kết nối và thay tệp, N5 giữ sổ bộ chiếu, thế hệ và nội dung chỉ mục. `src-tauri/`, `app/` và migration thuộc các phiếu tương ứng.

## Đã chốt (13/12, sau duyệt kế hoạch #189)

- **Vòng đời Index (MHT-02/05).** Index thiếu, sai ID kho hoặc hỏng trong kho do Lilikan quản lý đi qua đường dựng lại. Workspace và Journal vẫn mở khi chỉ Index hỏng. Lỗi quyền, khóa hoặc hết chỗ giữ mã tương ứng. Dựng và kiểm tệp tạm cùng thư mục, commit, checkpoint và đóng hết kết nối tệp tạm. Khi công bố, dùng khóa N5 chung của C11 và quyền truy cập Index độc quyền của N1. Đợi các lượt đang dùng Index xong, kiểm lại ID và thế hệ, checkpoint nếu Index cũ còn dùng được, đóng writer và xử lý WAL/SHM trước thao tác thay tệp nguyên tử. Sau khi thay thành công, mở kết nối tới thế hệ mới. Nếu thay thất bại, mở lại thế hệ cũ còn dùng được. Ví dụ: 42 dựng trên snapshot đã chọn, 43 đã công bố → bỏ 42, giữ 43 và con trỏ. Sau công bố mới xác nhận con trỏ; nếu bị ngắt giữa hai bước, lần mở lại hòa giải hoặc chiếu lại từ mốc còn chờ.
- **Việc nền.** Tính và ghi các lô dựng ở ngoài giao dịch ghi Workspace. Dùng các giao dịch Workspace ngắn để nhận việc, ghi số mục đã dựng, kết cục và xác nhận sau công bố. Giữ cách chạy giao dịch của các ca dùng `run_job` hiện có. Hai yêu cầu cùng kho trong lúc dựng nhận cùng `job_id`. Ví dụ: kết thúc lô 100/250, Doc khác vẫn lưu được; hủy ở biên lô trả `op.cancelled`, dọn tệp tạm, con trỏ cũ còn nguyên. Lần thử dựng lại từ đầu ghi tiến độ 0 trước lô đầu, chạy đủ 250.
- **Trạng thái và điểm gọi.** Ca 12 đọc `search_status.updating`; `search_query` giữ hợp đồng kết quả. Ví dụ: con trỏ và đầu sự kiện cùng 41, đang dựng thủ công thế hệ 42 → `updating = true`, truy vấn chỉ thấy thế hệ 41 còn dùng được. C13 cung cấp điểm gọi lõi sau khi có ID kho bền. Ca 10 thử Workspace hợp lệ với Index thiếu hoặc lược đồ Index trống chưa có `search_meta`. P-B24 gọi điểm đó sau đăng ký kho phục hồi thành công từ P-A17 và kiểm ca thật. Lệnh tìm qua Tauri thuộc P-B29.
- **Khóa chia sẻ (MHT-10).** Ca 9 dùng hàm thử lại P-A23 cho đúng thao tác thay tệp: 32/33 thử tới giới hạn số lượt hoặc 3.000 ms, chạm giới hạn trước thì dừng. Ví dụ: hai lỗi 32 rồi thành công tại 300 ms → công bố đúng một lần; khóa hết ngân sách → `op.timeout`, giữ thế hệ cũ và con trỏ.

## Hợp đồng

Không đổi: lệnh `search_index_rebuild` (trả `job_id`) đã có; lỗi `op.cancelled`, `io.disk_full`, `io.permission` đã có.

## Dữ liệu

Không migration. Ghi `index.sqlite3` qua tệp tạm; ghi `op_jobs`.

## Miền hỗ trợ

- Trong miền: kho cỡ tiểu thuyết (N7: đo hiệu năng ở đợt 5, không tự đặt số); chỉ mục trên ổ cục bộ.
- **Ngoài miền:** kho rất lớn và đo thời gian dựng (đợt 5); chỉ mục trong thư mục đồng bộ (MHT-09); tắt tìm theo phạm vi.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2)
- [x] Dựng lại ở tệp tạm, công bố theo thế hệ (ca 1–4)
- [x] Việc nền: hủy, chạy lại, một lượt (ca 5, 11)
- [x] Bắt kịp, ẩn nguồn, lỗi hệ tệp (ca 6–9, 12)
- [x] Lập chỉ mục sau dựng kho (ca 10); ghi Bàn giao

## Nghiệm thu

- [x] 12 ca có bộ thử. Ca 6 đồng bộ giữ làm hồi quy. Ca 6 sau đăng ký và các ca còn lại đi qua đúng biên và đỏ trước khi sửa
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh
  - Không tick lúc đóng phiếu; PR đã gộp vào `main` sau khi CI chạy, không đối chiếu lại từng lượt (rà 16/12).

## Không làm

Nối phục hồi qua Tauri (P-B24); lệnh tìm qua Tauri (P-B29); tìm mới (P-C12); dựng kho (P-A17); bộ chạy nền sau ghi (P-C11).

## Bàn giao

- **Đã đọc** 6/6 mục bước sửa góp ý + 5/5 mục phiếu. Đọc thêm báo cáo vòng 2 và quyết định TL #189, đường ghi và công bố ở N1, bộ thử lỗi N5, mã lỗi và ánh xạ P-A23 để đối chiếu quyền ghi hiệu lực.
- **Đã xong** B2 kiểm quyền ghi bằng cách mở chính tệp đích dưới khóa Index, đóng handle kiểm trước checkpoint và đổi tên. Từ chối quyền trả `io.permission`, giữ thế hệ, con trỏ, byte và kết quả cũ. Ca kề phủ `0444`, kho chỉ đọc và cấp lại quyền để dựng đến mốc mới. TL đã xác nhận B1 bắt kịp qua C11 sau khi nhả khóa dựng.
- **Kiểm** `cargo test --locked -p lilikan-core p_c13_round_two_denies_effective_index_write_with_open_writer` đỏ trên nền đã rebase `b5eff34` với bộ thử `fe84579`: mở ghi mới bị từ chối nhưng lượt dựng đổi tên một lần và đổi snapshot Index. Sau sửa 54 ca N5 đạt. Bộ kiểm Rust, SQLite, hợp đồng, gói mẫu, tools và ba lệnh app đạt cục bộ. CI xem trên PR.
- **Còn mở** P-B24 gọi `start_search_after_restore(&index, limit, now)` sau đăng ký và kiểm luồng phục hồi thật. Bên nối dựng dùng `start_search_rebuild`, `Vault::job_status` và `cancel_search_rebuild`. Bên nối tìm đọc `search_status.updating`.
- **Tiêu hao** 5 phiên. Hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh chưa có số đo.

**Câu hỏi cho chủ dự án**

TL đã chốt MHT-02. Tệp có schema mà mất `application_id` trả `io.unreadable` và giữ byte. Mở rộng miền cần bằng chứng sở hữu gắn với tệp. [Rà soát TL vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/189#issuecomment-7668762185)
