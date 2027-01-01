// Bộ nhớ tạm của Windows trả xuống dòng CRLF; đưa về LF ngay khi đọc.
export const clipboardText = async (page) =>
  (await page.evaluate(() => navigator.clipboard.readText())).replaceAll(
    "\r\n",
    "\n",
  );
