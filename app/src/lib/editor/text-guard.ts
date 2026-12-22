// 17 §6.8, MHT-12: tab và xuống dòng hợp lệ; surrogate lẻ hoặc ký tự điều khiển khác làm hỏng cả lượt nhập.
export const INVALID_TEXT = /(?![\t\n\r])[\p{Cc}\p{Cs}]/u;
