//! Bọc đăng ký `ProcessFailed` (P-B16) và dựng môi trường WebView2 (P-G42) bằng giao diện an toàn cho
//! adapter Windows.

#![cfg(windows)]

mod environment;

pub use environment::{Environment, display_language, identity};
pub use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Environment;

use webview2_com::{
    Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PROCESS_FAILED_KIND, COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE, ICoreWebView2Controller,
    },
    ProcessFailedEventHandler,
};

/// Các lỗi của trang chính có thể phải mở lại giao diện.
#[derive(Clone, Copy)]
pub enum Failure {
    Browser,
    Renderer,
    /// Trang không phản hồi. WebView2 báo lặp lại vài giây một lần khi trang còn treo.
    Unresponsive,
}

/// Đăng ký một lần trong callback `with_webview` trên luồng sở hữu controller. WebView2 giữ
/// callback tới khi hủy controller. Trả lỗi COM khi đăng ký không thành công.
#[allow(
    unsafe_code,
    reason = "Ngoại lệ đã duyệt của P-B16 cho đăng ký ProcessFailed trên Windows"
)]
pub fn on_failure(
    controller: ICoreWebView2Controller,
    handler: impl Fn(Failure) + 'static,
) -> webview2_com::Result<()> {
    // SAFETY: controller có tham chiếu sống trên luồng UI do Tauri cấp trong `with_webview`.
    let webview = unsafe { controller.CoreWebView2()? };
    let callback = ProcessFailedEventHandler::create(Box::new(move |_, args| {
        if let Some(args) = args {
            let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
            // SAFETY: COM cấp args còn sống trên luồng gọi, `kind` là ô ghi đúng kiểu.
            unsafe { args.ProcessFailedKind(&mut kind)? };
            match kind {
                COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED => {
                    handler(Failure::Browser)
                }
                COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED => {
                    handler(Failure::Renderer)
                }
                COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE => {
                    handler(Failure::Unresponsive)
                }
                _ => {}
            }
        }
        Ok(())
    }));
    let mut token = 0;
    // SAFETY: webview và callback vẫn sống trên luồng UI, COM giữ thêm tham chiếu callback.
    unsafe { webview.add_ProcessFailed(&callback, &mut token)? };
    Ok(())
}
