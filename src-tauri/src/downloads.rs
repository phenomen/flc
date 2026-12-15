//! Asks where to save the files a Foundry window downloads (chat logs, exported actors, ...).
//! Without this, both webviews save to the default downloads folder without saying so.

/// CEF shows its native "Save as" dialog when a download handler accepts the download and leaves
/// the destination alone.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub fn accept(_webview: tauri::Webview, _event: tauri::webview::DownloadEvent<'_>) -> bool {
    true
}

/// WebView2 can't show a save dialog for downloads, so show our own and hand it the answer.
///
/// This doesn't use Tauri's `on_download`, as that needs the path before the event handler
/// returns: the dialog would have to run a nested message loop inside a WebView2 event, which
/// WebView2 doesn't support. A deferral lets the download wait instead.
#[cfg(target_os = "windows")]
pub fn ask_where_to_save(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    let dialog_parent = window.clone();
    window.with_webview(move |webview| {
        let Some(webview) = webview.downcast_ref::<tauri_runtime_wry::Webview>() else {
            return;
        };
        if let Err(error) = windows::register(&webview.controller(), dialog_parent) {
            eprintln!("Failed to register the download handler: {error}");
        }
    })
}

#[cfg(target_os = "windows")]
mod windows {
    use std::path::PathBuf;

    use tauri::{Manager, WebviewWindow};
    use tauri_plugin_dialog::DialogExt;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_4, ICoreWebView2Controller, ICoreWebView2Deferral,
        ICoreWebView2DownloadStartingEventArgs,
    };
    use webview2_com::{DownloadStartingEventHandler, take_pwstr};
    use windows_core::{HSTRING, Interface, PWSTR, Result};

    /// A download waiting for the user to pick a destination.
    struct PendingDownload {
        args: ICoreWebView2DownloadStartingEventArgs,
        deferral: ICoreWebView2Deferral,
    }

    // SAFETY: WebView2 objects may only be used on the main thread. The dialog's callback runs on
    // another thread, which only carries this value back to the main thread.
    unsafe impl Send for PendingDownload {}

    impl PendingDownload {
        /// Resumes the download into `path`, or cancels it. Main thread only.
        fn finish(self, path: Option<PathBuf>) -> Result<()> {
            unsafe {
                let result = match path {
                    Some(path) => self.args.SetResultFilePath(&HSTRING::from(path.as_path())),
                    None => self.args.SetCancel(true),
                };
                // Always complete the deferral, or the download hangs forever.
                self.deferral.Complete().and(result)
            }
        }
    }

    pub fn register(controller: &ICoreWebView2Controller, window: WebviewWindow) -> Result<()> {
        let handler = DownloadStartingEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else {
                return Ok(());
            };
            let suggested = unsafe {
                let mut path = PWSTR::null();
                args.ResultFilePath(&mut path)?;
                PathBuf::from(take_pwstr(path))
            };
            let deferral = unsafe { args.GetDeferral()? };
            ask(&window, suggested, PendingDownload { args, deferral });
            Ok(())
        }));

        unsafe {
            let webview: ICoreWebView2_4 = controller.CoreWebView2()?.cast()?;
            webview.add_DownloadStarting(&handler, &mut Default::default())
        }
    }

    fn ask(window: &WebviewWindow, suggested: PathBuf, download: PendingDownload) {
        let mut dialog = window.dialog().file().set_parent(window);
        if let Some(name) = suggested.file_name() {
            dialog = dialog.set_file_name(name.to_string_lossy());
        }
        if let Some(directory) = suggested.parent() {
            dialog = dialog.set_directory(directory);
        }

        let window = window.clone();
        dialog.save_file(move |path| {
            let path = path.and_then(|path| path.into_path().ok());
            let _ = window.run_on_main_thread(move || {
                if let Err(error) = download.finish(path) {
                    eprintln!("Failed to resume the download: {error}");
                }
            });
        });
    }
}
