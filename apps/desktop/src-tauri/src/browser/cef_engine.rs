#![allow(
    unsafe_code,
    reason = "the page engine hands pixels and samples over as raw pointers valid for the call"
)]
#![allow(
    clippy::transmute_ptr_to_ptr,
    reason = "expanded from the engine's own handler wrapper macros"
)]

use crate::encoding::CHANNELS;
use crate::shared::lock;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, Once};
use std::time::Duration;

use cef::osr_texture_import::SharedTextureHandle;
use cef::rc::Rc as _;
use cef::sys::cef_event_flags_t;
use cef::{
    AcceleratedPaintInfo, App, AudioHandler, AudioParameters, Browser, BrowserProcessHandler,
    BrowserSettings as PageSettings, CefString, Client, DisplayHandler, ImplApp, ImplAudioHandler,
    ImplBrowser, ImplBrowserHost, ImplBrowserProcessHandler, ImplClient, ImplCommandLine,
    ImplDisplayHandler, ImplFrame, ImplLoadHandler, ImplRenderHandler, KeyEvent, KeyEventType,
    LoadHandler, MouseButtonType, MouseEvent, PaintElementType, Rect, RenderHandler, Settings,
    WindowInfo, WrapApp, WrapAudioHandler, WrapBrowserProcessHandler, WrapClient,
    WrapDisplayHandler, WrapLoadHandler, WrapRenderHandler,
};
use rollive_media::{AudioBlock, bgra_to_rgba, unpremultiply};
use rollive_render::Gpu;
use rollive_scene::{
    BrowserEvent, BrowserSettings, KeyAction, KeyModifiers, MouseButton, SourceId,
};

use super::bridge_script::{answer_script, bridge_script};
use super::css_script::css_script;
use super::framework;
use super::main_thread::MainThread;
use super::message_pump::MessagePump;
use super::page_request::PageRequest;
use super::page_url::page_url;
use crate::media::MediaFrame;

const BYTES_PER_PIXEL: usize = 4;
const ENABLED: i32 = 1;
/// What one page delivered since it was last read.
#[derive(Debug, Default)]
struct PageOutput {
    frame: Option<MediaFrame>,
    samples: Vec<f32>,
    channels: u16,
    sample_rate: u32,
}

type SharedOutput = Arc<Mutex<PageOutput>>;
/// The compositor's device and queue, which page textures are copied into.
type PageGpu = Option<(wgpu::Device, wgpu::Queue)>;

thread_local! {
    /// Pages live on the main thread, the only one the engine may be driven from.
    static PAGES: RefCell<HashMap<SourceId, Browser>> = RefCell::new(HashMap::new());
}

static INITIALIZED: Once = Once::new();
static FAILED: AtomicBool = AtomicBool::new(false);
static TEXTURES_FAILED: AtomicBool = AtomicBool::new(false);

/// Runs this process as one of the page engine's helper processes when it was started as one;
/// `Some` carries the exit code to end with.
pub fn run_subprocess() -> Option<i32> {
    if !framework::ready() {
        return None;
    }
    select_api();
    let args = cef::args::Args::new();
    let mut app = PageApp::new(None);
    let code = cef::execute_process(
        Some(args.as_main_args()),
        Some(&mut app),
        std::ptr::null_mut(),
    );
    (code >= 0).then_some(code)
}

/// The engine must be told which API version these bindings speak before any other call.
fn select_api() {
    let _ = cef::api_hash(cef::sys::CEF_API_VERSION_LAST, 0);
}

/// Off-screen Chromium pages, one per open browser source, painted into frames and sound the
/// hub reads.
pub struct BrowserEngine {
    main_thread: MainThread,
    cache: PathBuf,
    outputs: HashMap<SourceId, SharedOutput>,
    gpu: PageGpu,
    requests: Sender<(SourceId, PageRequest)>,
}

impl std::fmt::Debug for BrowserEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BrowserEngine")
            .field("pages", &self.outputs.len())
            .finish_non_exhaustive()
    }
}

impl BrowserEngine {
    /// Whether the runtime is installed and, once tried, started.
    pub fn available() -> bool {
        framework::ready() && !FAILED.load(Ordering::Relaxed)
    }

    /// `cache` keeps the pages' cookies and storage between runs; bridge calls of open pages go
    /// to `requests`.
    pub fn new(
        main_thread: MainThread,
        cache: PathBuf,
        requests: Sender<(SourceId, PageRequest)>,
    ) -> Self {
        Self {
            main_thread,
            cache,
            outputs: HashMap::new(),
            gpu: None,
            requests,
        }
    }

    pub fn attach_gpu(&mut self, gpu: &Gpu) {
        self.gpu = shares_textures(gpu).then(|| (gpu.device.clone(), gpu.queue.clone()));
    }

    /// Starts the engine now; must run on the main thread outside any run loop pass, as during
    /// app setup, because on macOS the engine tracks run loop nesting from the moment it starts.
    pub fn start(&self) {
        initialize(self.main_thread.clone(), &self.cache);
    }

    fn on_main(&self, job: impl FnOnce() + Send + 'static) {
        (self.main_thread)(Box::new(job));
    }

    pub fn open(&mut self, source: SourceId, settings: &BrowserSettings) {
        let output = SharedOutput::default();
        self.outputs.insert(source, output.clone());
        let settings = settings.clone();
        let requests = self.requests.clone();
        let pump = self.main_thread.clone();
        let cache = self.cache.clone();
        let gpu = self
            .gpu
            .clone()
            .filter(|_| !TEXTURES_FAILED.load(Ordering::Relaxed));
        self.on_main(move || {
            if !initialize(pump, &cache) {
                return;
            }
            let size = (
                i32::try_from(settings.width).unwrap_or(i32::MAX),
                i32::try_from(settings.height).unwrap_or(i32::MAX),
            );
            let window = WindowInfo {
                windowless_rendering_enabled: ENABLED,
                bounds: Rect {
                    x: 0,
                    y: 0,
                    width: size.0,
                    height: size.1,
                },
                shared_texture_enabled: i32::from(gpu.is_some()),
                ..WindowInfo::default()
            };
            let page_settings = PageSettings {
                windowless_frame_rate: i32::try_from(settings.fps).unwrap_or(1),
                ..PageSettings::default()
            };
            let audio = settings
                .reroute_audio
                .then(|| PageAudio::new(output.clone()));
            let script = css_script(&settings.css) + &bridge_script(settings.page_permissions);
            let mut client = PageClient::new(
                PageRender::new(output.clone(), size, gpu),
                audio,
                PageLoad::new(script),
                PageConsole::new(source, requests),
            );
            let url = CefString::from(page_url(&settings.input).as_str());
            let browser = cef::browser_host_create_browser_sync(
                Some(&window),
                Some(&mut client),
                Some(&url),
                Some(&page_settings),
                None,
                None,
            );
            if let Some(browser) = browser {
                PAGES.with(|pages| pages.borrow_mut().insert(source, browser));
            }
        });
    }

    pub fn close(&mut self, source: SourceId) {
        self.outputs.remove(&source);
        self.on_main(move || {
            if let Some(browser) = PAGES.with(|pages| pages.borrow_mut().remove(&source))
                && let Some(host) = browser.host()
            {
                host.close_browser(ENABLED);
            }
        });
    }

    pub fn reload(&mut self, source: SourceId) {
        self.on_main(move || {
            PAGES.with(|pages| {
                if let Some(browser) = pages.borrow().get(&source) {
                    browser.reload_ignore_cache();
                }
            });
        });
    }

    pub fn send(&mut self, source: SourceId, event: &BrowserEvent) {
        let event = event.clone();
        self.on_main(move || {
            PAGES.with(|pages| {
                if let Some(host) = pages.borrow().get(&source).and_then(ImplBrowser::host) {
                    deliver(&host, &event);
                }
            });
        });
    }

    pub fn take_frame(&mut self, source: SourceId) -> Option<MediaFrame> {
        lock(self.outputs.get(&source)?).frame.take()
    }

    pub fn answer(&mut self, source: SourceId, id: u64, value: &serde_json::Value) {
        let script = answer_script(id, value);
        self.on_main(move || {
            PAGES.with(|pages| {
                if let Some(frame) = pages
                    .borrow()
                    .get(&source)
                    .and_then(ImplBrowser::main_frame)
                {
                    frame.execute_java_script(Some(&CefString::from(script.as_str())), None, 0);
                }
            });
        });
    }

    pub fn take_audio(&mut self, source: SourceId) -> Option<AudioBlock> {
        let mut output = lock(self.outputs.get(&source)?);
        if output.samples.is_empty() {
            return None;
        }
        Some(AudioBlock {
            samples: std::mem::take(&mut output.samples),
            channels: output.channels,
            sample_rate: output.sample_rate,
        })
    }
}

/// Starts the engine once, windowless and pumped on the main thread when it asks; `false` when
/// it cannot run.
fn initialize(main_thread: MainThread, cache: &Path) -> bool {
    INITIALIZED.call_once(|| {
        if !start(cache, MessagePump::new(main_thread, pump_work)) {
            FAILED.store(true, Ordering::Relaxed);
            tracing::warn!("page engine unavailable; browser sources stay empty");
        }
    });
    !FAILED.load(Ordering::Relaxed)
}

fn pump_work() {
    if !FAILED.load(Ordering::Relaxed) {
        cef::do_message_loop_work();
    }
}

/// Whether pages can hand frames over as textures of `gpu`. Only macOS qualifies: an `IOSurface`
/// opens on any Metal device, while elsewhere the import needs the engine's own adapter and
/// extra device features, so pages paint into memory there.
fn shares_textures(gpu: &Gpu) -> bool {
    cfg!(target_os = "macos") && gpu.adapter.get_info().backend == wgpu::Backend::Metal
}

fn start(cache: &Path, pump: MessagePump) -> bool {
    if !framework::ready() {
        return false;
    }
    select_api();
    #[cfg(target_os = "macos")]
    super::mac_app::adopt_engine_protocols();
    let cache = CefString::from(cache.to_string_lossy().as_ref());
    let mut settings = Settings {
        windowless_rendering_enabled: ENABLED,
        external_message_pump: ENABLED,
        no_sandbox: ENABLED,
        root_cache_path: cache.clone(),
        cache_path: cache,
        ..Settings::default()
    };
    framework::locate(&mut settings);
    let args = cef::args::Args::new();
    let mut app = PageApp::new(Some(PagePump::new(pump)));
    cef::initialize(
        Some(args.as_main_args()),
        Some(&settings),
        Some(&mut app),
        std::ptr::null_mut(),
    ) == ENABLED
}

// The flag constants are `i32` on Windows and `u32` elsewhere; all are non-negative bit masks.
#[allow(clippy::unnecessary_cast, clippy::cast_sign_loss)]
fn flags(modifiers: KeyModifiers) -> u32 {
    [
        (modifiers.shift, cef_event_flags_t::EVENTFLAG_SHIFT_DOWN),
        (modifiers.control, cef_event_flags_t::EVENTFLAG_CONTROL_DOWN),
        (modifiers.alt, cef_event_flags_t::EVENTFLAG_ALT_DOWN),
        (modifiers.meta, cef_event_flags_t::EVENTFLAG_COMMAND_DOWN),
    ]
    .into_iter()
    .filter(|(held, _)| *held)
    .fold(0, |all, (_, flag)| all | flag.0 as u32)
}

fn deliver(host: &cef::BrowserHost, event: &BrowserEvent) {
    match event {
        BrowserEvent::MouseMove {
            x,
            y,
            leave,
            modifiers,
        } => host.send_mouse_move_event(Some(&mouse(*x, *y, *modifiers)), i32::from(*leave)),
        BrowserEvent::MouseButton {
            x,
            y,
            button,
            up,
            clicks,
            modifiers,
        } => {
            let button = match button {
                MouseButton::Left => MouseButtonType::LEFT,
                MouseButton::Middle => MouseButtonType::MIDDLE,
                MouseButton::Right => MouseButtonType::RIGHT,
            };
            host.send_mouse_click_event(
                Some(&mouse(*x, *y, *modifiers)),
                button,
                i32::from(*up),
                i32::try_from(*clicks).unwrap_or(1),
            );
        }
        BrowserEvent::MouseWheel {
            x,
            y,
            delta_x,
            delta_y,
            modifiers,
        } => host.send_mouse_wheel_event(Some(&mouse(*x, *y, *modifiers)), *delta_x, *delta_y),
        BrowserEvent::Key {
            action,
            key_code,
            text,
            modifiers,
        } => {
            let type_ = match action {
                KeyAction::Down => KeyEventType::RAWKEYDOWN,
                KeyAction::Up => KeyEventType::KEYUP,
                KeyAction::Char => KeyEventType::CHAR,
            };
            let units: Vec<u16> = if *action == KeyAction::Char {
                text.encode_utf16().collect()
            } else {
                vec![0]
            };
            for unit in units {
                host.send_key_event(Some(&KeyEvent {
                    type_,
                    modifiers: flags(*modifiers),
                    windows_key_code: *key_code,
                    character: unit,
                    unmodified_character: unit,
                    ..KeyEvent::default()
                }));
            }
        }
    }
}

fn mouse(x: i32, y: i32, modifiers: KeyModifiers) -> MouseEvent {
    MouseEvent {
        x,
        y,
        modifiers: flags(modifiers),
    }
}

/// Switches every engine process starts with: pages play sound without a click, and macOS never
/// asks for the login keychain on behalf of a page.
const SWITCHES: &[(&str, Option<&str>)] = &[
    ("autoplay-policy", Some("no-user-gesture-required")),
    #[cfg(target_os = "macos")]
    ("use-mock-keychain", None),
];

cef::wrap_app! {
    struct PageApp {
        pump: Option<BrowserProcessHandler>,
    }

    impl App {
        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            self.pump.clone()
        }

        fn on_before_command_line_processing(
            &self,
            _process_type: Option<&CefString>,
            command_line: Option<&mut cef::CommandLine>,
        ) {
            let Some(command_line) = command_line else {
                return;
            };
            for (name, value) in SWITCHES {
                let name = CefString::from(*name);
                match value {
                    Some(value) => command_line
                        .append_switch_with_value(Some(&name), Some(&CefString::from(*value))),
                    None => command_line.append_switch(Some(&name)),
                }
            }
        }
    }
}

cef::wrap_browser_process_handler! {
    struct PagePump {
        pump: MessagePump,
    }

    impl BrowserProcessHandler {
        fn on_schedule_message_pump_work(&self, delay_ms: i64) {
            self.pump
                .schedule(Duration::from_millis(u64::try_from(delay_ms).unwrap_or(0)));
        }
    }
}

cef::wrap_render_handler! {
    struct PageRender {
        output: SharedOutput,
        size: (i32, i32),
        gpu: PageGpu,
    }

    impl RenderHandler {
        fn view_rect(&self, _browser: Option<&mut Browser>, rect: Option<&mut Rect>) {
            if let Some(rect) = rect {
                rect.width = self.size.0;
                rect.height = self.size.1;
            }
        }

        fn on_paint(
            &self,
            _browser: Option<&mut Browser>,
            type_: PaintElementType,
            _dirty_rects: Option<&[Rect]>,
            buffer: *const u8,
            width: ::std::os::raw::c_int,
            height: ::std::os::raw::c_int,
        ) {
            let (Ok(width), Ok(height)) = (u32::try_from(width), u32::try_from(height)) else {
                return;
            };
            if type_ != PaintElementType::VIEW || buffer.is_null() {
                return;
            }
            let row = width as usize * BYTES_PER_PIXEL;
            // SAFETY: the engine paints `width * height` BGRA pixels valid during this call.
            let bgra = unsafe { std::slice::from_raw_parts(buffer, row * height as usize) };
            let mut frame = bgra_to_rgba(bgra, width, height, row);
            unpremultiply(&mut frame.rgba);
            lock(&self.output).frame = Some(MediaFrame::Show(frame));
        }

        fn on_accelerated_paint(
            &self,
            _browser: Option<&mut Browser>,
            type_: PaintElementType,
            _dirty_rects: Option<&[Rect]>,
            info: Option<&AcceleratedPaintInfo>,
        ) {
            let (Some(info), Some((device, queue))) = (info, &self.gpu) else {
                return;
            };
            if type_ != PaintElementType::VIEW {
                return;
            }
            // SAFETY: runs inside the engine's paint callback, while its shared texture is
            // valid, with the device the compositor draws with.
            match unsafe { SharedTextureHandle::new(info).import_texture(device, queue) } {
                Ok(texture) => lock(&self.output).frame = Some(MediaFrame::ShowTexture(texture)),
                Err(error) => {
                    TEXTURES_FAILED.store(true, Ordering::Relaxed);
                    tracing::warn!(%error, "page texture unavailable; new pages paint in memory");
                }
            }
        }
    }
}

cef::wrap_audio_handler! {
    struct PageAudio {
        output: SharedOutput,
    }

    impl AudioHandler {
        fn audio_parameters(
            &self,
            _browser: Option<&mut Browser>,
            _params: Option<&mut AudioParameters>,
        ) -> ::std::os::raw::c_int {
            ENABLED
        }

        fn on_audio_stream_started(
            &self,
            _browser: Option<&mut Browser>,
            params: Option<&AudioParameters>,
            channels: ::std::os::raw::c_int,
        ) {
            let mut output = lock(&self.output);
            output.channels = u16::try_from(channels).unwrap_or(CHANNELS);
            output.sample_rate = params.map_or(0, |p| u32::try_from(p.sample_rate).unwrap_or(0));
            output.samples.clear();
        }

        fn on_audio_stream_packet(
            &self,
            _browser: Option<&mut Browser>,
            data: *mut *const f32,
            frames: ::std::os::raw::c_int,
            _pts: i64,
        ) {
            let mut output = lock(&self.output);
            let channels = usize::from(output.channels);
            let Ok(frames) = usize::try_from(frames) else {
                return;
            };
            if data.is_null() || channels == 0 {
                return;
            }
            // SAFETY: the engine passes one plane pointer per channel, each `frames` long, valid
            // during this call.
            let planes: Vec<&[f32]> = (0..channels)
                .map(|c| unsafe { std::slice::from_raw_parts(*data.add(c), frames) })
                .collect();
            for index in 0..frames {
                for plane in &planes {
                    output.samples.push(plane[index]);
                }
            }
        }

        fn on_audio_stream_stopped(&self, _browser: Option<&mut Browser>) {
            lock(&self.output).samples.clear();
        }
    }
}

cef::wrap_load_handler! {
    struct PageLoad {
        script: String,
    }

    impl LoadHandler {
        fn on_load_end(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut cef::Frame>,
            _http_status_code: ::std::os::raw::c_int,
        ) {
            if let Some(frame) = frame
                && frame.is_main() == ENABLED
            {
                frame.execute_java_script(Some(&CefString::from(self.script.as_str())), None, 0);
            }
        }
    }
}

cef::wrap_display_handler! {
    struct PageConsole {
        source: SourceId,
        requests: Sender<(SourceId, PageRequest)>,
    }

    impl DisplayHandler {
        fn on_console_message(
            &self,
            _browser: Option<&mut Browser>,
            _level: cef::LogSeverity,
            message: Option<&CefString>,
            _source: Option<&CefString>,
            _line: ::std::os::raw::c_int,
        ) -> ::std::os::raw::c_int {
            let Some(request) = message.and_then(|m| PageRequest::parse(&m.to_string())) else {
                return 0;
            };
            let _ = self.requests.send((self.source, request));
            ENABLED
        }
    }
}

cef::wrap_client! {
    struct PageClient {
        render: RenderHandler,
        audio: Option<AudioHandler>,
        load: LoadHandler,
        console: DisplayHandler,
    }

    impl Client {
        fn render_handler(&self) -> Option<RenderHandler> {
            Some(self.render.clone())
        }

        fn audio_handler(&self) -> Option<AudioHandler> {
            self.audio.clone()
        }

        fn load_handler(&self) -> Option<LoadHandler> {
            Some(self.load.clone())
        }

        fn display_handler(&self) -> Option<DisplayHandler> {
            Some(self.console.clone())
        }
    }
}
