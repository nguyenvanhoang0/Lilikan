//! Môi trường WebView2 không gửi bản chụp lúc sập ra khỏi máy (P-G42).

use std::{
    path::{Path, PathBuf},
    sync::mpsc,
};

use webview2_com::{
    CoreWebView2EnvironmentOptions, CreateCoreWebView2EnvironmentCompletedHandler,
    Microsoft::Web::WebView2::Win32::{
        CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2Environment,
        ICoreWebView2Environment11, ICoreWebView2EnvironmentOptions,
        ICoreWebView2EnvironmentOptions3,
    },
    take_pwstr, wait_with_pump,
};
use windows::{
    Win32::{
        Foundation::{E_POINTER, E_UNEXPECTED},
        Globalization::{GetUserDefaultUILanguage, LCIDToLocaleName, LOCALE_ALLOW_NEUTRAL_NAMES},
        System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx},
    },
    core::{BOOL, Error, HSTRING, Interface, PCWSTR, PWSTR},
};

/// Tham số `wry` tự đặt khi không được đưa môi trường sẵn (wry 0.55, `webview2/mod.rs`): tắt menu nổi của Edge
/// và SmartScreen, cho phát âm thanh không cần thao tác. Nâng `wry` thì đối chiếu lại.
const BROWSER_ARGUMENTS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
     --autoplay-policy=no-user-gesture-required";

/// `LOCALE_NAME_MAX_LENGTH` của Windows.
const LOCALE_NAME_LENGTH: usize = 85;

/// Môi trường đã dựng xong, dựng và dùng trên luồng UI.
pub struct Environment {
    inner: ICoreWebView2Environment,
    crash_reports_stay_local: bool,
    crash_report_directory: Option<PathBuf>,
}

// SAFETY: đối tượng COM chỉ được gọi trên luồng UI. Luồng dựng cửa sổ chỉ chuyển giá trị này về lại luồng UI
// qua bộ dựng của Tauri, không gọi phương thức nào của nó.
#[allow(
    unsafe_code,
    reason = "Ngoại lệ của P-G42 để chuyển môi trường qua luồng dựng cửa sổ"
)]
unsafe impl Send for Environment {}

impl Environment {
    /// Dựng môi trường với đúng các tùy chọn `wry` tự đặt, thêm `IsCustomCrashReportingEnabled`. Gọi trên luồng
    /// UI. Trả lỗi COM khi WebView2 của máy không dựng được môi trường.
    #[allow(
        unsafe_code,
        reason = "Ngoại lệ của P-G42 cho việc dựng môi trường WebView2"
    )]
    pub fn create(data_directory: &Path) -> webview2_com::Result<Self> {
        // SAFETY: chỉ chọn kiểu COM của luồng này, như `wry` làm trước khi dựng WebView; đã chọn rồi thì bỏ qua.
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let options = CoreWebView2EnvironmentOptions::default();
        // SAFETY: `options` chưa được chia sẻ với luồng hay đối tượng COM nào khác.
        unsafe {
            options.set_additional_browser_arguments(BROWSER_ARGUMENTS.into());
            options.set_language(display_language());
            options.set_is_custom_crash_reporting_enabled(true);
        }
        let options = ICoreWebView2EnvironmentOptions::from(options);
        let (sender, receiver) = mpsc::channel();
        let completed = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
            move |error, environment| {
                let result = error.and_then(|()| environment.ok_or_else(|| E_POINTER.into()));
                sender.send(result).map_err(|_| Error::from(E_UNEXPECTED))
            },
        ));
        // SAFETY: mọi tham số còn sống tới khi callback chạy; COM giữ tham chiếu tới tùy chọn và callback.
        unsafe {
            CreateCoreWebView2EnvironmentWithOptions(
                PCWSTR::null(),
                &HSTRING::from(data_directory),
                &options,
                &completed,
            )?;
        }
        let inner = wait_with_pump(receiver)??;
        let crash_report_directory = crash_report_directory(&inner);
        Ok(Self {
            // Bản WebView2 trước khi có tùy chọn này vẫn dựng được môi trường nhưng lặng lẽ bỏ qua nó. Giao diện
            // `Environment11` ra cùng bản với tùy chọn (1.0.1518.46), nên thiếu nó là tùy chọn không được nhận.
            crash_reports_stay_local: custom_crash_reporting(&options)
                && crash_report_directory.is_some(),
            crash_report_directory,
            inner,
        })
    }

    /// WebView2 của máy có nhận tùy chọn giữ bản chụp lúc sập ở lại máy hay không.
    pub fn crash_reports_stay_local(&self) -> bool {
        self.crash_reports_stay_local
    }

    /// Thư mục WebView2 để lại bản chụp lúc sập.
    pub fn crash_report_directory(&self) -> Option<&Path> {
        self.crash_report_directory.as_deref()
    }

    /// Giao cho bộ dựng cửa sổ của Tauri.
    pub fn into_inner(self) -> ICoreWebView2Environment {
        self.inner
    }
}

/// Địa chỉ của đối tượng môi trường, để bộ thử so môi trường của một cửa sổ với môi trường đã dựng.
pub fn identity(environment: &ICoreWebView2Environment) -> usize {
    environment.as_raw() as usize
}

#[allow(
    unsafe_code,
    reason = "Ngoại lệ của P-G42 để đọc lại tùy chọn đã đưa cho WebView2"
)]
fn custom_crash_reporting(options: &ICoreWebView2EnvironmentOptions) -> bool {
    let mut enabled = BOOL::default();
    options
        .cast::<ICoreWebView2EnvironmentOptions3>()
        // SAFETY: `enabled` là ô ghi đúng kiểu, còn sống trong lời gọi.
        .and_then(|options| unsafe { options.IsCustomCrashReportingEnabled(&mut enabled) })
        .is_ok()
        && enabled.as_bool()
}

#[allow(
    unsafe_code,
    reason = "Ngoại lệ của P-G42 để hỏi nơi để bản chụp lúc sập"
)]
fn crash_report_directory(environment: &ICoreWebView2Environment) -> Option<PathBuf> {
    let environment = environment.cast::<ICoreWebView2Environment11>().ok()?;
    let mut path = PWSTR::null();
    // SAFETY: `path` là ô ghi đúng kiểu; chuỗi WebView2 cấp được `take_pwstr` nhận và giải phóng.
    unsafe { environment.FailureReportFolderPath(&mut path) }.ok()?;
    Some(PathBuf::from(take_pwstr(path))).filter(|path| path.is_absolute())
}

/// Ngôn ngữ hiển thị của tài khoản Windows, thẻ BCP 47, lấy như `wry`. Trống khi Windows không trả lời.
#[allow(
    unsafe_code,
    reason = "Ngoại lệ của P-G42 để đọc ngôn ngữ hiển thị của Windows"
)]
pub fn display_language() -> String {
    let mut name = [0; LOCALE_NAME_LENGTH];
    // SAFETY: Windows chỉ ghi trong độ dài của `name`.
    let written = unsafe {
        LCIDToLocaleName(
            u32::from(GetUserDefaultUILanguage()),
            Some(&mut name),
            LOCALE_ALLOW_NEUTRAL_NAMES,
        )
    };
    // Độ dài trả về tính cả ký tự kết thúc chuỗi.
    let length = usize::try_from(written).unwrap_or(0).saturating_sub(1);
    String::from_utf16_lossy(&name[..length])
}

#[cfg(test)]
mod tests {
    use super::*;

    // Nghiệm thu P-G42 ca P1: đọc lại từ môi trường thật trên Windows của CI.
    #[test]
    #[allow(unsafe_code, reason = "Bộ thử đọc lại thuộc tính COM")]
    fn g42_the_environment_keeps_crash_reports_on_this_machine() {
        let directory = tempfile::tempdir().unwrap();
        let environment = Environment::create(directory.path()).unwrap();
        assert!(environment.crash_reports_stay_local());
        // Nơi để bản chụp nằm trong thư mục dữ liệu đã đưa, nên thư mục đó cũng được nhận.
        let reports = environment.crash_report_directory().unwrap();
        assert!(reports.starts_with(directory.path()), "{reports:?}");
    }

    #[test]
    #[allow(unsafe_code, reason = "Bộ thử đọc lại thuộc tính COM")]
    fn g42_the_options_match_what_wry_would_set() {
        let options = CoreWebView2EnvironmentOptions::default();
        unsafe {
            options.set_additional_browser_arguments(BROWSER_ARGUMENTS.into());
            options.set_language(display_language());
        }
        let options = ICoreWebView2EnvironmentOptions::from(options);
        assert!(!custom_crash_reporting(&options));
        let mut arguments = PWSTR::null();
        let mut language = PWSTR::null();
        unsafe {
            options.AdditionalBrowserArguments(&mut arguments).unwrap();
            options.Language(&mut language).unwrap();
        }
        assert_eq!(
            take_pwstr(arguments),
            "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
             --autoplay-policy=no-user-gesture-required"
        );
        assert!(!take_pwstr(language).is_empty());
    }
}
