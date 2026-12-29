# P-F11 · «Ghi ý»: gõ được ngay, lỡ đóng không mất chữ, mở được từ mọi màn

- **Tạo lúc** 2026-12-29 21:50 (UTC+07:00)
- **Ảnh hưởng đến** trang Ý tưởng, mọi hộp có ô nhập, vỏ app.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 21:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2112-y-tuong.md), MD-23, MD-24, MD-28; TL đã đọc mã, đúng. **Làm sớm:** lỡ bấm Esc là mất cả đoạn đang ghi. Thêm ca 4b theo câu 2 của [#1249](https://github.com/nguyenvanhoang0/Lilikan/pull/1249) (TL 30/12).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E06](P-E06-noi-dung-va-the-y-tuong.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F11`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/ui/overlay/modal.ts` | dòng 1–45 | 1–45 | 286 |
| 2 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 278–375 | 278–375 | 381 |
| 3 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 383–398 | 383–398 | 377 |
| 4 | `docs/phieu/P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md` | dòng 28–75 | 28–75 | 923 |
| 5 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 213–224 | 213–224 | 121 |

## Mục tiêu

Ý vừa đến, bấm «Ghi ý» rồi gõ luôn: chữ vào ô ngay từ chữ đầu, Ctrl+Enter là lưu. Lỡ bấm Esc thì mở lại hộp, đoạn đang ghi còn nguyên. Đang ở Timeline bấm Ctrl+Shift+I cũng ghi được, «Nơi chứa» chọn sẵn Truyện đó. Nay focus nằm ở nút ×, dấu cách đóng luôn hộp, và đóng là mất chữ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Mở «Ghi ý», gõ ngay «Hạnh giấu», cả bằng Telex | đủ chữ trong ô |
| 2 | Esc, ×, bấm ra ngoài khi có chữ; mở lại | chữ và «Nơi chứa» còn; hộp ghi «Đoạn ghi dở lúc trước» |
| 3 | Nút «Hủy» | bỏ chữ |
| 4 | Lưu xong; lưu lỗi | ô trống ở lần mở sau; chữ còn, gửi lại cùng `op_id` |
| 4b | Mất phản hồi, gửi lại, lần này kho bận, gửi lại nữa | vẫn đúng một ý: `ideas/pending-op.ts` nay bỏ `op_id` khi gặp kho bận (P-E05 đã sửa cùng lỗi ở `PendingOp` của Wiki) |
| 5 | Còn đoạn ghi dở mà đóng cửa sổ, đổi kho | hỏi qua cổng chung của [P-E60](P-E60-cong-dong-chung-cho-moi-man.md) (#1235); phiếu đó chưa gộp thì ghi ở Bàn giao |
| 6 | Ctrl+Shift+I ở Wiki, Timeline, Kệ, trang Truyện, Cài đặt | hộp «Ghi ý»; lưu xong ở nguyên trang, focus về chỗ cũ |
| 7 | Ctrl+Shift+I ở vùng viết | để cho [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md): phiếu này không gán ở đó |
| 8 | Ý tưởng tắt; kho chỉ đọc; đang có hộp khác mở | không mở, có câu báo; không báo khi có hộp khác |
| 9 | Mọi hộp khác có ô nhập (đặt tên thẻ, tạo Truyện…) | focus vào ô nhập đầu tiên; hộp chỉ có nút thì như nay; hộp đang tự đặt focus giữ nguyên |

## Phạm vi sửa

`app/src/lib/ui/overlay/`, `app/src/lib/features/ideas/`, `app/src/app/App.svelte`, `app/src/lib/shell/` (phím), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

- Đoạn ghi dở giữ **trong phiên**, một đoạn cho mỗi kho; không ghi ra đĩa.
- Đổi chỗ đặt focus ở `ModalFocus` một lần cho mọi hộp; liệt kê ở Bàn giao các hộp đổi hành vi.
- Phím lấy từ danh mục phím sẵn có, tác giả đổi được như phím khác.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** ô ghi ý một dòng cạnh con trỏ (P-E29, giữ luật «Esc là bỏ»); phím khi app không ở trước.

## Phần 2 · Truyện mới bật sẵn Duyệt nhanh và vòng đời của ý (chủ dự án chốt 29/12 22:00)

Tạo Truyện bằng «Viết tự do» hay «Kết hợp», mở Ý tưởng: có nút «Duyệt nhanh» và ô «Vòng đời», không phải tìm chỗ bật. Nay chỉ «Lập kế hoạch» có.

- `danh_muc_ma.toml` `[kit_base]`: thêm `idea.review` vào `free` và `mix`. «Tự chọn từ đầu» vẫn trống. Sinh lại tệp bằng `tools/gen_ts.py`; sửa kỳ vọng của bộ thử cấu hình đúng ở hai bộ này.
- Truyện **đã có** không tự đổi. Truyện nhận mặc định của Thư viện sau khi có phiếu này thì có; Thư viện chưa áp bộ nào thì ý ở Thư viện cũng có.
- Tác giả tắt ở Bộ công cụ thì theo tác giả, đổi cách viết không bật lại (dấu tự chỉnh sẵn có).
- Bảng A10 còn ghi Nâng cao, không bật sẵn: ghi Chỗ lệch, [P-T25](P-T25-danh-sach-va-trang-doc.md) sửa canvas. #1246 ([P-E04](P-E04-noi-bo-cong-cu.md)) cũng đọc bảng này: bên gộp sau sinh lại.

| # | Tình huống | Được |
|---|---|---|
| 10 | Tạo Truyện với từng cách viết | ba cách đầu có, «Tự chọn từ đầu» không |
| 11 | Truyện tạo trước phiếu này | giữ nguyên |
| 12 | Tắt rồi đổi sang cách viết khác | vẫn tắt |

Phạm vi thêm: `docs/phat-trien/sqlite/danh_muc_ma.toml` (phiếu cho phép), bộ thử `n6_framework/configuration/`, cầu mẫu, tệp sinh.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 6 đỏ trước khi sửa.
- [ ] **Người kiểm:** ca 1 bằng Telex trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hình trang Ý tưởng.

## Bàn giao

Điền trước khi mở PR.
