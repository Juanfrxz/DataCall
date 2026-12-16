//! Windows speaker regression check. No microphone, camera, network or audio content.
//! Run with --all to test each endpoint, or without arguments for the OS default.
use calling::devices::{
    Flow, list_devices, select_output_index, shared_factory, system_default_id,
};
use libwebrtc::peer_connection_factory::native::PeerConnectionFactoryExt;

fn main() {
    let factory = shared_factory();
    assert!(factory.acquire_platform_adm());
    factory.set_adm_recording_enabled(false);
    factory.set_adm_playout_enabled(true);
    let all = std::env::args().any(|arg| arg == "--all");
    let default = system_default_id(Flow::Render);
    let mut tested = 0;
    let mut failures = 0;
    for device in list_devices(&factory).outputs {
        let selected = default
            .as_ref()
            .is_some_and(|id| device.guid.eq_ignore_ascii_case(id));
        if !all && !selected {
            continue;
        }
        let started = select_output_index(&factory, device.index);
        std::thread::sleep(std::time::Duration::from_millis(160));
        let ok = started && factory.playout_is_initialized();
        println!("endpoint={} default={selected} started={ok}", device.index);
        failures += usize::from(!ok);
        tested += 1;
    }
    factory.stop_playout();
    factory.release_platform_adm();
    assert!(tested > 0, "no matching render endpoint");
    assert_eq!(
        failures, 0,
        "{failures} of {tested} outputs failed to start"
    );
}
