//! Real pages through the installed page engine. The engine only runs on the process' main
//! thread, which libtest never hands to a test, so this target has its own `main` and, like an
//! ignored test, only runs when asked: `cargo test --features browser --test browser_live --
//! --ignored`. On macOS the runtime must sit in `target/<profile>/Frameworks`
//! (`apps/desktop/scripts/cef-macos.sh`).

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use rollive_desktop::browser::{BrowserHub, PageReply};
use rollive_desktop::media::MediaFrame;
use rollive_desktop::remote::remote_state;
use rollive_media::Frame;
use rollive_remote::RemoteState;
use rollive_render::Gpu;
use rollive_scene::{BrowserInput, BrowserSettings, PagePermission, SourceId, SourceKind};
use rollive_setup::{Setup, SetupKind};

const RUN_FLAGS: [&str; 2] = ["--ignored", "--include-ignored"];
const DEADLINE: Duration = Duration::from_secs(30);
const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const CANVAS_FPS: f64 = 30.0;
const ROW_ALIGN: u32 = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
/// Paints green once the bridge lists the scenes, yellow if it offers more than its level allows.
const BRIDGE_PAGE: &str = "<html><body><script>
window.addEventListener('rolliveStudioReady', () => {
  const studio = window.rolliveStudio;
  if (studio.startRecording || studio.setCurrentScene) {
    document.body.style.background = 'yellow';
    return;
  }
  studio.getScenes((names) => {
    document.body.style.background = names[0] === 'Escena' ? 'rgb(0, 255, 0)' : 'black';
  });
});
</script></body></html>";

type Job = Box<dyn FnOnce() + Send>;

fn main() {
    if !std::env::args().any(|arg| RUN_FLAGS.contains(&arg.as_str())) {
        println!("browser_live: ignored; pass --ignored to run it");
        return;
    }
    assert!(
        BrowserHub::available(),
        "the page engine runtime is not installed"
    );
    let cache = tempfile::tempdir().unwrap();
    let pages = tempfile::tempdir().unwrap();
    let (jobs, main_thread) = mpsc::channel::<Job>();
    let hub = BrowserHub::new(
        Arc::new(move |job| {
            let _ = jobs.send(job);
        }),
        cache.path().join("browser"),
    );
    let gpu = Gpu::headless().expect("gpu available");
    hub.attach_gpu(&gpu);
    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    let program = setup.scenes.program;
    let url = BrowserSettings::url("data:text/html,<body style='background:red'></body>");
    let web = setup
        .scenes
        .add_source(program, "Web", SourceKind::Browser(url))
        .unwrap();
    let file = pages.path().join("página.html");
    std::fs::write(&file, "<html><body></body></html>").unwrap();
    let local = BrowserSettings {
        input: BrowserInput::LocalFile {
            path: file.to_string_lossy().into_owned(),
        },
        width: 320,
        height: 240,
        fps: 60,
        css: "body { background: rgb(0, 0, 255) !important; }".into(),
        ..BrowserSettings::default()
    };
    let styled = setup
        .scenes
        .add_source(program, "Archivo", SourceKind::Browser(local))
        .unwrap();
    let script = pages.path().join("puente.html");
    std::fs::write(&script, BRIDGE_PAGE).unwrap();
    let scripted = BrowserSettings {
        input: BrowserInput::LocalFile {
            path: script.to_string_lossy().into_owned(),
        },
        page_permissions: PagePermission::ReadUser,
        ..BrowserSettings::default()
    };
    let bridge = setup
        .scenes
        .add_source(program, "Puente", SourceKind::Browser(scripted))
        .unwrap();
    hub.sync(&setup.scenes, CANVAS_FPS);
    let state = remote_state(Some(&setup), false, false);
    let frames = painted(
        &hub,
        &gpu,
        &main_thread,
        &state,
        &[(web, RED), (styled, BLUE), (bridge, GREEN)],
    );
    let size = |id| {
        frames
            .get(&id)
            .map(|frame: &Frame| (frame.width, frame.height))
    };
    assert_eq!(size(web), Some((800, 600)));
    assert_eq!(size(styled), Some((320, 240)));
    println!("browser_live: ok, every page painted its expected pixels");
}

/// Runs main-thread work and answers bridge calls from `state` until each source paints a frame
/// whose every pixel is its color.
fn painted(
    hub: &BrowserHub,
    gpu: &Gpu,
    main_thread: &Receiver<Job>,
    state: &RemoteState,
    expected: &[(SourceId, [u8; 4])],
) -> HashMap<SourceId, Frame> {
    let deadline = Instant::now() + DEADLINE;
    let mut done = HashMap::new();
    while done.len() < expected.len() {
        while let Ok(job) = main_thread.recv_timeout(Duration::from_millis(5)) {
            job();
        }
        for (id, request) in hub.requests() {
            if let PageReply::Answer(value) = PageReply::to(&request.call, state) {
                hub.answer(id, request.id, &value);
            }
        }
        for (id, frame) in hub.frames() {
            let Some((_, color)) = expected.iter().find(|(source, _)| *source == id) else {
                continue;
            };
            let frame = match frame {
                #[cfg(not(target_os = "macos"))]
                MediaFrame::Show(frame) => frame,
                #[cfg(target_os = "macos")]
                MediaFrame::Show(_) => panic!("macOS pages paint into shared textures"),
                MediaFrame::ShowTexture(texture) => texture_frame(gpu, &texture),
                MediaFrame::Clear => continue,
            };
            if frame
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .all(|pixel| pixel == color)
            {
                done.insert(id, frame);
            }
        }
        assert!(
            Instant::now() < deadline,
            "pages painted only {:?}",
            done.keys()
        );
    }
    done
}

/// Reads an opaque page texture back as RGBA pixels.
fn texture_frame(gpu: &Gpu, texture: &wgpu::Texture) -> Frame {
    let (width, height) = (texture.width(), texture.height());
    let row = (width * 4).div_ceil(ROW_ALIGN) * ROW_ALIGN;
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(row * height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: None,
            },
        },
        texture.size(),
    );
    gpu.queue.submit([encoder.finish()]);
    buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let data = buffer.slice(..).get_mapped_range().expect("mapped");
    let bgra = texture.format() == wgpu::TextureFormat::Bgra8Unorm;
    let rgba = data
        .chunks(row as usize)
        .flat_map(|line| line[..width as usize * 4].as_chunks::<4>().0.to_vec())
        .flat_map(|[a, b, c, alpha]| {
            if bgra {
                [c, b, a, alpha]
            } else {
                [a, b, c, alpha]
            }
        })
        .collect();
    Frame {
        width,
        height,
        rgba,
    }
}
