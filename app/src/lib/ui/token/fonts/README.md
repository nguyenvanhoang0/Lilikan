# Source Serif 4 dùng ngoại tuyến

- Gói `@fontsource-variable/source-serif-4@5.3.2` từ npm, chép ngày 11/12/2026. Phiên bản khai trong các tệp phông là Source Serif 4 `4.004`. [Gói gốc](https://www.npmjs.com/package/@fontsource-variable/source-serif-4/v/5.3.2)
- Sáu tệp WOFF2 chép nguyên bản từ `files/` của gói, gồm `latin`, `latin-ext` và `vietnamese` cho trục `wght` ở kiểu thường và nghiêng. `fonts.css` dùng dải ký tự từ `wght.css` và `wght-italic.css` của gói, bổ sung các dấu tổ hợp tiếng Việt để Chromium dùng Source Serif 4 cho cả cụm NFD.
- `OFL.txt` lấy từ giấy phép Adobe ở tag `4.004`, gồm thông báo bản quyền Adobe, tên dành riêng `Source` và toàn văn SIL Open Font License 1.1. Vite sao chép bản cùng nội dung từ `app/public/THIRD-PARTY-NOTICES.txt` vào `app/dist`. [Giấy phép gốc](https://github.com/adobe-fonts/source-serif/blob/4.004/LICENSE.md)
