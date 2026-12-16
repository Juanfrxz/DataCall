//! Local benchmark. Default input is synthetic. Explicit --device N opts into
//! a short camera test. No audio, renderer, network or file output.
use calling::blur::BlurSettings;
use calling::camera::{list_cameras, start_camera};
use calling::effects::EffectsThread;
use calling::video_frame::picture_from_i420;
use calling::video_pattern::{PatternKind, pattern_frame};
use calling::{CameraCaptureStats, DeviceChoice, VideoQuality};
use libwebrtc::video_frame::I420Buffer;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
use std::thread::sleep;
use std::time::{Duration, Instant};

fn sink(count: Arc<AtomicU64>) -> impl FnMut(I420Buffer) + Send + 'static {
    move |frame| {
        if let Some(mut picture) = picture_from_i420(frame, 640) {
            picture.flip_horizontally();
            count.fetch_add(1, Ordering::Relaxed);
        }
    }
}

fn measure(height: u32, device: Option<usize>) -> f64 {
    let settings = Arc::new(BlurSettings::default());
    let count = Arc::new(AtomicU64::new(0));
    let stats = CameraCaptureStats::new();
    let quality = if height == 1080 {
        VideoQuality::P1080
    } else {
        VideoQuality::P720
    };
    let mut camera = None;
    let mut simulated = None;
    let mut pattern = None;
    if let Some(n) = device {
        let choice = DeviceChoice::Device(list_cameras()[n].key.clone());
        camera = Some(
            start_camera(
                &choice,
                quality,
                settings.clone(),
                stats.clone(),
                |_| {},
                sink(count.clone()),
                |_| eprintln!("camera unavailable"),
                |_| {},
            )
            .unwrap(),
        );
    } else {
        simulated = Some(EffectsThread::spawn(settings.clone(), sink(count.clone())).unwrap());
        pattern = Some(pattern_frame(PatternKind::Camera, 0));
    }
    let run = |millis| {
        let start = Instant::now();
        count.store(0, Ordering::Relaxed);
        let mut next = start;
        while start.elapsed() < Duration::from_millis(millis) {
            if let (Some(stage), Some(source)) = (&simulated, &pattern) {
                stage.submit(source.scale((height * 16 / 9) as i32, height as i32));
            }
            next += Duration::from_millis(40);
            sleep(next.saturating_duration_since(Instant::now()));
        }
        count.load(Ordering::Relaxed) as f64 / start.elapsed().as_secs_f64()
    };
    run(if camera.is_some() { 1700 } else { 200 });
    let without = run(1200);
    settings.set_enabled(true);
    run(2400);
    let _ = stats.summary();
    let with = run(3200);
    drop(camera);
    drop(simulated);
    println!(
        "{height}p clear={without:.1}fps blur={with:.1}fps effects={:.2}ms model={} {}",
        settings.average_ms(),
        settings.model(),
        stats.summary().unwrap_or_default()
    );
    assert!(
        !settings.take_unavailable() && settings.average_ms() > 0.,
        "no segmentation"
    );
    with
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|s| s == "--list") {
        for (n, device) in list_cameras().iter().enumerate() {
            println!("{n} {}", device.name);
        }
        return;
    }
    let device = match args.first().map(String::as_str) {
        None => None,
        Some("--device") => Some(args[1].parse::<usize>().unwrap()),
        _ => panic!("usage: camera_fps [--list | --device N [720|1080]]"),
    };
    println!(
        "ONNX active: {}",
        calling::segmentation::runtime::environment().is_some()
    );
    let heights = if let Some(value) = args.get(2) {
        vec![value.parse().unwrap()]
    } else {
        vec![720, 1080]
    };
    let mut pass = true;
    for height in heights {
        pass &= measure(height, device) >= 20.;
        sleep(Duration::from_millis(500));
    }
    if !pass {
        std::process::exit(1);
    }
}
