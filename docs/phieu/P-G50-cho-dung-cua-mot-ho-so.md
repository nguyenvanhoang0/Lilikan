# P-G50 · Hồ sơ Wiki cho biết đang được dùng ở đâu

- **Tạo lúc** 2026-12-31 07:05 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, Quan hệ, Mệnh đề, Dữ kiện theo mốc.
- **Bản sửa của** Không có. Câu 1 của lượt duyệt [#1568](https://github.com/nguyenvanhoang0/Lilikan/pull/1568) (P-E30): phiếu đó cấm sửa Rust nên chưa vẽ được thẻ «Đang được dùng».

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E30](P-E30-noi-gop-ho-so-wiki.md); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G50`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle/preview.rs` | dòng 1–160 | 1–160 | 897 |
| 2 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 1–178 | 1–178 | 911 |
| 3 | `docs/phieu/P-F29-ho-so-nhac-toi-o-chuong-nao.md` | dòng 20–60 | 20–60 | 599 |

## Mục tiêu

Mở hồ sơ Ông Sáu: thẻ «Đang được dùng» ghi «14 chỗ trong 6 Chương · 3 quan hệ · 2 mệnh đề · 5 dữ kiện». Bấm «3 quan hệ» thì thấy từng quan hệ, bấm một dòng thì mở đúng chỗ. Trước khi cất hay gộp một hồ sơ, tác giả biết việc đó chạm những gì.

## Bất biến

1. Số ở thẻ bằng số dòng khi mở nhóm đó.
2. Số khớp với `wiki_merge_preview` của cùng hồ sơ: dùng chung hàm đếm, không viết phép đếm thứ hai.
3. Chỉ đọc; không mô-đun nào đọc bảng của mô-đun khác: mỗi mô-đun trả phần của mình qua `contracts/`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Hồ sơ chưa dùng ở đâu | thẻ ghi «Chưa dùng ở đâu», không có nhóm trống |
| 3 | Công cụ của một nhóm đang tắt | nhóm vẫn đếm, ghi «Quan hệ đang tắt», không mở được danh sách |
| 4 | Chỗ dùng nằm trong Chương, mệnh đề ở Lưu trữ | đếm riêng: «thêm 2 ở Lưu trữ» |
| 5 | Hồ sơ Dùng chung | đếm theo từng Truyện đang dùng |
| 6 | 5.000 chỗ | danh sách theo trang 50; thẻ dưới 200 ms, ghi số đo |
| 7 | Đọc lỗi một nhóm | báo tại nhóm đó kèm Thử lại, các nhóm khác vẫn hiện |

## Phạm vi sửa

`crates/lilikan-core/src/contracts/`, phần đọc ở `m02_wiki/`, `m03_rel/`, `m06_prop/`, `m07_facts/`, `m01_idea/` và bộ thử; `src-tauri/src/wiki.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh ở Hợp đồng, phiếu cho phép); `app/src/lib/features/wiki-browse/`, `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- `wiki_profile_uses_get` { `profile_id` } trả số theo nhóm; `wiki_profile_use_list` { `profile_id`, `group`, `cursor`, `limit` } trả từng chỗ kèm đích mở.
- Danh sách «Nhắc tới ở Chương nào» là của [P-F29](P-F29-ho-so-nhac-toi-o-chuong-nao.md): nhóm chữ trong Chương dùng lại lệnh đó khi đã gộp.
- Hộp cất hồ sơ dùng cùng số này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** gỡ từng chỗ dùng từ danh sách này.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; Bất biến 2 có ca so hai lệnh trên cùng kho.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi hộp Gộp.

## Bàn giao

Điền trước khi mở PR.
