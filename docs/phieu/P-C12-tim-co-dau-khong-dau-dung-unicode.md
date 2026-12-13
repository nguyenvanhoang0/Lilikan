# P-C12 · Tìm có dấu và không dấu đúng Unicode

- **Làn** C · **Bước** Đợt 2 (2b) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** [P-C11](P-C11-cap-nhat-fts5-sau-khi-ghi.md), P-T03, P-D05 (đã xong); **Mở khóa** P-C15, P-D04, P-B27

## Mục lục đọc

**6 mục · khoảng 4.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C12`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.8. Văn bản Unicode và tiếng Việt: bất biến và bảng ca | 478–522 | 1.725 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.2. Kho chỉ mục tách khỏi kho nghiệp vụ | 329–349 | 810 |
| 3 | `docs/phieu/P-D05-bo-chuoi-unicode-mau.md` | Mục tiêu | 20–23 | 65 |
| 4 | `docs/phieu/P-C11-cap-nhat-fts5-sau-khi-ghi.md` | Bất biến | 25–37 | 490 |
| 5 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | toàn tệp | 1–289 | 1.150 |
| 6 | `crates/lilikan-core/src/foundation/n5_search/analyzer.rs` | toàn tệp | 1–84 | 253 |

Ngoài bảng: `docs/phat-trien/sqlite/unicode_mau.json`, `docs/phat-trien/sqlite/bo_dau_mau.json` (đáp án độc lập; chỉ đọc cấu trúc), Bàn giao của P-C11 sau khi gộp.

## Mục tiêu

Truy vấn tìm theo đúng các ca Unicode của đặc tả N3: chữ Việt NFC và NFD tìm ra nhau, dấu chồng, cụm vắt qua ranh giới đoạn, ranh giới theo cụm ký tự (không cắt giữa cặp thay thế hay ZWJ), và phạm vi đúng sau khi Doc bị dời. Kiểm bằng bộ chuỗi `unicode_mau.json` (đáp án tính độc lập bằng Python) và bộ `bo_dau_mau.json`.

## Bất biến

1. **NFC và NFD tìm ra nhau.** Truy vấn và đoạn lập chỉ mục được chuẩn hóa NFC trên khóa có dấu; văn bản gốc giữ nguyên byte để hiện đoạn trích. Ví dụ: đoạn lưu `ấ` NFD, truy vấn `ấ` NFC → khớp; đoạn trích hiện NFD đúng như đã lưu.
2. **Có dấu ưu tiên.** Tìm không dấu vẫn ưu tiên kết quả khớp dấu (đã có từ P-C04). Ví dụ: truy vấn `duong` xếp `đường` sau `duong` nếu cùng điểm khác.
3. **Vị trí kết quả đổi về đoạn gốc đúng.** Offset trả cho giao diện theo đơn vị UTF-16 của đoạn gốc; đoạn trích không cắt giữa cặp thay thế, chuỗi ZWJ hay dấu chồng. Ví dụ: đoạn `👩‍💻X`, khớp `X` → offset UTF-16 5 (hai đơn vị cho 👩, một cho ZWJ, hai cho 💻); trích không tách `👩‍💻`.
4. **Cụm vắt qua ranh giới đoạn.** Cụm hai từ nằm ở cuối đoạn trước và đầu đoạn sau **không** khớp (đoạn là đơn vị tìm). Ví dụ: `Ren` cuối đoạn 1, `Nam` đầu đoạn 2, truy vấn `"Ren Nam"` → không kết quả; mỗi từ riêng vẫn tìm được.
5. **Phạm vi theo vị trí hiện hành.** Sau khi dời Doc từ Truyện A sang B (hoặc ra ngoài), kết quả theo phạm vi B, không còn ở A (cập nhật cả phạm vi đi và đến, 17 §6.2). Truy vấn kiểm đầu và phạm vi hiện hành của Doc trước khi cắt giới hạn kết quả. Ví dụ: đầu Doc đã ở B mà chỉ mục chưa bắt kịp → tìm trong A: 0; tìm trong B: 0 tới khi bắt kịp, rồi 1.
6. **Đang soạn IME không vào chỉ mục.** Chỉ mục lấy bản đã chốt đã lưu; chuỗi đang tổ hợp chưa tới lượt lưu không có trong kết quả (17 §6.8, cột đang soạn IME). Ví dụ: đang gõ `t`+`o`+`a` chưa chốt, kho lưu `to` → tìm `toa` không ra, tìm `to` ra.

## Đã chốt (13/12, TL sau duyệt kế hoạch #209)

- **Ca 2.** Vùng UTF-16 `[đầu, cuối)` tính trong Rust của N5 từ đoạn và revision gốc, không qua IPC. Nối giao diện thuộc P-B27, P-B29.
- **Ca 8.** Tìm mặc định trên tip bản chính; revision cũ đọc theo ID qua N4 sau khi đối chiếu Doc và ngữ cảnh. Tìm từ khóa trong lịch sử ngoài ca này.
- **Ca 7.** Tách làm hai, không thêm sự kiện: 7a kiểm lúc truy vấn (đầu và phạm vi hiện hành của Doc, trước giới hạn kết quả), 7b kiểm bắt kịp bằng dựng lại của P-C13 (`snapshot_targets` đọc lại đầu Doc của mọi ngữ cảnh). Fixture chuyển đầu bằng SQL vì sản phẩm chưa có thao tác dời. Cập nhật tăng dần theo sự kiện dời hai ngữ cảnh ra ngoài phiếu (xem Miền hỗ trợ), không đổi dữ liệu đã lập chỉ mục, nên không tăng phiên bản bộ phân tích.

## Bảng ca

| # | Đầu vào | Kết quả bắt buộc |
|---|---|---|
| 1 | Mọi ca của `bo_dau_mau.json` làm truy vấn | Khớp đáp án độc lập |
| 2 | Từng nhóm của `unicode_mau.json` (dấu chồng NFC/NFD, ZWJ, cặp thay thế, khoảng trắng không ngắt, biên) | Đúng đáp án trong mẫu; offset UTF-16 đúng |
| 3 | Đoạn NFD, truy vấn NFC (và ngược lại) | Khớp; đoạn trích giữ byte gốc |
| 4 | Truy vấn có khoảng trắng không ngắt hay nhiều khoảng trắng | Coi như một ranh giới từ |
| 5 | Đoạn ngắn có emoji ZWJ ở sát chỗ khớp | Trích không cắt giữa cụm |
| 6 | Cụm hai từ vắt hai đoạn | Không kết quả; từng từ vẫn tìm |
| 7a | Chuyển đầu Doc từ A sang B bằng SQL trong fixture (v0 chưa có thao tác dời), chỉ mục chưa bắt kịp | Tìm trong A: 0; tìm trong B: 0. Doc ở A vẫn có kết quả trước khi chuyển |
| 7b | Như 7a, rồi dựng lại chỉ mục bằng đường của P-C13 | Tìm trong A: 0; tìm trong B: 1, cùng ID Doc và revision |
| 8 | Doc có hai nhánh, chỉ mục bản chính | Chỉ bản chính; tra bản cũ theo yêu cầu |
| 9 | Đang tổ hợp IME, chưa lưu | Không có trong kết quả (ca Node ở phiếu editor nếu cần; ca lõi: nội dung lưu quyết định) |
| 10 | Tìm trong lúc chỉ mục đang cập nhật | Kết quả từ chỉ mục đã công bố; cờ đang cập nhật bật |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` (`analyzer.rs`, `query.rs`, tệp mới nếu cần) và bộ thử; đọc `unicode_mau.json` làm đáp án. Không chạm `src-tauri/`, `app/`, migration, bộ chạy nền của P-C11.

## Hợp đồng

Không đổi: lệnh `search_query`, `search_status` đã có; `[tim] phien_ban_bo_phan_tich`: nếu đổi quy tắc chỉ mục (ví dụ thêm chuẩn hóa) thì tăng phiên bản này theo quy tắc đã ghi; việc tăng cần PR TL sửa `tham_so_mac_dinh.toml` trước, không tự sửa. **Quyết định TL (13/12):** mở kế hoạch với `analyzer_version = 1`. Bộ phân tích v1 đã ghi NFC cho cột có dấu, bỏ dấu theo bộ mẫu v1 cho cột không dấu và dùng tokenizer hiện hành. Giữ v1 khi chỉ đổi truy vấn, chọn kết quả hoặc lấy đoạn trích và offset từ văn bản gốc mà các dòng đã lập chỉ mục vẫn dùng được. Ví dụ trong miền: đoạn lưu `ấ` dạng NFD (ba đơn vị UTF-16) đang có khóa NFC `ấ`. Lấy lại đoạn trích NFD và offset trên ba đơn vị của nguồn vẫn dùng thế hệ chỉ mục v1.

Trong kế hoạch, đối chiếu ca 1–10 với đầu ra lập chỉ mục của v1. Nếu một ca cần đổi văn bản ghi vào hai cột FTS, quy tắc tokenizer hoặc cách chia đoạn được ghi vào chỉ mục, nêu ca đó và xin PR TL trước khi sửa phần ghi. Ví dụ: tách một dòng FTS v1 thành hai dòng theo ranh giới đoạn sẽ đổi kết quả truy vấn cụm trên chỉ mục cũ. PR TL chốt phạm vi và giá trị mới trước, người làm kiểm đường dựng lại từ chỉ mục v1 bằng cơ chế P-C13. Dữ liệu dẫn xuất từ bản phát triển cũ áp dụng MHT-02.

## Dữ liệu

Không migration. Chỉ mục dựng lại khi `analyzer_version` đổi (đã có).

## Miền hỗ trợ

- Trong miền: tiếng Việt NFC và NFD, dấu chồng, emoji ZWJ, cặp thay thế, khoảng trắng không ngắt (MHT của N3, P-T03).
- **Ngoài miền:** cập nhật tăng dần theo sự kiện dời Doc giữa hai Truyện: v0 chưa có thao tác sản phẩm tạo lần dời đó (`lib_chapter_move` chỉ đổi vị trí trong một Truyện, `structure.moved` mang một ngữ cảnh, bộ chiếu Doc của N5 không đăng ký sự kiện dời). Làm ở phiếu sau khi có thao tác dời. TCVN3, VNI-Windows (chỉ báo `io.legacy_encoding` khi nhập, không tìm); chữ viết không phải Latin ngoài việc khớp đúng từng ký tự; tách từ tiếng Việt theo từ điển.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2)
- [x] Ca bộ mẫu `bo_dau_mau.json` và `unicode_mau.json` làm đỏ rồi xanh (ca 1–5)
- [x] Phạm vi sau dời, bản chính, đang cập nhật (ca 7a, 7b, 8, 10)
- [x] Cụm vắt ranh giới, IME (ca 6, 9)
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] 11 ca (ca 7 gồm 7a và 7b) có bộ thử; đáp án từ tệp mẫu, không tự tính bằng chính mã Rust
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Sự kiện dời Doc giữa hai Truyện và thao tác ghi tương ứng ở N2 (phiếu sau); bộ chạy nền (P-C11); dựng lại chỉ mục theo lệnh (P-C13); mở đúng bản hoặc đoạn (P-C15); màn tìm (P-B27, P-B29).

## Bàn giao

- **Đã đọc** 12/12 mục bắt đầu + 5/5 mục tiếp tục + 6/6 mục phiếu + 1/1 mục Rust.
- **Đọc thêm** Bàn giao P-C11, quyết định #204/#213 và thảo luận #209 để chốt ranh giới. Tra hai bộ mẫu, DDL FTS5, danh mục, hợp đồng, luồng N1/N2/N4/N5 và bộ thử P-C13 để kiểm revision, điểm chặn ghi và dựng lại. Đối chiếu danh sách duyệt và độ sâu L3 trong `duyet-pr.md`.
- **Đã xong** Commit `df78cbb` lấy đoạn Doc từ revision gốc và ánh xạ vùng khớp FTS5 về biên cụm UTF-16 trong Rust. Chỉ mục v1 dùng lại được. Đủ 11 ô Bảng ca. Ca 7a kiểm A=0/B=0 khi Index còn trễ và lọc trước giới hạn. Ca 7b dựng qua P-C13 rồi kiểm B có đúng ID Doc và revision. Ca 8 đọc bản cũ theo ID qua N4.
- **Kiểm** Ca 2–3 đỏ trên mã cũ vì đoạn NFD 6 byte bị trả thành 4 byte NFC. Ca 7a/7b xanh trên mã cũ sau quyết định #213, giữ làm hồi quy. N5 đạt 68 ca. Rust toàn workspace, SQLite, hợp đồng, các `tools/check_*.py` và ba lệnh app đạt. CI xem trên PR.
- **Còn mở** Duyệt vòng 1 trên #209. P-C15 dùng vùng UTF-16, P-B27/P-B29 nối giao diện. Thao tác dời liên Truyện và cập nhật tăng dần theo sự kiện theo quyết định #213 thuộc phiếu sau.
- **Tiêu hao** Hai phiên. Không có số đo hạn mức 5 giờ và đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Khi các lượt khớp cụm chồng nhau, P-C12 dùng vùng tô sáng đầu tiên do FTS5 gộp. Ví dụ, tìm `a a` trong `a a a` trả `[0,5)`. P-C15 có cần biên riêng của từng lượt khớp không?
