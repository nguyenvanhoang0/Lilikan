# P-G33 · Lấy lại Quyển vừa cất: hồ sơ, ý tưởng, cảnh dự kiến về lại Quyển (lõi)

- **Tạo lúc** 2026-12-30 14:30 (UTC+07:00)
- **Ảnh hưởng đến** Lưu trữ, Wiki, Ý tưởng, Timeline.
- **Bản sửa của** Không có. Câu hỏi 1 của [đối chiếu mục đích 30/12 13:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1311-luu-tru-xoa.md). Chủ dự án chốt 30/12 14:09 theo đề xuất, thay Bất biến 4 (câu cuối) của [P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md) và ca 6 của [P-A32](P-A32-diem-noi-vong-doi-quyen.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N2) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A32](P-A32-diem-noi-vong-doi-quyen.md), [P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md), [P-M87](P-M87-ho-so-wiki-theo-quyen.md) đã gộp); **Mở khóa** [P-A95](P-A95-hai-lua-chon-khi-xoa-luu-tru-quyen.md)

## Mục lục đọc

**5 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G33`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 1–108 | 1–108 | 490 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/volume_undo.rs` | dòng 1–120 | 1–120 | 402 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/volume_lifecycle.rs` | dòng 15–130 | 15–130 | 387 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/placement.rs` | dòng 120–214 | 120–214 | 327 |
| 5 | `crates/lilikan-core/src/modules/m01_idea/placement.rs` | dòng 80–160 | 80–160 | 283 |

## Mục tiêu

Quyển 2 có sáu Chương, hai hồ sơ riêng, ba ý, bốn cảnh dự kiến. Bấm nhầm «Lưu trữ cả Quyển» rồi Hoàn tác, hoặc tuần sau vào Lưu trữ khôi phục: mọi thứ đứng lại đúng Quyển 2. Nay chỉ Chương và bản thảo về, còn hồ sơ, ý, cảnh dự kiến nằm lại ở Truyện.

## Bất biến

1. Lúc Quyển đang ở Lưu trữ, hồ sơ, ý, cảnh dự kiến của nó vẫn dùng được ở Truyện, như nay.
2. Lấy lại Quyển thì chỉ trả những mục **chưa bị dời tiếp**; mục tác giả đã đưa sang chỗ khác giữ chỗ mới.
3. Mỗi lượt trả đúng các mục do **lượt cất đó** dời, không trả mục của lượt khác.
4. Lấy lại Quyển và trả mục nằm trong một giao dịch.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, Hoàn tác ngay; khôi phục sau khi mở lại kho | như Mục tiêu; cảnh giữ khóa xếp và Arc |
| 2 | Trong lúc cất, một cảnh dời sang Quyển 3, một ý đưa vào Lưu trữ | cảnh ở lại Quyển 3; ý về Quyển 2, vẫn ở Lưu trữ |
| 3 | Một cảnh được gắn vào Chương trong lúc cất, nên không còn là dự kiến | giữ chỗ mới |
| 4 | Cất, lấy lại, cất lần hai, lấy lại | mỗi lượt đúng tập của nó |
| 5 | Kho cũ: Quyển cất trước phiếu này | trả được nếu lịch sử lượt đó còn ghi mục đã dời; không còn thì như nay, không lỗi |
| 6 | Sao lưu, phục hồi khi Quyển đang ở Lưu trữ, rồi khôi phục | gói không mang lịch sử cấu trúc: Quyển và Chương về, ba loại kia ở Truyện; không lỗi |
| 7 | Timeline hay Wiki đang tắt | vẫn trả về Quyển |
| 8 | Gửi lại cùng `op_id`; một điểm nối trả lỗi | một lượt; cả lượt quay lui |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/`; điểm nối vòng đời Quyển ở `m01_idea/`, `m02_wiki/`, `m04_tl/`; bộ thử; `app/src/lib/features/archive/vi.json` (bỏ vế «Hoàn tác không đưa chúng về lại Quyển»). Ghi một dòng trỏ sang phiếu này ở P-A32, P-A60. Không migration, không lệnh mới.

## Hợp đồng

- Dùng lại đường của hoàn tác xóa Quyển: lượt cất ghi mục đã dời vào lịch sử cấu trúc, `VolumeLifecycleAction` có thêm một hành động trả về khi khôi phục.
- Nay lượt cất đã ghi đủ mục đã dời hay chưa: kiểm trước khi viết, ghi ở thân PR.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** chọn cho mục đi theo vào Lưu trữ (P-A95).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đỏ ở cả ba mô-đun trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hộp Lưu trữ.

## Bàn giao

Điền trước khi mở PR.
