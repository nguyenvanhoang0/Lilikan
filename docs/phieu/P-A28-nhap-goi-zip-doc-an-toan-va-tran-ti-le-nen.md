# P-A28 · Nhập gói ZIP: đọc theo luồng và kiểm giới hạn

- **Tạo lúc** 2026-12-14 22:05 (UTC+07:00)
- **Ảnh hưởng đến** [P-A18](P-A18-nhap-goi-co-xem-truoc.md) (chỉ nhận gói thư mục), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) (hộp chọn tệp có thể nhận `.zip` sau phiếu này), `docs/quy-trinh/mien-ho-tro.md` MHT-13, `docs/phieu/README.md`
- **Bản sửa của** Tách từ [P-A18](P-A18-nhap-goi-co-xem-truoc.md) (quyết định TL 14/12 tối, trả lời câu hỏi ở #233).

- **Làn** A · **Bước** Đợt 2 (2c) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N9) · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** [P-A18](P-A18-nhap-goi-co-xem-truoc.md); **Mở khóa** — (không phiếu nào chờ; P-B24 chỉ mở hộp chọn `.zip` khi phiếu này gộp)

> 17 §7.2 chỉ nói gói thư mục «có thể đóng ZIP khi cần gửi hoặc chuyển máy». P-A15 tạo thư mục, chưa phiếu nào tạo ZIP, nên P-A18 chỉ nhận thư mục. Phiếu này cho kiểm và xem trước đọc được cả gói đã đóng ZIP, giữ chữ ký `vault_import_preview(&Vault, &Path, &CodecRegistry)`. Ghi ZIP khi xuất không thuộc phiếu này.

## Mục lục đọc

**4 mục · khoảng 3.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A28`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.2. Định dạng gói theo lô | 584–629 | 667 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 644–661 | 725 |
| 3 | `docs/phieu/P-A18-nhap-goi-co-xem-truoc.md` | Bất biến | 26–33 | 225 |
| 4 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 23–40 | 2.109 |

Ngoài bảng: Bàn giao của P-A18 sau khi gộp (chữ ký hàm xem trước, cách bộ kiểm đường dẫn và trần đọc gói thư mục, không mở lại mã); `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` `[goi]`.

## Mục tiêu

Cho bước kiểm và xem trước của P-A18 đọc gói ZIP theo luồng, không giải nén ra đĩa, qua cùng bộ kiểm manifest, hash, đường dẫn và trần như gói thư mục, cộng trần tỷ lệ nén. Kiểm bằng: một gói ZIP và gói thư mục cùng nội dung cho hai bản xem trước giống hệt, `workspace.sqlite3` giữ nguyên byte.

Phiếu này chỉ kiểm tra đầu vào và từ chối gói không hợp lệ, để bước nhập không đọc quá giới hạn đã công bố. Mẫu thử do bộ thử tự sinh, nhỏ (vài KiB, trần thử vài chục byte); không tái hiện khai thác, không có tải trọng, không giải nén ra đĩa.

## Bất biến

1. **Kiểm danh sách mục trước khi đọc byte nào.** Mọi tên mục đọc từ thư mục trung tâm của ZIP và đi qua **đúng bộ kiểm đường dẫn của P-A18** (Bất biến 5), không viết lại quy tắc. Ví dụ: một tên mục không hợp lệ theo bộ kiểm đó → từ chối, chẩn đoán nêu đúng tên mục, chưa mở byte của mục nào.
2. **Trần tính trên byte thực đọc, không tin kích thước khai báo.** Tổng byte giải nén, số mục và tỷ lệ (byte giải nén thực đọc ÷ kích thước tệp ZIP) dùng ba tham số `[goi] giai_nen_*` (8 GiB, 100.000, 20:1). Vượt trần nào thì dừng ngay ở trần đó, `io.unreadable` với `detail.reason = "limit"`, chưa dựng vùng tạm. Ví dụ: kích thước khai báo của mục lệch kích thước thực và byte thực đọc vượt trần → dừng ở byte thứ trần cộng một, không đợi hết mục.
3. **ZIP và thư mục cùng nội dung cho cùng kết quả.** Cùng bản xem trước, cùng mã lỗi cho cùng lỗi gói (hash sai, thiếu ảnh, `format_version` mới hơn, bảng mã cũ). Ví dụ: bỏ một ảnh khỏi ZIP → `io.unreadable` giống bỏ ảnh khỏi thư mục.
4. **Chỉ nhận ZIP đọc được theo luồng.** Tên mục UTF-8 (cờ UTF-8 hoặc thuần ASCII); mục mã hóa, nhiều đĩa hoặc phương pháp nén lạ thì `io.unreadable`. ZIP64 hợp lệ vẫn qua. Ví dụ: tên mục có byte cao không đặt cờ UTF-8 → `io.unreadable`, không đoán bảng mã.

## Bảng ca

| # | Thao tác | Biên / sự kiện | Kết quả bắt buộc |
|---|---|---|---|
| 1 | Xem trước ZIP sạch, đối chứng thư mục cùng nội dung | không ngắt | Hai bản xem trước giống hệt; kho không đổi byte |
| 2 | Một tên mục không hợp lệ theo bộ kiểm đường dẫn của P-A18 (một mẫu cho mỗi loại tên bị từ chối ở đó), kèm ZIP hợp lệ cùng nội dung làm đối chứng | duyệt danh sách mục | Từ chối cùng kết quả như gói thư mục, nêu đúng mục, chưa mở byte nào; đối chứng qua |
| 3 | Kích thước khai báo lệch kích thước thực, byte thực đọc ở trần và trần cộng một (trần thử nhỏ) | đúng trần và vượt trần | Bằng trần qua; trần cộng một dừng ngay ở byte đó; chưa tạo vùng tạm |
| 4 | Gói có tỷ lệ nén đúng trần và trên trần (mẫu nhỏ, tham số thử thay cho 20:1) | đúng trần và vượt | Bằng trần qua; vượt dừng, `reason = "limit"` |
| 5 | Số mục vượt trần (trần thử nhỏ) | trần và trần cộng một | Vượt dừng trước khi đọc mục nào |
| 6 | ZIP ghi bản ghi ZIP64 (ép cờ, mẫu nhỏ) | không ngắt | Qua; bản xem trước như ca 1 |
| 7 | Tên mục byte cao không có cờ UTF-8, kèm tên UTF-8 NFC và NFD hợp lệ làm đối chứng | duyệt danh sách mục | Tên không cờ → `io.unreadable`; NFC và NFD giữ nguyên byte tên |
| 8 | ZIP mã hóa hoặc phương pháp nén lạ | duyệt danh sách mục | `io.unreadable` |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (thêm tệp đọc ZIP; chỗ chọn nguồn thư mục hay ZIP theo đường dẫn là điểm nối chung với P-A18, ghi lý do trong PR) và bộ thử; `package/` chỉ khi phải mở điểm đọc chung cho cả hai nguồn, ghi lý do. Thư viện đọc ZIP: lượt làm đầu được thêm vào `[workspace.dependencies]` kèm `Cargo.lock`, chọn crate đọc theo luồng và kiểm CRC, ghi lý do trong PR. Không chạm `src-tauri/`, `app/`, migration.

## Hợp đồng

Không đổi: lệnh `vault_import_preview` đã có; lỗi `io.unreadable`, `io.legacy_encoding`, `vault.format_newer` đã có.

## Dữ liệu

Không migration. Không ghi bảng nào.

## Miền hỗ trợ

- Trong miền: gói định dạng phiên bản 2 đóng ZIP, tên mục UTF-8 hoặc ASCII; ZIP64; tiếng Việt Unicode hợp lệ.
- **Ngoài miền:** ZIP mã hóa, nhiều đĩa, nén lạ; tạo ZIP khi xuất (phiếu nhập xuất); các định dạng nén khác (`.7z`, `.rar`, `.tar`); gói phiên bản cũ hoặc mới (báo, không ghi); TCVN3, VNI-Windows (phát hiện và báo, MHT-13).
- **Còn mở cho kế hoạch:** gói nhỏ nén tốt có thể vượt 20:1 mà vô hại (một lô JSON lặp nhiều). Người làm đề xuất ở kế hoạch cách đo (ví dụ chỉ xét tỷ lệ khi byte giải nén vượt một sàn), TL chốt khi duyệt kế hoạch và thêm tham số vào `tham_so_mac_dinh.toml` nếu cần. Không tự đặt số.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2): bất biến, ca đỏ ứng 8 ca, chỗ nghi ngờ, đề xuất cách đo tỷ lệ
- [x] Kiểm danh sách mục và đọc theo luồng (ca 1, 2, 6, 7, 8)
- [x] Trần byte, số mục, tỷ lệ (ca 3–5)
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] 8 ca có bộ thử, đỏ trước khi sửa
- [x] `workspace.sqlite3` giữ nguyên byte sau mọi ca xem trước; không tạo thư mục tạm
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Ghi ZIP khi xuất; dựng vùng tạm, hòa giải, ghi dữ liệu (P-A25); thử lại, hủy, dọn (P-A26); hộp chọn tệp `.zip` và lệnh Tauri (P-B24); đổi chữ ký hàm xem trước; định dạng nén khác.

## Bàn giao

- **Đã đọc** 6/6 mục bước `sua-gop-y` + 4/4 mục phiếu. Ngoài mục lục: `package/reader.rs`, `import/` (sửa trực tiếp; `staging.rs` của P-A25 gọi `check_directory`), mã crate `zip` 9.7.
- **Đã xong** Bộ đọc ZIP ở `import/archive.rs`; `package/` thêm `EntrySource` cho bộ đọc chung. Vòng 1: bốn lỗi Chặn sửa sau ca đỏ. Vòng 2: ca đỏ ở `77e8724` (`cargo test -p lilikan-core --lib import::tests::zip_cases`): tên trùng hệt ra «ZIP central directory location mismatch», ca chỉ khác hoa thường đã lập chỉ mục 3 mục. Bản sửa ở commit kế, 29/29 ca `import` xanh.
- **Bất biến** (1) Lượt duyệt chạy trên danh sách thô có trần, trước khi crate lập chỉ mục. Lượt này kiểm số mục (đọc từ bản ghi cuối, cả ZIP64), tên, cờ UTF-8, mã hóa, phương pháp nén, tên trùng hệt hoặc chỉ khác hoa thường (nêu cả hai). Crate chỉ lập chỉ mục danh sách đã qua, rồi kiểm nhất quán (vị trí, số mục, tên bị thay, symlink). Thư mục tường minh phải là cha của tệp kê khai, kiểm sau manifest, trước nội dung khác. (2) Trần trên byte thực đọc, kể cả lượt dò bảng mã cũ (giữ `limit`).
- **Điều kiện TL ở kế hoạch** Ca 3 dùng ZIP thật, kích thước khai báo bằng 1; mã tự giải nén luồng thô và tự kiểm CRC-32 vì crate chặn ở kích thước khai báo. Mẫu ca 6 và 7 tự kiểm `PK\x06\x06` và bit 11. Bộ đếm lượt mở nằm ở `ZipSource::open`.
- **Quyết định TL** ([sau kế hoạch](https://github.com/nguyenvanhoang0/Lilikan/pull/252#issuecomment-7729426856)): tỷ lệ 20:1 áp cả gói nhỏ, không sàn; tệp và thư mục ngoài kê khai bị từ chối; tên trùng bị từ chối, nêu cả hai tên.
- **Kiểm** fmt, clippy, bốn bộ kiểm Python đạt. `cargo test --no-fail-fast` qua hết, kể cả B16 và `import_package`, trừ 3 ca `n5_search` (P-C13) vì máy phiên chạy uid 0. CI Windows trên `6bb59f4` hỏng B16 ở lần đầu, chạy lại xanh; PR không chạm `diagnostics`.
- **Còn mở** CI Windows trên head mới và duyệt vòng 3.
- **Tiêu hao** 4 phiên. Không có số đo hạn mức 5 giờ; ngữ cảnh cao nhất khoảng 175k.
