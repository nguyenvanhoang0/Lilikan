//! Bọc đăng ký `ProcessFailed` của WebView2 bằng giao diện an toàn cho adapter Windows (P-B16).

#![cfg(windows)]

use webview2_com::{
    Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PROCESS_FAILED_KIND, COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED, COREWEBVIEW2_WEB_ERROR_STATUS,
        ICoreWebView2Controller,
    },
    NavigationCompletedEventHandler, NavigationStartingEventHandler, ProcessFailedEventHandler,
};

/// Chỉ các lỗi làm mất tiến trình hiển thị của trang chính cần mở lại giao diện.
#[derive(Clone, Copy)]
pub enum Failure {
    Browser,
    Renderer,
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

/// Sự kiện điều hướng gốc của WebView2 (nhánh đo P-B89, không gộp).
#[derive(Clone, Copy)]
pub enum Navigation {
    Starting { id: u64 },
    Completed { id: u64, success: bool, status: i32 },
}

/// Đăng ký hai sự kiện điều hướng trong callback `with_webview`. Trả lỗi COM khi đăng ký hỏng.
#[allow(
    unsafe_code,
    reason = "Ngoại lệ tạm của P-B89 cho nhánh đo điều hướng, không gộp vào main"
)]
pub fn on_navigation(
    controller: ICoreWebView2Controller,
    handler: impl Fn(Navigation) + Clone + 'static,
) -> webview2_com::Result<()> {
    // SAFETY: controller có tham chiếu sống trên luồng UI do Tauri cấp trong `with_webview`.
    let webview = unsafe { controller.CoreWebView2()? };
    let started = handler.clone();
    let starting = NavigationStartingEventHandler::create(Box::new(move |_, args| {
        if let Some(args) = args {
            let mut id = 0;
            // SAFETY: COM cấp args còn sống trên luồng gọi, `id` là ô ghi đúng kiểu.
            unsafe { args.NavigationId(&mut id)? };
            started(Navigation::Starting { id });
        }
        Ok(())
    }));
    let completed = NavigationCompletedEventHandler::create(Box::new(move |_, args| {
        if let Some(args) = args {
            let mut id = 0;
            let mut success = Default::default();
            let mut status = COREWEBVIEW2_WEB_ERROR_STATUS::default();
            // SAFETY: COM cấp args còn sống trên luồng gọi, ba ô ghi đúng kiểu.
            unsafe {
                args.NavigationId(&mut id)?;
                args.IsSuccess(&mut success)?;
                args.WebErrorStatus(&mut status)?;
            }
            handler(Navigation::Completed {
                id,
                success: success.as_bool(),
                status: status.0,
            });
        }
        Ok(())
    }));
    let mut token = 0;
    // SAFETY: webview và callback vẫn sống trên luồng UI, COM giữ thêm tham chiếu callback.
    unsafe {
        webview.add_NavigationStarting(&starting, &mut token)?;
        webview.add_NavigationCompleted(&completed, &mut token)?;
    }
    Ok(())
}
