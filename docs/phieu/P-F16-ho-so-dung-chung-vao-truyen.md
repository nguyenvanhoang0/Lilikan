# P-F16 · Hồ sơ Dùng chung đưa được vào Truyện, và hồ sơ đặt nhầm Truyện sửa được

- **Tạo lúc** 2026-12-29 22:50 (UTC+07:00)
- **Ảnh hưởng đến** Wiki.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 22:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2212-ho-so-wiki.md), MD-33. Lõi đã có `reference_profile`, `unreference_profile`, `copy_profile`, chưa có lệnh. TL sửa 30/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0130.md), mục 3.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md) đã gộp #1249) ([P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) đã gộp #1314); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F16`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/scope.rs` | dòng 1–119 | 1–119 | 515 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/copy.rs` | dòng 1–120 | 1–120 | 426 |
| 3 | `docs/phieu/P-F12-dung-y-cua-thu-vien-trong-truyen.md` | dòng 24–50 | 24–50 | 466 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 735–739 | 735–739 | 385 |
| 5 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 64–74 | 64–74 | 95 |

## Mục tiêu

Ông Sáu ở Dùng chung. Trong ⋯ của hồ sơ chọn «Dùng trong Truyện…», chọn «Bến cũ»: tab Wiki của Bến cũ có Ông Sáu, vẫn một hồ sơ. Lập nhầm mười hồ sơ vào Truyện A thì chọn «Sao chép sang Truyện…» từng cái, app mời Lưu trữ bản cũ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Dùng trong Truyện, kể cả Truyện chưa có Chương | hiện ở danh sách, tìm được, có nhãn «Dùng chung» |
| 2 | Thôi dùng trong Truyện khi còn nơi trỏ tới | hộp nêu còn bao nhiêu chỗ; lõi từ chối thì nói vì sao |
| 3 | Sao chép sang Truyện khác | hồ sơ mới có tên, tên khác, nhãn, trường, bài viết, «Sao chép từ…»; phần lõi phải bỏ (tham chiếu tới hồ sơ của Truyện cũ, trường khác kiểu) nêu tên từng cái **trước** câu hỏi Lưu trữ bản cũ, nút chọn sẵn là «Giữ bản cũ» |
| 4 | Đầu hồ sơ Dùng chung | «Đang dùng ở 3 Truyện», bấm thì ra danh sách |
| 5 | Truyện đích tắt Wiki; hồ sơ ở Lưu trữ; đã dùng ở Truyện đó | mờ kèm lý do |
| 6 | Mất phản hồi, gửi lại cùng `op_id` | một quan hệ, một bản sao; không còn danh sách phần đã bỏ thì nói «chưa rõ có phần nào không chép được», chọn sẵn giữ |
| 7 | Kho chỉ đọc | mờ kèm lý do |

## Phạm vi sửa

`src-tauri/src/wiki.rs` và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh, phiếu cho phép); `crates/lilikan-core/src/modules/m02_wiki/` (biên nhận `op_id`); `app/src/lib/bridge/`, `app/src/lib/features/wiki-browse/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- Chép bài viết của mục là việc của [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md); trước đó `copy_profile` từ chối hồ sơ có bài.
- Ba lệnh `wiki_profile_share`, `wiki_profile_unshare`, `wiki_profile_copy`, theo khuôn [P-F12](P-F12-dung-y-cua-thu-vien-trong-truyen.md), dùng chung hộp chọn Truyện.
- Nơi chứa mặc định khi tạo từ Thư viện nêu rõ ngay ở hộp tạo và đổi được trước khi lưu ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md) đã có ô này).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** dời hồ sơ mà giữ ID; chép nhiều hồ sơ một lượt; quan hệ và dữ kiện của hồ sơ đi theo bản sao.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3 qua lệnh thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Gộp hồ sơ ([P-E30](P-E30-noi-gop-ho-so-wiki.md)).

## Bàn giao

Điền trước khi mở PR.
