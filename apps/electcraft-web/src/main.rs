//! ElectCraft in the browser (WebAssembly): edit `.ecsch` projects, save,
//! export SVG/PDF/DXF, print via PDF download and load the bundled examples.

#[cfg(target_arch = "wasm32")]
mod web {
    use eframe::egui;
    use electcraft_ui::{ElectApp, OpenedFile, Platform, SaveKind};
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;
    use craft_web_host::web::{Host, Message};
    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;
    use wasm_bindgen::closure::Closure;
    use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, HtmlCanvasElement, HtmlInputElement};

    pub struct WebPlatform {
        opened: Rc<RefCell<VecDeque<OpenedFile>>>,
        dirty: Rc<Cell<bool>>,
        host: Option<Host>,
        save_requested: Rc<Cell<bool>>,
    }

    impl WebPlatform {
        pub fn new(ctx: &egui::Context) -> Self {
            let dirty = Rc::new(Cell::new(false));
            let opened: Rc<RefCell<VecDeque<OpenedFile>>> = Rc::new(RefCell::new(VecDeque::new()));
            let save_requested = Rc::new(Cell::new(false));
            // Ask the browser to confirm before leaving/closing the tab when
            // there are unsaved changes.
            #[cfg(target_arch = "wasm32")]
            if let Some(window) = web_sys::window() {
                let flag = dirty.clone();
                let on_before_unload = Closure::<dyn FnMut(web_sys::Event)>::new(
                    move |event: web_sys::Event| {
                        if flag.get() {
                            event.prevent_default();
                            let _ = js_sys::Reflect::set(
                                event.as_ref(),
                                &wasm_bindgen::JsValue::from_str("returnValue"),
                                &wasm_bindgen::JsValue::from_str(
                                    "Hai modifiche non salvate in ElectCraft.",
                                ),
                            );
                        }
                    },
                );
                let _ = window.add_event_listener_with_callback(
                    "beforeunload",
                    on_before_unload.as_ref().unchecked_ref(),
                );
                on_before_unload.forget();
            }
            let canvas = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.get_element_by_id("electcraft_canvas"));
            let host = canvas.and_then(|canvas| Host::connect("electcraft", &canvas));
            if let Some(host) = host.clone() {
                let queue = opened.clone();
                let ctx_in = ctx.clone();
                let host_in = host.clone();
                host.listen(move |message| match message {
                    Message::Open { name, data } => match data.bytes(64 << 20) {
                        Ok(bytes) => {
                            let mut name = name.unwrap_or_else(|| "progetto.ecsch".to_string());
                            if !name.to_ascii_lowercase().ends_with(".ecsch") {
                                name.push_str(".ecsch");
                            }
                            let path = PathBuf::from(&name);
                            queue.borrow_mut().push_back(OpenedFile {
                                name,
                                bytes,
                                path: Some(path),
                            });
                            ctx_in.request_repaint();
                        }
                        Err(error) => {
                            let _ = host_in.post_failed(
                                &format!("impossibile aprire il progetto: {error:?}"),
                                None,
                            );
                        }
                    },
                    _ => {}
                });

                let save_flag = save_requested.clone();
                let ctx_ctl = ctx.clone();
                let api = js_sys::Object::new();
                let execute = Closure::<dyn FnMut(String, JsValue) -> js_sys::Promise>::new(
                    move |command: String, _params: JsValue| match command.as_str() {
                        "file.save" | "file.save_as" => {
                            save_flag.set(true);
                            ctx_ctl.request_repaint();
                            js_sys::Promise::resolve(&JsValue::UNDEFINED)
                        }
                        other => js_sys::Promise::reject(&JsValue::from_str(&format!(
                            "comando non supportato: {other}"
                        ))),
                    },
                );
                let _ = js_sys::Reflect::set(&api, &JsValue::from_str("execute"), execute.as_ref());
                execute.forget();
                if let Some(window) = web_sys::window() {
                    let _ = js_sys::Reflect::set(&window, &JsValue::from_str("electcraft"), &api);
                }
                let _ = host.post_ready(env!("CARGO_PKG_VERSION"), false);
            }
            Self {
                opened,
                dirty,
                host,
                save_requested,
            }
        }
    }

    fn download(name: &str, bytes: &[u8], mime: &str) -> Result<(), String> {
        let window = web_sys::window().ok_or_else(|| "no browser window".to_string())?;
        let document = window.document().ok_or_else(|| "no document".to_string())?;
        let parts = js_sys::Array::new();
        let data = js_sys::Uint8Array::from(bytes);
        let value: wasm_bindgen::JsValue = data.into();
        parts.push(&value);
        let parts_value: wasm_bindgen::JsValue = parts.into();
        let bag = BlobPropertyBag::new();
        bag.set_type(mime);
        let blob = Blob::new_with_u8_array_sequence_and_options(&parts_value, &bag)
            .map_err(|e| format!("{e:?}"))?;
        let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(|e| format!("{e:?}"))?;
        let anchor: HtmlAnchorElement = document
            .create_element("a")
            .map_err(|e| format!("{e:?}"))?
            .dyn_into::<HtmlAnchorElement>()
            .map_err(|_| "cannot create download link".to_string())?;
        anchor.set_href(&url);
        anchor.set_download(name);
        if let Some(body) = document.body() {
            let _ = body.append_child(&anchor);
        }
        anchor.click();
        anchor.remove();
        let _ = web_sys::Url::revoke_object_url(&url);
        Ok(())
    }

    impl Platform for WebPlatform {
        fn request_open(&mut self, ctx: &egui::Context) {
            let Some(window) = web_sys::window() else {
                return;
            };
            let Some(document) = window.document() else {
                return;
            };
            let Ok(element) = document.create_element("input") else {
                return;
            };
            let Ok(input) = element.dyn_into::<HtmlInputElement>() else {
                return;
            };
            input.set_type("file");
            input.set_accept(".ecsch,.json");
            let _ = input.set_attribute("hidden", "");
            if let Some(body) = document.body() {
                let _ = body.append_child(&input);
            }
            let input_for_change = input.clone();
            let queue = self.opened.clone();
            let ctx = ctx.clone();
            let onchange = Closure::<dyn FnMut()>::new(move || {
                let Some(files) = input_for_change.files() else {
                    return;
                };
                if files.length() == 0 {
                    return;
                }
                let Some(file) = files.get(0) else { return };
                let name = file.name();
                let queue = queue.clone();
                let ctx = ctx.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    if let Ok(value) =
                        wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await
                    {
                        let bytes = js_sys::Uint8Array::new(&value).to_vec();
                        queue.borrow_mut().push_back(OpenedFile {
                            name,
                            bytes,
                            path: None,
                        });
                        ctx.request_repaint();
                    }
                });
            });
            let _ =
                input.add_event_listener_with_callback("change", onchange.as_ref().unchecked_ref());
            onchange.forget();
            input.click();
        }

        fn poll_open(&mut self) -> Option<OpenedFile> {
            self.opened.borrow_mut().pop_front()
        }

        fn save_as(
            &mut self,
            kind: SaveKind,
            suggested_name: &str,
            bytes: &[u8],
        ) -> Result<Option<std::path::PathBuf>, String> {
            if kind == SaveKind::Ecsch {
                if let Some(host) = &self.host {
                    host.post_save(suggested_name, bytes, None, true)?;
                    return Ok(Some(PathBuf::from(suggested_name)));
                }
            }
            download(suggested_name, bytes, kind.mime())?;
            Ok(None)
        }

        fn save_path(
            &mut self,
            kind: SaveKind,
            path: &Path,
            bytes: &[u8],
        ) -> Result<(), String> {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("progetto.ecsch");
            if kind == SaveKind::Ecsch {
                if let Some(host) = &self.host {
                    host.post_save(name, bytes, None, false)?;
                    return Ok(());
                }
            }
            download(name, bytes, kind.mime())
        }

        fn print_pdf(&mut self, job_name: &str, pdf: &[u8], _copies: u32) -> Result<String, String> {
            let safe: String = job_name
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                .collect();
            let name = format!("{safe}_stampa.pdf");
            download(&name, pdf, "application/pdf")?;
            Ok(format!(
                "PDF pronto per la stampa: scaricato {name} (aprilo e usa Stampa del browser)"
            ))
        }

        fn set_window_title(&mut self, title: &str) {
            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                doc.set_title(title);
            }
        }

        fn is_web(&self) -> bool {
            true
        }

        fn set_unsaved(&mut self, unsaved: bool) {
            self.dirty.set(unsaved);
            if let Some(host) = &self.host {
                host.post_dirty(unsaved);
            }
        }

        fn take_save_request(&mut self) -> bool {
            self.save_requested.replace(false)
        }
    }

    pub fn start() {
        eframe::WebLogger::init(log::LevelFilter::Info).ok();
        wasm_bindgen_futures::spawn_local(async {
            let Some(document) = web_sys::window().and_then(|w| w.document()) else {
                return;
            };
            let Some(canvas) = document
                .get_element_by_id("electcraft_canvas")
                .and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok())
            else {
                return;
            };
            let options = eframe::WebOptions::default();
            let result = eframe::WebRunner::new()
                .start(
                    canvas,
                    options,
                    Box::new(|cc| Ok(Box::new(ElectApp::new(Box::new(WebPlatform::new(&cc.egui_ctx)))))),
                )
                .await;
            if let Some(el) = document.get_element_by_id("electcraft_loading") {
                match result {
                    Ok(()) => {
                        el.remove();
                    }
                    Err(e) => {
                        el.set_inner_html(&format!(
                            "<p>ElectCraft non si è avviato: {e:?}</p><p>Serve un browser con WebGPU o WebGL2.</p>"
                        ));
                    }
                }
            }
        });
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {
    web::start();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!(
        "electcraft-web gira nel browser: compilalo per wasm32-unknown-unknown con web/build-wasm.sh"
    );
}
