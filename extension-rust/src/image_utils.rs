use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, File, FileReader, HtmlCanvasElement, HtmlImageElement};

/// Resize any data-URL or raw base64 image using Canvas2D (max 1024px) and encode as JPEG 0.85.
/// Returns raw base64 (without `data:image/jpeg;base64,` prefix).
pub async fn resize_to_jpeg_base64(data_url_or_b64: &str) -> Result<String, String> {
    let data_url = if data_url_or_b64.starts_with("data:") {
        data_url_or_b64.to_string()
    } else {
        format!("data:image/jpeg;base64,{}", data_url_or_b64)
    };

    let window = web_sys::window().ok_or("No window")?;
    let document = window.document().ok_or("No document")?;
    let img: HtmlImageElement = document
        .create_element("img")
        .map_err(|_| "Failed to create img")?
        .dyn_into()
        .map_err(|_| "Not HtmlImageElement")?;

    let (tx, rx) = futures_channel::oneshot::<Result<(), String>>();
    let tx_cell = Rc::new(RefCell::new(Some(tx)));

    let tx_ok = tx_cell.clone();
    let onload = Closure::once(move || {
        if let Some(sender) = tx_ok.borrow_mut().take() {
            let _ = sender.send(Ok(()));
        }
    });

    let tx_err = tx_cell.clone();
    let onerror = Closure::once(move || {
        if let Some(sender) = tx_err.borrow_mut().take() {
            let _ = sender.send(Err("Image failed to decode".to_string()));
        }
    });

    img.set_onload(Some(onload.as_ref().unchecked_ref()));
    img.set_onerror(Some(onerror.as_ref().unchecked_ref()));
    img.set_src(&data_url);

    rx.await.map_err(|_| "Image load channel dropped".to_string())??;
    drop(onload);
    drop(onerror);

    let orig_w = img.natural_width().max(1);
    let orig_h = img.natural_height().max(1);
    let max_dim = 1024.0_f64;

    let scale = if orig_w as f64 > max_dim || orig_h as f64 > max_dim {
        (max_dim / orig_w as f64).min(max_dim / orig_h as f64)
    } else {
        1.0
    };

    let target_w = ((orig_w as f64) * scale).round().max(1.0) as u32;
    let target_h = ((orig_h as f64) * scale).round().max(1.0) as u32;

    let canvas: HtmlCanvasElement = document
        .create_element("canvas")
        .map_err(|_| "Failed to create canvas")?
        .dyn_into()
        .map_err(|_| "Not HtmlCanvasElement")?;
    canvas.set_width(target_w);
    canvas.set_height(target_h);

    let ctx: CanvasRenderingContext2d = canvas
        .get_context("2d")
        .map_err(|_| "2d context error")?
        .ok_or("No 2d context")?
        .dyn_into()
        .map_err(|_| "Not CanvasRenderingContext2d")?;

    // Fill white background for transparent PNGs before encoding as JPEG
    ctx.set_fill_style_str("#FFFFFF");
    ctx.fill_rect(0.0, 0.0, target_w as f64, target_h as f64);

    ctx.draw_image_with_html_image_element_and_dw_and_dh(
        &img,
        0.0,
        0.0,
        target_w as f64,
        target_h as f64,
    )
    .map_err(|_| "Canvas draw_image failed")?;

    // Step down JPEG quality if base64 exceeds ~2.4MB to avoid 413 Payload Too Large
    for quality in [0.85_f64, 0.68, 0.50] {
        let jpeg_url = canvas
            .to_data_url_with_type_and_encoder_options("image/jpeg", &JsValue::from_f64(quality))
            .map_err(|_| "Canvas to_data_url failed")?;

        if let Some((_, b64)) = jpeg_url.split_once(',') {
            if b64.len() <= 2_400_000 || quality <= 0.50 {
                return Ok(b64.to_string());
            }
        }
    }

    Err("Invalid JPEG data URL".to_string())
}

/// Read a browser `File` into a data URL string via `FileReader`.
pub async fn read_file_as_data_url(file: &File) -> Result<String, String> {
    let reader = FileReader::new().map_err(|_| "FileReader::new failed")?;
    let (tx, rx) = futures_channel::oneshot::<Result<String, String>>();
    let tx_cell = Rc::new(RefCell::new(Some(tx)));

    let reader_clone = reader.clone();
    let tx_ok = tx_cell.clone();
    let onload = Closure::once(move || {
        if let Some(sender) = tx_ok.borrow_mut().take() {
            let res = reader_clone
                .result()
                .ok()
                .and_then(|v| v.as_string())
                .ok_or_else(|| "Empty FileReader result".to_string());
            let _ = sender.send(res);
        }
    });

    let tx_err = tx_cell.clone();
    let onerror = Closure::once(move || {
        if let Some(sender) = tx_err.borrow_mut().take() {
            let _ = sender.send(Err("FileReader failed".to_string()));
        }
    });

    reader.set_onloadend(Some(onload.as_ref().unchecked_ref()));
    reader.set_onerror(Some(onerror.as_ref().unchecked_ref()));
    reader
        .read_as_data_url(file)
        .map_err(|_| "read_as_data_url failed")?;

    let res = rx.await.map_err(|_| "FileReader channel dropped".to_string())??;
    drop(onload);
    drop(onerror);
    Ok(res)
}

/// Minimal internal oneshot channel so we don't need an extra crate.
mod futures_channel {
    use std::cell::RefCell;
    use std::future::Future;
    use std::pin::Pin;
    use std::rc::Rc;
    use std::task::{Context, Poll, Waker};

    struct Inner<T> {
        val: Option<T>,
        waker: Option<Waker>,
        closed: bool,
    }

    pub struct Sender<T>(Rc<RefCell<Inner<T>>>);
    pub struct Receiver<T>(Rc<RefCell<Inner<T>>>);

    pub fn oneshot<T>() -> (Sender<T>, Receiver<T>) {
        let inner = Rc::new(RefCell::new(Inner {
            val: None,
            waker: None,
            closed: false,
        }));
        (Sender(inner.clone()), Receiver(inner))
    }

    impl<T> Sender<T> {
        pub fn send(self, value: T) -> Result<(), T> {
            let mut inner = self.0.borrow_mut();
            if inner.closed {
                return Err(value);
            }
            inner.val = Some(value);
            if let Some(w) = inner.waker.take() {
                w.wake();
            }
            Ok(())
        }
    }

    impl<T> Drop for Receiver<T> {
        fn drop(&mut self) {
            self.0.borrow_mut().closed = true;
        }
    }

    impl<T> Future for Receiver<T> {
        type Output = Result<T, ()>;

        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            let mut inner = self.0.borrow_mut();
            if let Some(v) = inner.val.take() {
                Poll::Ready(Ok(v))
            } else if inner.closed {
                Poll::Ready(Err(()))
            } else {
                inner.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}
