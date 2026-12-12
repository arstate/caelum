use js_sys::Promise;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = scrapeImages)]
    fn js_scrape_images() -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = onStorageSync)]
    fn js_on_storage_sync(cb: &Closure<dyn FnMut(String)>);

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = fetchImageBase64)]
    fn js_fetch_image_base64(url: &str) -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = scrapeTrends)]
    fn js_scrape_trends(options_json: &str) -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = closeTrendsTabs)]
    fn js_close_trends_tabs() -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = storageGet)]
    fn js_storage_get(keys_json: &str) -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = storageSet)]
    fn js_storage_set(obj_json: &str) -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = copyText)]
    fn js_copy_text(text: &str) -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = onExtMessage)]
    fn js_on_ext_message(cb: &Closure<dyn FnMut(String)>);

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = getAppVersion)]
    fn js_get_app_version() -> String;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = getExtensionId)]
    fn js_get_extension_id() -> String;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = checkNativeUpdater)]
    fn js_check_native_updater() -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = getPlatformOs)]
    fn js_get_platform_os() -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = checkUpdates)]
    fn js_check_updates() -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = applyNativeUpdate)]
    fn js_apply_native_update(download_url: &str) -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = openExtensionsPage)]
    fn js_open_extensions_page() -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = generateFlowImage)]
    fn js_generate_flow_image(payload_json: &str) -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = syncFlowSettings)]
    fn js_sync_flow_settings(payload_json: &str) -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = syncFlowProject)]
    fn js_sync_flow_project(project_url: &str) -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = deleteFlowBatch)]
    fn js_delete_flow_batch(payload_json: &str) -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = openExternalUrl)]
    fn js_open_external_url(url: &str) -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = openFullscreenTab)]
    fn js_open_fullscreen_tab() -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = closeCurrentTab)]
    fn js_close_current_tab() -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = downloadFile)]
    fn js_download_file(url: &str, filename: &str) -> Promise;

    #[wasm_bindgen(js_name = __setVelarisBgEnabled)]
    fn js_set_velaris_bg_enabled(enabled: bool);

    #[wasm_bindgen(js_namespace = ["window", "__caelumEffortSlider"], js_name = mount)]
    fn js_mount_effort_slider(
        container: &web_sys::HtmlElement,
        initial_level: &str,
        on_change: &Closure<dyn FnMut(String)>,
    );

    #[wasm_bindgen(js_namespace = ["window", "__caelumEffortSlider"], js_name = setLevel)]
    fn js_set_effort_slider_level(container: &web_sys::HtmlElement, level: &str);
}

pub fn set_velaris_bg_enabled(enabled: bool) {
    js_set_velaris_bg_enabled(enabled);
}

pub fn mount_effort_slider<F>(
    container: &web_sys::HtmlElement,
    initial_level: &str,
    mut on_change: F,
) where
    F: FnMut(String) + 'static,
{
    let cb = Closure::wrap(Box::new(move |lvl: String| {
        on_change(lvl);
    }) as Box<dyn FnMut(String)>);
    js_mount_effort_slider(container, initial_level, &cb);
    cb.forget();
}

pub fn set_effort_slider_level(container: &web_sys::HtmlElement, level: &str) {
    js_set_effort_slider_level(container, level);
}

fn err_str(e: JsValue) -> String {
    e.as_string()
        .or_else(|| js_sys::JSON::stringify(&e).ok().and_then(|s| s.as_string()))
        .unwrap_or_else(|| "JS bridge error".to_string())
}

pub async fn scrape_images() -> Result<String, String> {
    let val = JsFuture::from(js_scrape_images()).await.map_err(err_str)?;
    val.as_string().ok_or_else(|| "Invalid scrapeImages response".to_string())
}

pub fn register_storage_sync_listener<F>(mut handler: F)
where
    F: FnMut(String) + 'static,
{
    let cb = Closure::wrap(Box::new(move |delta: String| {
        handler(delta);
    }) as Box<dyn FnMut(String)>);
    js_on_storage_sync(&cb);
    cb.forget();
}

pub async fn fetch_image_base64(url: &str) -> Result<String, String> {
    let val = JsFuture::from(js_fetch_image_base64(url)).await.map_err(err_str)?;
    val.as_string().ok_or_else(|| "Invalid fetchImageBase64 response".to_string())
}

pub async fn scrape_trends(options_json: &str) -> Result<String, String> {
    let val = JsFuture::from(js_scrape_trends(options_json)).await.map_err(err_str)?;
    val.as_string().ok_or_else(|| "Invalid scrapeTrends response".to_string())
}

pub async fn close_trends_tabs() -> Result<(), String> {
    let _ = JsFuture::from(js_close_trends_tabs()).await.map_err(err_str)?;
    Ok(())
}

pub async fn storage_get(keys: &[&str]) -> Result<String, String> {
    let json = serde_json::to_string(keys).map_err(|e| e.to_string())?;
    let val = JsFuture::from(js_storage_get(&json)).await.map_err(err_str)?;
    Ok(val.as_string().unwrap_or_else(|| "{}".to_string()))
}

pub async fn storage_set(obj_json: &str) -> Result<(), String> {
    let _ = JsFuture::from(js_storage_set(obj_json)).await.map_err(err_str)?;
    Ok(())
}

pub async fn copy_text(text: &str) -> Result<bool, String> {
    let val = JsFuture::from(js_copy_text(text)).await.map_err(err_str)?;
    Ok(val.as_bool().unwrap_or(false))
}

pub fn register_ext_message_listener<F>(mut handler: F)
where
    F: FnMut(String) + 'static,
{
    let cb = Closure::wrap(Box::new(move |msg: String| {
        handler(msg);
    }) as Box<dyn FnMut(String)>);
    js_on_ext_message(&cb);
    cb.forget();
}

pub fn get_app_version() -> String {
    js_get_app_version()
}

pub fn get_extension_id() -> String {
    js_get_extension_id()
}

pub async fn check_native_updater() -> bool {
    match JsFuture::from(js_check_native_updater()).await {
        Ok(val) => val.as_bool().unwrap_or(false),
        Err(_) => false,
    }
}

pub async fn get_platform_os() -> String {
    JsFuture::from(js_get_platform_os())
        .await
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_else(|| "linux".to_string())
}

pub async fn check_updates() -> Result<String, String> {
    let val = JsFuture::from(js_check_updates()).await.map_err(err_str)?;
    val.as_string().ok_or_else(|| "Invalid checkUpdates response".to_string())
}

pub async fn apply_native_update(download_url: &str) -> Result<String, String> {
    let val = JsFuture::from(js_apply_native_update(download_url)).await.map_err(err_str)?;
    val.as_string().ok_or_else(|| "Invalid applyNativeUpdate response".to_string())
}

pub async fn open_extensions_page() -> Result<String, String> {
    let val = JsFuture::from(js_open_extensions_page()).await.map_err(err_str)?;
    val.as_string().ok_or_else(|| "Invalid openExtensionsPage response".to_string())
}

pub async fn generate_flow_image(payload_json: &str) -> Result<String, String> {
    let val = JsFuture::from(js_generate_flow_image(payload_json))
        .await
        .map_err(err_str)?;
    val.as_string()
        .ok_or_else(|| "Invalid generateFlowImage response".to_string())
}

pub async fn sync_flow_settings(payload_json: &str) -> bool {
    match JsFuture::from(js_sync_flow_settings(payload_json)).await {
        Ok(val) => val.as_bool().unwrap_or(false),
        Err(_) => false,
    }
}

pub async fn sync_flow_project(project_url: &str) -> Result<String, String> {
    let val = JsFuture::from(js_sync_flow_project(project_url))
        .await
        .map_err(err_str)?;
    val.as_string()
        .ok_or_else(|| "Invalid syncFlowProject response".to_string())
}

pub async fn delete_flow_batch(payload_json: &str) -> Result<String, String> {
    let val = JsFuture::from(js_delete_flow_batch(payload_json))
        .await
        .map_err(err_str)?;
    val.as_string()
        .ok_or_else(|| "Invalid deleteFlowBatch response".to_string())
}

pub async fn open_external_url(url: &str) -> Result<(), String> {
    let _ = JsFuture::from(js_open_external_url(url))
        .await
        .map_err(err_str)?;
    Ok(())
}

pub async fn open_fullscreen_tab() -> Result<bool, String> {
    let val = JsFuture::from(js_open_fullscreen_tab())
        .await
        .map_err(err_str)?;
    Ok(val.as_bool().unwrap_or(false))
}

#[allow(dead_code)]
pub async fn close_current_tab() -> Result<bool, String> {
    let val = JsFuture::from(js_close_current_tab())
        .await
        .map_err(err_str)?;
    Ok(val.as_bool().unwrap_or(false))
}

#[allow(dead_code)]
pub async fn download_file(url: &str, filename: &str) -> Result<String, String> {
    let val = JsFuture::from(js_download_file(url, filename))
        .await
        .map_err(err_str)?;
    Ok(val.as_string().unwrap_or_default())
}
