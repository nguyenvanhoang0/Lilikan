# Đối chiếu nội dung web với Lilikan

- **Tạo lúc** 2026-12-29 07:53 (UTC+07:00)
- **Ảnh hưởng đến** [P-W05](../../phieu/P-W05-noi-dung-tieng-viet.md), phần Hợp đồng về nội dung chín trang.
- **Bản sửa của** Không có.

Mỗi dòng ứng với một đoạn, một bước hoặc một mục tìm kiếm. Đối chiếu tên nút và màn hình với [bảng chữ tiếng Việt](../../../app/src/lib/i18n/vi.json). Hai mục «Đang làm» mới có màn mẫu.

Bảng cuối ghi nguồn cho các đoạn trích và thông tin về web. Chỉ dùng lời nhắc dưới ô gõ thử khi P-W08 đã kiểm tra việc giữ chữ trên máy. P-W11 bổ sung danh sách thư viện và giấy phép theo bản web thực tế.

## [Lilikan](trang-chu.md)

| Câu trên web | Tính năng | Phiếu đã gộp hoặc tệp mã | Trạng thái |
|---|---|---|---|
| Lilikan · Viết truyện dài ngoại tuyến trên Windows | Viết trên máy Windows | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [editor.rs](../../../src-tauri/src/editor.rs) | Làm được |
| Viết khi không có mạng, tìm lại một câu trong truyện và mở lại Chương đang viết dở. | Viết trên máy Windows, Tìm không dấu, Mở lại Chương | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [editor.rs](../../../src-tauri/src/editor.rs) · [P-B29](../../phieu/P-B29-noi-man-tim-lenh-that.md), [search.spec.js](../../../app/tests/search.spec.js#L46-L57) · [P-B10](../../phieu/P-B10-noi-giao-dien-luong-viet.md), [App.svelte](../../../app/src/app/App.svelte#L875-L897) | Làm được |
| Mở Lilikan là có thể viết ngay. | Lời hứa, Bản thảo độc lập | [Định hướng web](../README.md) · [P-B59](../../phieu/P-B59-tao-nhap-va-danh-sach-ban-thao.md) | Làm được |
| Có khi bạn chỉ mới nghĩ ra một câu như thế. Cứ viết vào bản nháp, tên truyện để sau. | Bản thảo độc lập | [P-B59](../../phieu/P-B59-tao-nhap-va-danh-sach-ban-thao.md) | Làm được |
| Hôm qua bạn để Hạnh đứng giữa cầu. Hôm nay, mở lại Lilikan để viết tiếp Chương còn dở. | Mở lại Chương | [P-B10](../../phieu/P-B10-noi-giao-dien-luong-viet.md), [App.svelte](../../../app/src/app/App.svelte#L875-L897) · [truyen-mau.md](../tai-nguyen/truyen-mau.md) | Làm được |
| Bạn nhớ tên người lái đò là đủ. Gõ «ong sau» để tìm «Ông Sáu» trong cả truyện. | Tìm không dấu | [P-B29](../../phieu/P-B29-noi-man-tim-lenh-that.md), [search.spec.js](../../../app/tests/search.spec.js#L46-L57) · [truyen-mau.md](../tai-nguyen/truyen-mau.md) | Làm được |
| Bạn có thể viết ngay cả khi mất mạng. Bản thảo nằm trên máy bạn. | Viết trên máy Windows, Bản làm việc trên máy | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [editor.rs](../../../src-tauri/src/editor.rs) · [main.rs](../../../src-tauri/src/main.rs#L280), [vault.rs](../../../src-tauri/src/vault.rs#L149-L156) | Làm được |
| Ghi lại ý tưởng và gắn thẻ để dễ tìm. | Ghi ý và gắn thẻ | [P-B46](../../phieu/P-B46-noi-trang-y-tuong.md), [VaultIdeas.svelte](../../../app/src/lib/features/ideas/VaultIdeas.svelte) | Làm được |
| Viết xong rồi đổi ý? Bạn có thể dời cả Chương sang Quyển khác. | Xếp Quyển và Chương | [P-E02](../../phieu/P-E02-tao-quyen-va-doi-chuong-that.md) | Làm được |
| Sao lưu toàn Thư viện sang ổ khác để có thể phục hồi khi cần. | Kho và sao lưu, Phục hồi toàn Thư viện | [P-B28](../../phieu/P-B28-noi-man-sao-luu-lenh-that.md), [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L517-L714) · [RestoreDialog.svelte](../../../app/src/lib/features/settings/RestoreDialog.svelte), [backup.rs](../../../src-tauri/src/backup.rs#L90-L132) | Làm được |

## [Tính năng](tinh-nang.md)

| Câu trên web | Tính năng | Phiếu đã gộp hoặc tệp mã | Trạng thái |
|---|---|---|---|
| Viết truyện dài với Lilikan trên Windows | Viết trên máy Windows | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [editor.rs](../../../src-tauri/src/editor.rs) | Làm được |
| Viết nháp, xếp Chương vào Quyển, tìm lại một chi tiết và sao lưu truyện với Lilikan. | Bản thảo độc lập, Xếp Quyển và Chương, Tìm không dấu, Kho và sao lưu | [P-B59](../../phieu/P-B59-tao-nhap-va-danh-sach-ban-thao.md) · [P-E02](../../phieu/P-E02-tao-quyen-va-doi-chuong-that.md) · [P-B29](../../phieu/P-B29-noi-man-tim-lenh-that.md), [search.spec.js](../../../app/tests/search.spec.js#L46-L57) · [P-B28](../../phieu/P-B28-noi-man-sao-luu-lenh-that.md), [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L517-L714) | Làm được |
| Khi **Thư viện** còn trống, chọn **Tạo nháp**. Bạn có thể viết trước khi đặt tên hay chọn Truyện. | Bản thảo độc lập | [P-B59](../../phieu/P-B59-tao-nhap-va-danh-sach-ban-thao.md) | Làm được |
| Khi mở lại kho, Lilikan có thể đưa bạn về Chương đang viết dở. | Mở lại Chương, Chọn hoặc mở kho | [P-B10](../../phieu/P-B10-noi-giao-dien-luong-viet.md), [App.svelte](../../../app/src/app/App.svelte#L875-L897) · [vault.rs](../../../src-tauri/src/vault.rs#L149-L197) | Làm được |
| Bạn muốn để dành cảnh Hạnh mở lá thư đến cuối Quyển? Bạn có thể đổi thứ tự các Chương hoặc dời một Chương sang Quyển khác. | Xếp Quyển và Chương | [P-E02](../../phieu/P-E02-tao-quyen-va-doi-chuong-that.md) · [truyen-mau.md](../tai-nguyen/truyen-mau.md) | Làm được |
| Vừa nghĩ ra lý do ông Sáu giữ bức thư suốt ngần ấy năm? Ghi lại ý tưởng rồi gắn thẻ «Lá thư». | Ghi ý và gắn thẻ | [P-B46](../../phieu/P-B46-noi-trang-y-tuong.md), [VaultIdeas.svelte](../../../app/src/lib/features/ideas/VaultIdeas.svelte) · [truyen-mau.md](../tai-nguyen/truyen-mau.md) | Làm được |
| Mở **Tìm kiếm** và chọn phạm vi là cả Truyện. Gõ «ong sau» vẫn tìm được «Ông Sáu». | Tìm không dấu | [P-B29](../../phieu/P-B29-noi-man-tim-lenh-that.md), [search.spec.js](../../../app/tests/search.spec.js#L46-L57) · [truyen-mau.md](../tai-nguyen/truyen-mau.md) | Làm được |
| Đặt mục tiêu viết mỗi ngày cho một Truyện. | Mục tiêu ngày | [P-E07](../../phieu/P-E07-noi-muc-tieu-viet.md) | Làm được |
| Mở **Hành trình viết** để xem lại các phiên viết. | Phiên viết | [P-B49](../../phieu/P-B49-noi-hanh-trinh-viet.md) | Làm được |
| Chọn một trong các chủ đề Sáng, Giấy ấm, Ngà, Đồng cỏ và Tối. | Chủ đề màu | [P-E03](../../phieu/P-E03-cai-dat-giao-dien-that.md), [Danh sách chủ đề](../../../app/src/lib/features/settings-general/vi.json#L170-L176) | Làm được |
| Bạn có thể xuất riêng một Chương, một Quyển hoặc cả Truyện ra Markdown. Mỗi Chương là một tệp văn bản có đuôi `.md`. | Xuất Markdown | [P-B97](../../phieu/P-B97-xuat-markdown-that.md), [ExportMarkdown.svelte](../../../app/src/lib/features/transfer/ExportMarkdown.svelte) | Làm được |
| Sao lưu **Toàn Thư viện** sang ổ khác. Khi cần, bạn có thể phục hồi từ gói đó vào một kho mới. | Kho và sao lưu, Phục hồi toàn Thư viện | [P-B28](../../phieu/P-B28-noi-man-sao-luu-lenh-that.md), [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L517-L714) · [RestoreDialog.svelte](../../../app/src/lib/features/settings/RestoreDialog.svelte), [backup.rs](../../../src-tauri/src/backup.rs#L90-L132) | Làm được |
| Hồ sơ nhân vật (Wiki) để tra lại chi tiết về từng người trong truyện. | Wiki | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [Màn Wiki mẫu](../../../app/src/lib/features/wiki-browse/register.sample.ts) | Đang làm |
| Dòng thời gian (Timeline) để theo dõi các sự kiện trong truyện. | Timeline | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [Màn Timeline mẫu](../../../app/src/lib/features/timeline/register.sample.ts) | Đang làm |

## [Hỏi đáp](hoi-dap.md)

| Câu trên web | Tính năng | Phiếu đã gộp hoặc tệp mã | Trạng thái |
|---|---|---|---|
| Hỏi đáp về Lilikan · Viết truyện trên Windows | Viết trên máy Windows | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [editor.rs](../../../src-tauri/src/editor.rs) | Làm được |
| Cách viết khi mất mạng, chuyển chữ từ Word, tìm bản thảo và giữ một bản sao phòng khi mất máy. | Viết trên máy Windows, Dán từ Word, Kho và sao lưu | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [editor.rs](../../../src-tauri/src/editor.rs) · [P-B25](../../phieu/P-B25-editor-go-dinh-dang-dan-hoan-tac.md), [editor.spec.js](../../../app/tests/editor.spec.js#L1225-L1254) · [P-B28](../../phieu/P-B28-noi-man-sao-luu-lenh-that.md), [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L517-L714) | Làm được |
| Không. Bạn có thể viết ngoại tuyến trên máy Windows. | Viết trên máy Windows | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [editor.rs](../../../src-tauri/src/editor.rs) | Làm được |
| Bạn chọn một thư mục làm kho. Lilikan giữ riêng bản làm việc trong vùng dữ liệu của ứng dụng trên máy. | Chọn hoặc mở kho, Bản làm việc trên máy | [vault.rs](../../../src-tauri/src/vault.rs#L149-L197) · [main.rs](../../../src-tauri/src/main.rs#L280), [vault.rs](../../../src-tauri/src/vault.rs#L149-L156) | Làm được |
| Được. Khi **Thư viện** còn trống, chọn **Tạo nháp** rồi viết câu đầu tiên. | Bản thảo độc lập | [P-B59](../../phieu/P-B59-tao-nhap-va-danh-sach-ban-thao.md) | Làm được |
| Mở lại kho lần trước. Lilikan có thể mở lại Chương bạn đang viết dở. Nếu cần, vào **Thư viện**, mở Truyện rồi chọn Chương muốn viết tiếp. | Mở lại Chương, Chọn hoặc mở kho, Mở từ Thư viện | [P-B10](../../phieu/P-B10-noi-giao-dien-luong-viet.md), [App.svelte](../../../app/src/app/App.svelte#L875-L897) · [vault.rs](../../../src-tauri/src/vault.rs#L149-L197) · [writing-flow.spec.js](../../../app/tests/writing-flow.spec.js#L231-L240) | Làm được |
| Giữ lại tệp Word gốc. Sao chép phần chữ của từng chương rồi dán vào Chương tương ứng trong Lilikan. Đọc lại để kiểm tra cách xuống dòng và định dạng. | Dán từ Word | [P-B25](../../phieu/P-B25-editor-go-dinh-dang-dan-hoan-tac.md), [editor.spec.js](../../../app/tests/editor.spec.js#L1225-L1254) | Làm được |
| Được. Chẳng hạn, bạn có thể gõ «ong sau» để tìm «Ông Sáu» trong cả Truyện. | Tìm không dấu | [P-B29](../../phieu/P-B29-noi-man-tim-lenh-that.md), [search.spec.js](../../../app/tests/search.spec.js#L46-L57) · [truyen-mau.md](../tai-nguyen/truyen-mau.md) | Làm được |
| Được. Bạn có thể xếp lại thứ tự Chương trong một Quyển hoặc dời Chương sang Quyển khác. | Xếp Quyển và Chương | [P-E02](../../phieu/P-E02-tao-quyen-va-doi-chuong-that.md) | Làm được |
| Trong **Cài đặt**, mở **Dữ liệu** rồi chọn **Xuất Markdown…**. Chọn Truyện, Chương muốn gửi và thư mục để lưu tệp. Bạn chỉ cần gửi tệp `.md` của Chương đó. | Xuất Markdown, Mở từ Dữ liệu | [P-B97](../../phieu/P-B97-xuat-markdown-that.md), [ExportMarkdown.svelte](../../../app/src/lib/features/transfer/ExportMarkdown.svelte) · [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L714-L730) | Làm được |
| Có. **Đã lưu** cho biết phần vừa viết đã được ghi trên máy. Hãy sao lưu **Toàn Thư viện** ra một ổ khác. | Tự lưu, Kho và sao lưu | [autosave.ts](../../../app/src/lib/workspace/autosave.ts), [editor.rs](../../../src-tauri/src/editor.rs) · [P-B28](../../phieu/P-B28-noi-man-sao-luu-lenh-that.md), [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L517-L714) | Làm được |
| Nếu còn gói **Toàn Thư viện** ở nơi khác, bạn có thể phục hồi vào kho mới. Những gì bạn viết sau lần sao lưu ấy sẽ không có trong gói. | Phục hồi toàn Thư viện, Kho và sao lưu | [RestoreDialog.svelte](../../../app/src/lib/features/settings/RestoreDialog.svelte), [backup.rs](../../../src-tauri/src/backup.rs#L90-L132) · [P-B28](../../phieu/P-B28-noi-man-sao-luu-lenh-that.md), [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L517-L714) | Làm được |
| Không. Lilikan tạo một kho mới và giữ nguyên kho đang mở. | Phục hồi toàn Thư viện | [RestoreDialog.svelte](../../../app/src/lib/features/settings/RestoreDialog.svelte), [backup.rs](../../../src-tauri/src/backup.rs#L90-L132) | Làm được |

## [Bắt đầu viết](bat-dau-viet.md)

| Câu trên web | Tính năng | Phiếu đã gộp hoặc tệp mã | Trạng thái |
|---|---|---|---|
| Viết Chương đầu tiên trong Lilikan | Tạo Truyện và Chương | [LibraryPage.svelte](../../../app/src/lib/features/library/LibraryPage.svelte), [StoryPage.svelte](../../../app/src/lib/features/library/StoryPage.svelte), [writing-flow.spec.js](../../../app/tests/writing-flow.spec.js#L73-L85) | Làm được |
| Chọn thư mục kho, viết Chương đầu, sao lưu toàn Thư viện và phục hồi vào kho mới. | Chọn hoặc mở kho, Tạo Truyện và Chương, Kho và sao lưu, Phục hồi toàn Thư viện | [vault.rs](../../../src-tauri/src/vault.rs#L149-L197) · [LibraryPage.svelte](../../../app/src/lib/features/library/LibraryPage.svelte), [StoryPage.svelte](../../../app/src/lib/features/library/StoryPage.svelte), [writing-flow.spec.js](../../../app/tests/writing-flow.spec.js#L73-L85) · [P-B28](../../phieu/P-B28-noi-man-sao-luu-lenh-that.md), [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L517-L714) · [RestoreDialog.svelte](../../../app/src/lib/features/settings/RestoreDialog.svelte), [backup.rs](../../../src-tauri/src/backup.rs#L90-L132) | Làm được |
| Khi cửa sổ chọn thư mục hiện ra, hãy chọn một thư mục trống trên máy làm kho của bạn. | Chọn hoặc mở kho | [vault.rs](../../../src-tauri/src/vault.rs#L149-L197) | Làm được |
| Nếu đã đóng cửa sổ chọn thư mục, ở màn hình **Chưa mở kho nào**, chọn **Tạo kho mới…** rồi chọn thư mục trống. | Màn chọn kho, Chọn hoặc mở kho | [VaultGate.svelte](../../../app/src/app/VaultGate.svelte), [App.svelte](../../../app/src/app/App.svelte#L1019-L1033) · [vault.rs](../../../src-tauri/src/vault.rs#L149-L197) | Làm được |
| Nếu đã có kho trên máy này, chọn **Mở kho…** rồi chọn thư mục của kho đó. | Màn chọn kho, Chọn hoặc mở kho | [VaultGate.svelte](../../../app/src/app/VaultGate.svelte), [App.svelte](../../../app/src/app/App.svelte#L1019-L1033) · [vault.rs](../../../src-tauri/src/vault.rs#L149-L197) | Làm được |
| Trong **Thư viện**, chọn **Truyện mới**. Trang **Truyện chưa đặt tên** mở ra. | Tạo Truyện và Chương | [LibraryPage.svelte](../../../app/src/lib/features/library/LibraryPage.svelte), [StoryPage.svelte](../../../app/src/lib/features/library/StoryPage.svelte), [writing-flow.spec.js](../../../app/tests/writing-flow.spec.js#L73-L85) | Làm được |
| Chọn **Chương mới**. Bạn có thể gõ ngay trong **Chương chưa đặt tên**. | Tạo Truyện và Chương | [LibraryPage.svelte](../../../app/src/lib/features/library/LibraryPage.svelte), [StoryPage.svelte](../../../app/src/lib/features/library/StoryPage.svelte), [writing-flow.spec.js](../../../app/tests/writing-flow.spec.js#L73-L85) | Làm được |
| Viết câu đầu tiên. Ngừng gõ một lát và chờ dòng **Đã lưu**. | Tự lưu | [autosave.ts](../../../app/src/lib/workspace/autosave.ts), [editor.rs](../../../src-tauri/src/editor.rs) | Làm được |
| Mở **Cài đặt**, chọn **Dữ liệu** rồi tìm mục **Kho và sao lưu**. | Kho và sao lưu | [P-B28](../../phieu/P-B28-noi-man-sao-luu-lenh-that.md), [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L517-L714) | Làm được |
| Ở **Nơi lưu gói**, chọn **Đổi nơi lưu…**. Chọn thư mục trên ổ khác với ổ chứa kho. Tránh thư mục do OneDrive hoặc Dropbox đồng bộ. | Kho và sao lưu, Nơi lưu gói | [P-B28](../../phieu/P-B28-noi-man-sao-luu-lenh-that.md), [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L517-L714) · [vi.json](../../../app/src/lib/i18n/vi.json#L720-L728), [tauri-backup.ts](../../../app/src/lib/bridge/tauri-backup.ts) | Làm được |
| Tìm dòng **Toàn Thư viện**, chọn **Sao lưu ngay**. Chờ dòng đó hiện **Đã sao lưu**. | Kho và sao lưu, Sao lưu thủ công | [P-B28](../../phieu/P-B28-noi-man-sao-luu-lenh-that.md), [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L517-L714) · [manual.rs](../../../src-tauri/src/backup/manual.rs#L45-L110) | Làm được |
| Bạn cần gói **Toàn Thư viện** để phục hồi vào kho mới. Gói cuối phiên của một Truyện không đủ. | Phục hồi toàn Thư viện | [RestoreDialog.svelte](../../../app/src/lib/features/settings/RestoreDialog.svelte), [backup.rs](../../../src-tauri/src/backup.rs#L90-L132) | Làm được |
| Trong **Cài đặt**, mở **Dữ liệu**. Kiểm tra **Nơi lưu gói**. Nếu cần, dùng **Đổi nơi lưu…** để chọn thư mục đã dùng khi sao lưu. | Kho và sao lưu, Nơi lưu gói | [P-B28](../../phieu/P-B28-noi-man-sao-luu-lenh-that.md), [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L517-L714) · [vi.json](../../../app/src/lib/i18n/vi.json#L720-L728), [tauri-backup.ts](../../../app/src/lib/bridge/tauri-backup.ts) | Làm được |
| Chọn **Phục hồi toàn Thư viện…**. Chọn bản sao theo ngày giờ rồi bấm **Tiếp**. | Phục hồi toàn Thư viện | [RestoreDialog.svelte](../../../app/src/lib/features/settings/RestoreDialog.svelte), [backup.rs](../../../src-tauri/src/backup.rs#L90-L132) | Làm được |
| Ở **Xem lại trước khi phục hồi**, kiểm tra **Thế hệ** và **Mốc**. Nếu đúng, chọn **Phục hồi**. | Phục hồi toàn Thư viện | [RestoreDialog.svelte](../../../app/src/lib/features/settings/RestoreDialog.svelte), [backup.rs](../../../src-tauri/src/backup.rs#L90-L132) | Làm được |
| Khi cửa sổ chọn thư mục hiện ra, chọn một thư mục trống cho kho mới. | Chọn kho đích | [backup-b28.spec.js](../../../app/tests/backup-b28.spec.js#L480-L515), [backup.rs](../../../src-tauri/src/backup.rs#L94-L99) | Làm được |
| Chờ thông báo **Đã phục hồi** rồi chọn **Mở kho mới**. Mở lại Chương vừa viết để kiểm tra. | Phục hồi toàn Thư viện | [RestoreDialog.svelte](../../../app/src/lib/features/settings/RestoreDialog.svelte), [backup.rs](../../../src-tauri/src/backup.rs#L90-L132) | Làm được |
| Việc phục hồi giữ nguyên kho cũ. | Phục hồi toàn Thư viện | [RestoreDialog.svelte](../../../app/src/lib/features/settings/RestoreDialog.svelte), [backup.rs](../../../src-tauri/src/backup.rs#L90-L132) | Làm được |
| Nếu thấy **Chưa có gói Toàn Thư viện**, hãy kiểm tra lại **Nơi lưu gói** và xem bạn đã sao lưu đúng dòng **Toàn Thư viện** chưa. | Phục hồi toàn Thư viện, Kho và sao lưu | [RestoreDialog.svelte](../../../app/src/lib/features/settings/RestoreDialog.svelte), [backup.rs](../../../src-tauri/src/backup.rs#L90-L132) · [P-B28](../../phieu/P-B28-noi-man-sao-luu-lenh-that.md), [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L517-L714) | Làm được |

## [Dữ liệu của bạn](du-lieu-cua-ban.md)

| Câu trên web | Tính năng | Phiếu đã gộp hoặc tệp mã | Trạng thái |
|---|---|---|---|
| Bản thảo và bản sao lưu của bạn trong Lilikan | Bản làm việc trên máy, Kho và sao lưu | [main.rs](../../../src-tauri/src/main.rs#L280), [vault.rs](../../../src-tauri/src/vault.rs#L149-L156) · [P-B28](../../phieu/P-B28-noi-man-sao-luu-lenh-that.md), [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L517-L714) | Làm được |
| Tìm hiểu nơi Lilikan lưu bản thảo trên máy, cách giữ bản sao và thông tin có thể được ghi khi bạn đọc trang web. | Bản làm việc trên máy, Kho và sao lưu, Thông tin trang web | [main.rs](../../../src-tauri/src/main.rs#L280), [vault.rs](../../../src-tauri/src/vault.rs#L149-L156) · [P-B28](../../phieu/P-B28-noi-man-sao-luu-lenh-that.md), [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L517-L714) · [P-W11](../../phieu/P-W11-trang-du-lieu-lien-he-giay-phep.md) | Làm được |
| Bạn có thể viết mà không cần mạng. | Viết trên máy Windows | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [editor.rs](../../../src-tauri/src/editor.rs) | Làm được |
| Bạn chọn một thư mục trên máy làm kho. Lilikan có một bản làm việc riêng trong vùng dữ liệu của ứng dụng. | Chọn hoặc mở kho, Bản làm việc trên máy | [vault.rs](../../../src-tauri/src/vault.rs#L149-L197) · [main.rs](../../../src-tauri/src/main.rs#L280), [vault.rs](../../../src-tauri/src/vault.rs#L149-L156) | Làm được |
| Để xem đường dẫn đến kho, mở **Cài đặt**, chọn **Dữ liệu** rồi xem **Thư mục kho**. | Kho và sao lưu | [P-B28](../../phieu/P-B28-noi-man-sao-luu-lenh-that.md), [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L517-L714) | Làm được |
| **Đã lưu** cho biết phần vừa viết đã được ghi trên máy. | Tự lưu, Bản làm việc trên máy | [autosave.ts](../../../app/src/lib/workspace/autosave.ts), [editor.rs](../../../src-tauri/src/editor.rs) · [main.rs](../../../src-tauri/src/main.rs#L280), [vault.rs](../../../src-tauri/src/vault.rs#L149-L156) | Làm được |
| Hãy sao lưu **Toàn Thư viện** ra ổ rời rồi cất ổ đó ở nơi riêng. Nếu mất máy, bạn vẫn có thể dùng gói này để phục hồi vào kho mới. | Kho và sao lưu, Phục hồi toàn Thư viện | [P-B28](../../phieu/P-B28-noi-man-sao-luu-lenh-that.md), [SettingsPage.svelte](../../../app/src/lib/features/settings/SettingsPage.svelte#L517-L714) · [RestoreDialog.svelte](../../../app/src/lib/features/settings/RestoreDialog.svelte), [backup.rs](../../../src-tauri/src/backup.rs#L90-L132) | Làm được |

## Căn cứ biên tập

| Trang | Câu trên web | Căn cứ |
|---|---|---|
| [Lilikan](trang-chu.md) | «Chiều xuống, nước bắt đầu ròng.» | [truyen-mau.md](../tai-nguyen/truyen-mau.md) |
| [Lilikan](trang-chu.md) | «Tới giữa cầu cô dừng lại.» | [truyen-mau.md](../tai-nguyen/truyen-mau.md) |
| [Lilikan](trang-chu.md) | Hạnh gặp lại ông Sáu ở Chương nào nhỉ? | [truyen-mau.md](../tai-nguyen/truyen-mau.md) |
| [Lilikan](trang-chu.md) | Đêm ấy, gió về. | [P-W08](../../phieu/P-W08-doi-chu-de-va-o-go-thu.md) · [truyen-mau.md](../tai-nguyen/truyen-mau.md) |
| [Lilikan](trang-chu.md) | Chữ bạn gõ thử chỉ ở trên máy bạn. Trang web không lưu lại phần này. | [P-W08](../../phieu/P-W08-doi-chu-de-va-o-go-thu.md) |
| [Lilikan](trang-chu.md) | [Sắp có bản thử](tai.md) | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [P-W10](../../phieu/P-W10-trang-tai-va-huong-dan.md) |
| [Hỏi đáp](hoi-dap.md) | Bản đầu chỉ dành cho máy tính chạy Windows. | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [P-W10](../../phieu/P-W10-trang-tai-va-huong-dan.md) |
| [Hỏi đáp](hoi-dap.md) | Lilikan có dùng AI không? Chưa quyết định. | [Kế hoạch, bước 11](../../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md#L127) · [P-W05](../../phieu/P-W05-noi-dung-tieng-viet.md) |
| [Hỏi đáp](hoi-dap.md) | Dùng Lilikan có mất phí không? Chưa quyết định. | [Định hướng sản phẩm](../../hien-hanh/Lilikan-00-Muc-luc-va-dinh-huong.md#L15-L18) · [P-W05](../../phieu/P-W05-noi-dung-tieng-viet.md) |
| [Hỏi đáp](hoi-dap.md) | Hiện chưa có bộ cài để tải. Bạn có thể xem [thông tin bản thử](tai.md). | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [P-W10](../../phieu/P-W10-trang-tai-va-huong-dan.md) |
| [Tải Lilikan](tai.md) | Tải Lilikan cho Windows | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [P-W10](../../phieu/P-W10-trang-tai-va-huong-dan.md) |
| [Tải Lilikan](tai.md) | Thông tin về bản thử cho Windows, yêu cầu máy và hướng dẫn viết Chương đầu tiên. | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [P-W10](../../phieu/P-W10-trang-tai-va-huong-dan.md) · [P-W05](../../phieu/P-W05-noi-dung-tieng-viet.md) |
| [Tải Lilikan](tai.md) | Hiện chưa có bộ cài để tải. | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [P-W10](../../phieu/P-W10-trang-tai-va-huong-dan.md) |
| [Tải Lilikan](tai.md) | Bản đầu chỉ dành cho máy tính chạy Windows. | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [P-W10](../../phieu/P-W10-trang-tai-va-huong-dan.md) |
| [Tải Lilikan](tai.md) | Bạn có thể đọc trước [yêu cầu máy](cai-dat.md) và [cách viết Chương đầu tiên](bat-dau-viet.md). | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [P-W10](../../phieu/P-W10-trang-tai-va-huong-dan.md) |
| [Cài đặt Lilikan](cai-dat.md) | Cài đặt Lilikan trên Windows | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [P-W10](../../phieu/P-W10-trang-tai-va-huong-dan.md) |
| [Cài đặt Lilikan](cai-dat.md) | Yêu cầu máy cho bản thử Lilikan trên Windows. | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [P-W10](../../phieu/P-W10-trang-tai-va-huong-dan.md) |
| [Cài đặt Lilikan](cai-dat.md) | Máy tính chạy Windows. | [tinh-nang.md](../tai-nguyen/tinh-nang.md), [P-W10](../../phieu/P-W10-trang-tai-va-huong-dan.md) |
| [Cài đặt Lilikan](cai-dat.md) | Hướng dẫn cài sẽ có cùng bản thử. | [P-W05](../../phieu/P-W05-noi-dung-tieng-viet.md) |
| [Bắt đầu viết](bat-dau-viet.md) | Bạn có thể thử bằng câu mở đầu Chương «Cầu Bến Gió» trong «Mùa gió chướng». | [truyen-mau.md](../tai-nguyen/truyen-mau.md) |
| [Bắt đầu viết](bat-dau-viet.md) | Chiều xuống, nước bắt đầu ròng. | [truyen-mau.md](../tai-nguyen/truyen-mau.md) |
| [Dữ liệu của bạn](du-lieu-cua-ban.md) | Trang web Lilikan không dùng cookie theo dõi và không có biểu mẫu. Máy chủ lưu trữ trang web có thể ghi nhật ký truy cập. | [P-W11](../../phieu/P-W11-trang-du-lieu-lien-he-giay-phep.md) |
| [Liên hệ](lien-he.md) | Liên hệ và báo lỗi cho Lilikan | [P-W11](../../phieu/P-W11-trang-du-lieu-lien-he-giay-phep.md) |
| [Liên hệ](lien-he.md) | Những thông tin cần ghi lại khi gặp lỗi và cách tránh gửi kèm bản thảo. | [P-W11](../../phieu/P-W11-trang-du-lieu-lien-he-giay-phep.md) |
| [Liên hệ](lien-he.md) | Sẽ có cùng bản thử. | [P-W11](../../phieu/P-W11-trang-du-lieu-lien-he-giay-phep.md) |
| [Liên hệ](lien-he.md) | **Đừng gửi bản thảo.** Nếu cần ví dụ, hãy dùng một đoạn văn bạn viết riêng để thử lỗi. | [P-W11](../../phieu/P-W11-trang-du-lieu-lien-he-giay-phep.md) |
| [Liên hệ](lien-he.md) | Bạn đang dùng phiên bản Lilikan và phiên bản Windows nào? | [P-W11](../../phieu/P-W11-trang-du-lieu-lien-he-giay-phep.md) |
| [Liên hệ](lien-he.md) | Bạn đã làm gì ngay trước khi gặp lỗi? | [P-W11](../../phieu/P-W11-trang-du-lieu-lien-he-giay-phep.md) |
| [Liên hệ](lien-he.md) | Bạn mong đợi điều gì? Lilikan đã làm gì? | [P-W11](../../phieu/P-W11-trang-du-lieu-lien-he-giay-phep.md) |
| [Liên hệ](lien-he.md) | Nếu có thông báo lỗi, nội dung là gì? | [P-W11](../../phieu/P-W11-trang-du-lieu-lien-he-giay-phep.md) |
| [Liên hệ](lien-he.md) | Nếu gửi ảnh màn hình, hãy che phần truyện, tên tệp và thông tin riêng tư. | [P-W11](../../phieu/P-W11-trang-du-lieu-lien-he-giay-phep.md) |
| [Giấy phép](giay-phep.md) | Giấy phép phông chữ, biểu tượng và thư viện của trang web Lilikan | [P-W11](../../phieu/P-W11-trang-du-lieu-lien-he-giay-phep.md) |
| [Giấy phép](giay-phep.md) | Tìm hiểu về dấu «Lili gáy sách» và giấy phép của các phông chữ, thư viện dùng trên trang web. | [P-W11](../../phieu/P-W11-trang-du-lieu-lien-he-giay-phep.md) · [Nhận diện](../README.md#L43-L50) |
| [Giấy phép](giay-phep.md) | Source Serif 4 và Be Vietnam Pro đều dùng giấy phép SIL Open Font License 1.1. | [Tài nguyên](../tai-nguyen/README.md) · [OFL-source-serif-4.txt](../tai-nguyen/phong/OFL-source-serif-4.txt) · [OFL-be-vietnam-pro.txt](../tai-nguyen/phong/OFL-be-vietnam-pro.txt) |
| [Giấy phép](giay-phep.md) | [Giấy phép Source Serif 4](../tai-nguyen/phong/OFL-source-serif-4.txt) | [OFL-source-serif-4.txt](../tai-nguyen/phong/OFL-source-serif-4.txt) |
| [Giấy phép](giay-phep.md) | [Giấy phép Be Vietnam Pro](../tai-nguyen/phong/OFL-be-vietnam-pro.txt) | [OFL-be-vietnam-pro.txt](../tai-nguyen/phong/OFL-be-vietnam-pro.txt) |
| [Giấy phép](giay-phep.md) | Dấu «Lili gáy sách» là biểu tượng của dự án Lilikan. | [Nhận diện](../README.md#L43-L50) |
| [Giấy phép](giay-phep.md) | Bạn có thể đọc giấy phép đi kèm từng thư viện trong danh sách dưới đây. | [P-W11](../../phieu/P-W11-trang-du-lieu-lien-he-giay-phep.md) |
