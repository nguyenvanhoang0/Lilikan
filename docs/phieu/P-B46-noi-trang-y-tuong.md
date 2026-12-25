# P-B46 · Trang Ý tưởng trên kho thật: ghi, sửa, thẻ, vòng đời, Lưu trữ

- **Tạo lúc** 2026-12-25 15:50 (UTC+07:00)
- **Ảnh hưởng đến** tab Ý tưởng của Thư viện; phiếu nối nơi dùng, Ghi ý nhanh và Duyệt nhanh (dự kiến).
- **Bản sửa của** Không có. Phiếu nối của [P-B68](P-B68-trang-y-tuong.md). Mười lệnh `idea_*` đã có từ [P-B41](P-B41-lenh-tauri-y-tuong.md), chưa màn nào gọi; chủ dự án đồng ý 25/12 15:37.

- **Làn** B · **Bước** Đợt 3 (7A) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B68](P-B68-trang-y-tuong.md) #774, [P-B41](P-B41-lenh-tauri-y-tuong.md), [P-B97](P-B97-xuat-markdown-that.md) #833 đã gộp); **Mở khóa** phiếu nối nơi dùng của ý tưởng (dự kiến)

## Mục lục đọc

**11 mục · khoảng 4.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B46`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/commands.rs` | dòng 86–275 | 86–275 | 636 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 280–400 | 280–400 | 418 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/search.rs` | dòng 1–60 | 1–60 | 151 |
| 4 | `crates/lilikan-core/src/modules/m01_idea/tags.rs` | dòng 1–80 | 1–80 | 331 |
| 5 | `app/src/lib/features/ideas/IdeasPage.svelte` | dòng 1–130 | 1–130 | 438 |
| 6 | `app/src/lib/features/ideas/ideas.ts` | dòng 1–172 | 1–172 | 639 |
| 7 | `app/src/lib/features/ideas/actions.ts` | dòng 1–27 | 1–27 | 186 |
| 8 | `app/src/lib/features/ideas/IdeaDetail.svelte` | dòng 1–150 | 1–150 | 496 |
| 9 | `src-tauri/src/idea.rs` | dòng 1–92 | 1–92 | 218 |
| 10 | `app/src/lib/bridge/app-commands.ts` | dòng 1–32 | 1–32 | 189 |
| 11 | `docs/phieu/P-B68-trang-y-tuong.md` | dòng 34–52 | 34–52 | 487 |


## Mục tiêu

Trong app thật, tác giả mở Thư viện › Ý tưởng, bấm «Ghi ý», gõ «Hạnh giấu lá thư trong mái chèo», chọn «Mùa gió chướng». Ý hiện đầu danh sách. Gắn thẻ «Lá thư», chuyển sang Giữ, sửa thêm một câu; chữ tự lưu. Tìm «mai cheo» ra ý đó. Lưu trữ rồi Hoàn tác. Đóng mở app: mọi thứ còn nguyên.

## Phạm vi sửa

`app/src/lib/features/ideas/` (`register.ts` mới, thành phần nối), `app/src/lib/bridge/`, cầu mẫu, `app/tests/`; `crates/lilikan-core/src/modules/m01_idea/` (`commands.rs`, `ideas.rs`, `search.rs`: danh sách ở Hợp đồng) và bộ thử, bộ thử adapter, kiểu TS sinh lại. Không migration, không lệnh mới.

## Hợp đồng

- **Lõi, `idea_list`:** `scope_id` trống được (mọi Truyện đang dùng và Thư viện, mỗi ý một dòng); thêm lọc `lifecycle_code?`, `use_code?` (có giá trị `none` là chưa dùng), `tag_name?` (so như `name_key` của thẻ, dùng khi `scope_id` trống). Mỗi dòng thêm `scope_id`, `story_title` (trống khi thuộc Thư viện), `lifecycle_code`, `tags`, `use_summary`, `excerpt` (200 ký tự đầu của nội dung, cắt theo ký tự người đọc thấy). `Res` thêm `next` và, ở trang đầu, `total`, `library_id`. Số câu SQL không tăng theo số ý, trừ đọc nội dung cho các dòng của trang. Hỏi như cũ thì tập và thứ tự như cũ.
- **Danh sách** đọc theo trang 24, nút «Hiện thêm» thay số trang của bản mẫu (ghi Chỗ lệch), vì lọc và tìm chạy ở lõi. Đổi bộ lọc thì đọc lại từ đầu; gõ ở ô tìm chờ 200 ms sau khi ghép chữ xong; kết quả về trễ của bộ lọc cũ bị bỏ.
- **Bộ lọc Phạm vi:** Mọi nơi, Thư viện, từng Truyện (lấy từ `lib_shelf_list`). «Gắn với bản thảo này» không hiện. Lọc thẻ lấy từ `idea_tag_list` của các phạm vi đang xem.
- **Ghi ý:** nút «Ghi ý» mở hộp có nội dung và nơi chứa (mặc định theo bộ lọc Phạm vi, Mọi nơi thì Thư viện). `idea_create`; tạo xong mở ý đó ở cột chi tiết. Nội dung trống thì nút mờ.
- **Sửa nội dung:** gộp nhịp, lưu 800 ms sau lần gõ cuối, khi rời ô, khi đổi ý và khi rời màn; đang ghép chữ thì chờ. `idea_update` gửi `expected_rev`, `expected_title` của bản đang mở. `conflict.stale` thì giữ chữ đang gõ, báo «Ý này đã đổi ở nơi khác» và nút «Xem bản mới»; không tự ghi đè. Lưu lỗi thì chữ còn nguyên, có Thử lại.
- **Thẻ:** gắn, gỡ, tạo thẻ. Đổi tên và bỏ thẻ **chưa có lệnh**: «Quản lý thẻ…» không hiện.
- **Nơi dùng:** chưa có lệnh liệt kê, gắn, gỡ. Cột chi tiết chỉ ghi số lượt dùng theo loại từ `use_summary`; các nút gắn, mở, gỡ không hiện. Gợi ý tên Wiki, «Duyệt nhanh» không hiện.
- **Vòng đời:** `idea_lifecycle_set`; `idea.review` tắt thì lõi trả `module.off`, ô vòng đời mờ kèm câu giải thích.
- **Lưu trữ, khôi phục:** `idea_archive` có Hoàn tác bằng `idea_restore`; ý ở Lưu trữ chỉ xem và Khôi phục được.
- **Gửi lại vì hết hạn chờ** dùng cùng `op_id` (MHT-06). Kho chỉ đọc: xem được, mọi nút ghi mờ.
- **Ý tưởng tắt:** danh sách vẫn đọc; lệnh ghi trả `module.off`, hiện `loi.module.off`, chữ đang gõ không mất.
- Màn lấy lệnh qua `appCommands()`; đăng ký `ideas` (`library`), bản mẫu thành `ideas-sample`, ca của P-B68 chỉ đổi đường dẫn.
- Sao lưu tự động và cổng kết phiên của Studio không áp cho ý tưởng; rời màn khi lượt lưu cuối lỗi thì hỏi ở lại hay bỏ.

## Miền hỗ trợ

- Trong miền: 5.000 ý, 500 Truyện, ý tới 20.000 chữ; cửa sổ từ 840 px; Telex, VNI; MHT-05, MHT-06.
- Ngoài miền: hai cửa sổ cùng sửa một ý; chia sẻ, chép ý sang Truyện khác.

## Tiến độ

- [ ] Danh sách ở lõi và bộ thử
- [ ] Ca đỏ của giao diện trên cầu mẫu
- [ ] Danh sách, chi tiết, tự lưu, thẻ, Lưu trữ
- [ ] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu, kiểm thân yêu cầu gửi đi, tải lại trang giữa các bước.
- [ ] Lõi: lọc từng loại và kết hợp; ý Dùng chung chỉ một dòng; 5.000 ý, đếm câu SQL như khi có 50 ý.
- [ ] Gõ rồi đổi ngay sang ý khác, rồi rời màn: không mất chữ, không ghi nhầm ý.
- [ ] Hai lượt lưu nối nhau: lượt sau dùng `revision_id` của lượt trước. `conflict.stale`: chữ còn, không ghi đè.
- [ ] Hết hạn chờ khi Ghi ý rồi gửi lại: một ý.
- [ ] Đang ghép Telex: không lưu nửa chữ, Enter không gửi hộp.
- [ ] Ý tưởng tắt; kho chỉ đọc; kho chưa có ý; Truyện ở Lưu trữ.
- [ ] Trong app thật không có nút nào bấm mà không làm gì.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** ghi, sửa, lưu trữ một ý trên Windows bằng Unikey. Kho mới cần [P-C24](P-C24-truyen-moi-mac-dinh-ket-hop.md) gộp để Ý tưởng bật sẵn.

## Không làm

Nơi dùng, đổi tên và bỏ thẻ (tên lệnh đã có, phiếu nối sau); Ghi ý nhanh trong Soạn thảo, Duyệt nhanh ([P-B69](P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md)).

## Bàn giao
