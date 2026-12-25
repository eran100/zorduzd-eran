#![windows_subsystem = "windows"]
use std::sync::Arc;

use zorduzd::app::App;

use eframe::NativeOptions;
use egui::{IconData, ViewportBuilder};
use tokio::runtime::Builder;
use zorduzd::worker::*;

fn load_icon() -> IconData {
    use image::imageops::FilterType;
    use image::{ImageFormat, ImageReader};
    let img = ImageReader::with_format(
        std::io::Cursor::new(include_bytes!("../assets/zorduzd.png")),
        ImageFormat::Png,
    )
    .decode()
    .unwrap()
    .resize(64, 64, FilterType::Gaussian)
    .into_rgba8();
    let width = img.width();
    let height = img.height();
    IconData {
        rgba: img.to_vec(),
        width,
        height,
    }
}
fn load_settings(shared_state: &SharedState) {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let Some(dir) = exe_dir else { return };
    let settings = zorduzd::settings::load(&dir);
    if let Some(port) = settings.moza_port {
        shared_state.moza_port.write(port);
    }
    if let Some(port) = settings.game_port {
        shared_state.game_port.write(port);
    }
    shared_state.set_aircraft_mapping(settings.aircraft_mapping);
    for line in settings.info {
        shared_state.logs.append_info(line);
    }
    for line in settings.problems {
        shared_state.logs.append_error(line);
    }
}

fn main() {
    let shared_state: Arc<SharedState> = Default::default();
    env_logger::init();
    load_settings(&shared_state);
    let runtime = Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("failed to build runtime");
    let mut worker = Worker::new(Arc::clone(&shared_state));
    runtime.spawn(async move {
        worker.run().await;
    });
    let app = App::new(Arc::clone(&shared_state));
    let native_options = NativeOptions {
        viewport: ViewportBuilder::default()
            .with_min_inner_size([750.0, 850.0])
            .with_title(concat!("zorduzd-eran ", env!("CARGO_PKG_VERSION")))
            .with_taskbar(true)
            .with_icon(load_icon()),
        ..Default::default()
    };
    log::info!("starting the ui");
    eframe::run_native(
        "Moza FFB DCS Proxy",
        native_options,
        Box::new(|_cc| Ok(Box::new(app))),
    )
    .unwrap();
    shared_state.ui_online.set_offline();
}
