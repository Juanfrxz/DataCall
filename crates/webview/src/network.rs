//! Filter all controllers, including sign-in, workers and embedded documents.
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{WebResourceRequestedEventHandler, take_pwstr};
use windows::core::{HSTRING, Interface, PWSTR, w};

pub(crate) fn arguments() -> String {
    // Block DNS for other origins even on browser paths outside WebResourceRequested.
    let mut rules = String::from("MAP * ~NOTFOUND");
    for domain in session::local_network::DOMAINS {
        rules.push_str(&format!(",EXCLUDE {domain},EXCLUDE *.{domain}"));
    }
    format!(
        "{} --disable-quic --dns-prefetch-disable --force-webrtc-ip-handling-policy=disable_non_proxied_udp --host-resolver-rules=\"{}\"",
        crate::BROWSER_ARGUMENTS,
        rules
    )
}

pub(crate) fn install(
    webview: &ICoreWebView2,
    environment: &ICoreWebView2Environment,
) -> windows::core::Result<()> {
    unsafe {
        webview
            .cast::<ICoreWebView2_22>()?
            .AddWebResourceRequestedFilterWithRequestSourceKinds(
                &HSTRING::from("*"),
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
                COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
            )?;
    }
    let environment = environment.clone();
    let handler = WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else { return Ok(()) };
        let request = unsafe { args.Request() }?;
        let mut uri = PWSTR::null();
        unsafe { request.Uri(&mut uri) }?;
        let uri = take_pwstr(uri);
        let allowed = uri.starts_with("data:")
            || uri.starts_with("blob:")
            || uri == "about:blank"
            || session::trusted_url::local_https(&uri).is_some()
            || uri.strip_prefix("wss://").is_some_and(|rest| {
                session::trusted_url::local_https(&format!("https://{rest}")).is_some()
            });
        if allowed {
            return Ok(());
        }
        let denied = unsafe {
            environment.CreateWebResourceResponse(
                None,
                403,
                w!("Forbidden"),
                w!("Cache-Control: no-store"),
            )
        }?;
        unsafe { args.SetResponse(&denied) }
    }));
    let mut token = 0;
    unsafe { webview.add_WebResourceRequested(&handler, &mut token) }
}
