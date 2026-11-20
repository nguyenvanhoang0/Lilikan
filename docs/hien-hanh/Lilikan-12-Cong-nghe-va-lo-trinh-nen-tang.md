# Lilikan · 12 · Công nghệ và lộ trình nền tảng

**Quyết định Windows V1 và lộ trình nền tảng · 19/11/2026**  
**Phạm vi** · Bản Windows V1 đã chốt công nghệ. Các bản mở rộng dưới đây là lộ trình đề xuất, triển khai khi đạt điều kiện nghiệm thu.

## 1. Quyết định công nghệ

Lilikan bắt đầu với **Windows 11 x64**. Bản đầu ưu tiên mở lại bản thảo nhanh, soạn thảo tiếng Việt ổn định, lưu an toàn, tìm ngoại tuyến và mang dự án đi được. Lúc khởi động, tải tài liệu cần viết tiếp và khôi phục vị trí cục bộ. Tác vụ lập chỉ mục chạy nền. Tải theo nhu cầu các mô-đun bổ sung khi chúng được đưa vào phiên bản tương ứng.

| Lớp | Lựa chọn cho V1 | Giấy phép hoặc điều khoản chính |
|---|---|---|
| Vỏ ứng dụng | Tauri 2 | MIT hoặc Apache-2.0 |
| Giao diện | Svelte 5, TypeScript, Vite. Giao diện đóng gói tĩnh. | Svelte và Vite dùng MIT. TypeScript dùng Apache-2.0. |
| Trình soạn thảo | Tiptap 3 mã nguồn mở trên ProseMirror. Chọn extension theo nhu cầu. | MIT cho editor mã nguồn mở và ProseMirror. Gói Pro và Cloud có điều khoản riêng. |
| Lõi | Rust stable, đích MSVC x64 trên Windows | MIT hoặc Apache-2.0 cho các phần chính của Rust. |
| Lưu trữ và tìm kiếm | SQLite và FTS5 qua rusqlite với tính năng bundled | SQLite gốc thuộc phạm vi công cộng. rusqlite dùng MIT. |
| Hiển thị Windows | Microsoft WebView2 Evergreen. Dùng downloadBootstrapper nếu máy thiếu runtime. | Điều khoản Microsoft. Máy thiếu runtime cần mạng ở bước tải. |
| Trình cài Windows | NSIS .exe, nén zlib | NSIS chủ yếu dùng zlib/libpng. Rà riêng plugin đi kèm bản cài. |

Tìm kiếm văn bản dùng FTS5, giữ nguyên văn và chuẩn hóa Unicode ở lớp lập chỉ mục. Tìm có dấu là mặc định. Chế độ không dấu xử lý đ/Đ theo quy ước tìm kiếm tiếng Việt và ưu tiên kết quả khớp dấu khi có. Tra theo quan hệ, nhân vật hoặc trạng thái theo mốc sử dụng dữ liệu do Wiki và Timeline cung cấp khi các luồng đó được phát hành. Nghiệm thu từng ngôn ngữ bằng bộ dữ liệu thật.

## 2. Kiến trúc dùng chung

| Phần | Làm ngay trong V1 | Áp dụng khi mở rộng |
|---|---|---|
| **Lõi Rust** | Đặt logic tài liệu, truy vấn, lưu, sao lưu và nhập/xuất trong thư viện Rust độc lập với Tauri. Tauri gọi các thao tác nghiệp vụ như mở, lưu và tìm tài liệu. | Dùng chung quy tắc nghiệp vụ trên desktop và mobile. |
| **Giao diện** | Giữ editor, trình đọc và ô tìm kiếm dưới dạng thành phần tái sử dụng. Tách bố cục Writing Studio khỏi logic editor. | Desktop có Studio đầy đủ. Tablet có thể mở hai khung khi đủ chỗ. Điện thoại ưu tiên ghi ý tưởng, đọc, tra Wiki và sửa nhanh. |
| **Dữ liệu** | SQLite là kho làm việc. Document có ID ổn định. Truyện và quyển tổ chức tài liệu. Schema SQLite có phiên bản. FTS5 là chỉ mục có thể dựng lại. | Dùng chung cấu trúc dữ liệu và bộ thử nâng cấp. Mỗi thiết bị xây chỉ mục cục bộ. |
| **Lưu và lập chỉ mục** | Ghi bản thảo, dấu nguồn và yêu cầu cập nhật trong cùng giao dịch `workspace.sqlite3`. Tác vụ nền cập nhật `index.sqlite3` riêng, kiểm thế hệ nguồn và tiếp tục được sau khi mở lại. | Dùng chung cách phục hồi và giữ thao tác gõ độc lập với tiến độ lập chỉ mục. |
| **Tệp và quyền hệ điều hành** | Tách chọn tệp, chia sẻ, lưu trữ và thao tác cửa sổ ra lớp tích hợp. Dùng ID và đường dẫn tương đối trong dữ liệu dự án. | Tích hợp hộp thoại desktop, URI Android và trình chọn tài liệu Apple. Dùng Kotlin hoặc Swift qua plugin Tauri khi cần API native. |
| **Sao lưu và chuyển dự án** | Xuất mốc SQLite nhất quán thành bộ tệp có phiên bản, chứa ID, nội dung, quan hệ, mốc và tài nguyên theo [10 · Dữ liệu và trạng thái cần lưu](Lilikan-10-Du-lieu-va-trang-thai-can-luu.md). Lõi tự sao lưu Truyện hoặc mục cấp Thư viện cuối phiên, hoặc tạo bù đầu phiên sau. Lệnh xuất thủ công tạo bộ tệp riêng. Gói Toàn Thư viện theo đợt sau nền. | Thử chuyển dự án ngoại tuyến qua hai nền tảng trước khi mở nền tảng kế tiếp. Git và đồng bộ nhiều thiết bị cần mô hình xung đột riêng. |

Chi tiết gói, cách phục hồi và ranh giới giao dịch theo [17 · Thiết kế lưu trữ hợp nhất](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md).

## 3. Lộ trình phát hành theo thứ tự

Các mốc dưới đây dùng tên nền tảng và phạm vi hỗ trợ. Số phiên bản cụ thể được gán khi chuẩn bị phát hành.

| Thứ tự | Mốc | Phạm vi dự kiến | Kênh phát hành | Điều kiện qua mốc |
|---|---|---|---|---|
| 1 | **Windows V1** | Windows 11 x64. Luồng viết một khung, Viết tiếp, lưu và phục hồi, tìm văn bản, xuất–nhập và sao lưu theo phiên. Windows 10 22H2 là mục thử tương thích tùy nhu cầu. | NSIS .exe tải trực tiếp, ký Authenticode khi phát hành công khai. | Cài sạch, chạy ngoại tuyến sau khi có runtime, qua bài thử bộ gõ, ghi bền, dựng lại dự án từ tệp, hiệu năng và kiểm giấy phép bản cài. |
| 2 | **macOS Desktop** | Tiếp tục luồng soạn thảo chính của desktop. Dùng bản thử editor trên WKWebView từ giai đoạn Windows. | .dmg tải trực tiếp, ký Developer ID và notarize. | Kiểm tra bàn phím, phím tắt ⌘, clipboard và chọn chữ. Nhập được dự án từ Windows và xuất lại được. |
| 3 | **Android Companion** | Điện thoại trước. Ghi ý tưởng, đọc, tra Wiki và sửa nhanh theo phạm vi được nghiệm thu. | .aab qua Google Play, thử nghiệm kín trước phát hành. | Kiểm tra bàn phím, chọn tệp hệ thống, phục hồi khi app bị đưa xuống nền hoặc bị hệ điều hành đóng, và tương thích trang bộ nhớ 16 KB của thư viện native. |
| 4 | **iPad và iPhone** | Một ứng dụng cho hai dạng thiết bị. iPhone theo luồng đồng hành. iPad bổ sung bố cục cho màn hình lớn và hai khung khi đủ chỗ. | Build với Xcode trên macOS, TestFlight rồi App Store. | Kiểm tra WKWebView, bàn phím rời và cảm ứng, chọn và dán văn bản, trình chọn tệp và luồng phục hồi bản thảo. |
| 5 | **Linux Desktop** | Bắt đầu với Ubuntu/Debian x64. Chốt bản phân phối tối thiểu khi có ma trận kiểm thử. | .deb trước. Cân nhắc AppImage khi cần mở rộng. | Build trên nền thấp nhất đã chọn có WebKitGTK 4.1. Kiểm tra bộ gõ, cài đặt và các thao tác chính trên distro được công bố hỗ trợ. |

Trong lúc làm Windows, ưu tiên một bản thử editor trên **macOS và iPad thật**, đồng thời kiểm tra sớm luồng chọn tệp và lưu khi app xuống nền trên Android. Thử cùng một chương dài, cùng nội dung tiếng Việt và cùng gói dự án để nhận diện lỗi riêng của từng nền tảng.

## 4. Tiêu chí nghiệm thu

| Kiểm tra | Mục tiêu hoặc kết quả mong đợi |
|---|---|
| Windows khởi động nguội | Tối đa 2 giây đến lúc sửa được chương gần nhất trên laptop Windows 8 GB dùng làm máy chuẩn. |
| Tìm kiếm văn bản trên tập lớn | p95 tối đa 200 ms đến nhóm kết quả đầu tiên trên tập đã lập chỉ mục gồm khoảng 20.000 tài liệu, 20 triệu từ. Ghi phạm vi truy vấn và thử trên chức năng thực tế của bản build. |
| Editor chương dài | Thử chương 20.000 từ. Gõ Telex, thử thêm một bộ gõ có giai đoạn ghép ký tự, chọn văn bản, dán và undo trong lúc chỉ mục chạy nền. |
| Phục hồi khi buộc đóng | Mở đúng mốc đã báo lưu trong SQLite. Khôi phục vị trí cục bộ hợp lệ và để chỉ mục bắt kịp sau khi mở. |
| Sao lưu, xuất–nhập và nâng cấp | Thử chụp bộ tệp cuối phiên, ngắt lúc sao lưu, tạo bù đầu phiên và nhập bộ tệp hoàn chỉnh vào thư viện trống trên Windows. Đối chiếu ID, văn bản, quan hệ, mốc và tài nguyên. Kiểm nâng cấp từ phiên bản được hỗ trợ. Thử vòng chuyển qua hai nền tảng ở mốc mở nền tảng kế tiếp. |
| Dung lượng và RAM | Ghi dung lượng tải, dung lượng sau cài và RAM của cả cây tiến trình khi mở chương, tìm và lập chỉ mục. Lấy số đo Windows làm mốc so sánh. |

Các ngưỡng hiệu năng là mục tiêu nghiệm thu. Lưu đường cơ sở và kết quả đo theo cấu hình máy, tập dữ liệu và bản build. Báo p95 khi đủ lượt hợp lệ theo quy tắc hồ sơ 05. Mỗi bản công bố hệ điều hành tối thiểu, kiến trúc CPU, kênh phát hành và phạm vi đã nghiệm thu.

## 5. Bản quyền và phát hành thương mại

- Rà quyền phân phối thương mại trên đúng bản build. Đối chiếu lockfile, thành phần đóng gói, phụ thuộc gián tiếp, plugin, WebView2, font và tài sản. Bảng công nghệ ở §1 dùng để xác định các thành phần cần kiểm.
- Kèm `THIRD-PARTY-NOTICES.txt` trong bộ cài. Giữ văn bản giấy phép, thông báo bản quyền và NOTICE khi có yêu cầu. Dùng font hệ thống trong V1 để giảm số tài sản đưa vào bản cài.
- Tách quyền sử dụng Lilikan khỏi luồng mua hàng. Nếu bán trên App Store hoặc Google Play, kiểm tra chính sách thanh toán và điều kiện theo kênh, thị trường và thời điểm phát hành.
- Chốt danh sách phiên bản phụ thuộc, chứng chỉ ký, yêu cầu kỹ thuật của cửa hàng và phiên bản hệ điều hành tối thiểu khi có bản build thực tế.

## Tài liệu tham chiếu

- [Tauri · Các kênh phân phối](https://v2.tauri.app/distribute/) · [Windows Installer](https://v2.tauri.app/distribute/windows-installer/) · [Ký ứng dụng Windows](https://v2.tauri.app/distribute/sign/windows/) · [WebView theo nền tảng](https://v2.tauri.app/reference/webview-versions/) · [Plugin mobile](https://v2.tauri.app/develop/plugins/develop-mobile/)
- [Giấy phép Tauri](https://github.com/tauri-apps/tauri) · [Rust](https://rust-lang.org/policies/licenses/) · [Svelte](https://github.com/sveltejs/svelte) · [Vite](https://github.com/vitejs/vite) · [TypeScript](https://github.com/microsoft/TypeScript/blob/main/LICENSE.txt)
- [Giấy phép Tiptap](https://github.com/ueberdosis/tiptap) · [Thông báo giấy phép ProseMirror](https://github.com/ueberdosis/tiptap/blob/main/packages/pm/THIRD_PARTY_LICENSES.md) · [rusqlite](https://github.com/rusqlite/rusqlite/blob/master/Cargo.toml) · [SQLite](https://sqlite.org/copyright.html) · [FTS5](https://sqlite.org/fts5.html)
- [Điều khoản NSIS](https://nsis.sourceforge.io/License) · [Phân phối WebView2](https://learn.microsoft.com/microsoft-edge/webview2/concepts/distribution) · [Vòng đời WebView2 trên Windows](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-support-lifecycle)
- [macOS notarization](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution) · [TestFlight](https://developer.apple.com/testflight/) · [App Store Review Guidelines](https://developer.apple.com/app-store/review/guidelines/)
- [Phát hành Tauri trên Google Play](https://v2.tauri.app/distribute/google-play/) · [Android 16 KB](https://developer.android.com/guide/practices/page-sizes) · [Chính sách thanh toán Google Play](https://support.google.com/googleplay/android-developer/answer/9858738?hl=en) · [Linux AppImage](https://v2.tauri.app/distribute/appimage/)
