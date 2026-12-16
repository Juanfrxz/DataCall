//! Local WebRTC receive test. No microphone, remote signaling, STUN or TURN.
//! Run explicitly with --tone to play a short low-level tone on the default output.
use calling::audio::SineGenerator;
use calling::devices::{DeviceChoice, select_output, shared_factory};
use libwebrtc::audio_source::native::NativeAudioSource;
use libwebrtc::peer_connection_factory::native::PeerConnectionFactoryExt;
use libwebrtc::prelude::*;
use libwebrtc::rtp_transceiver::{RtpTransceiverDirection, RtpTransceiverInit};
use libwebrtc::stats::RtcStats;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::{sleep, timeout};

#[tokio::main]
async fn main() {
    if std::env::args().nth(1).as_deref() != Some("--tone") {
        eprintln!("Use --tone to test your default speaker with a brief tone.");
        return;
    }
    timeout(Duration::from_secs(12), run())
        .await
        .expect("loopback timed out");
}
async fn run() {
    let factory = shared_factory();
    assert!(factory.acquire_platform_adm());
    factory.set_adm_recording_enabled(false);
    factory.set_adm_playout_enabled(true);
    let sender = factory
        .create_peer_connection(RtcConfiguration::default())
        .unwrap();
    let receiver = factory
        .create_peer_connection(RtcConfiguration::default())
        .unwrap();
    let (to_receiver, mut for_receiver) = mpsc::unbounded_channel::<IceCandidate>();
    let (to_sender, mut for_sender) = mpsc::unbounded_channel::<IceCandidate>();
    sender.on_ice_candidate(Some(Box::new(move |candidate| {
        let _ = to_receiver.send(candidate);
    })));
    receiver.on_ice_candidate(Some(Box::new(move |candidate| {
        let _ = to_sender.send(candidate);
    })));
    let source = NativeAudioSource::new(AudioSourceOptions::default(), 48000, 1, 100);
    let track = factory.create_audio_track("synthetic", source.clone());
    let _transceiver = sender
        .add_transceiver(
            MediaStreamTrack::Audio(track),
            RtpTransceiverInit {
                direction: RtpTransceiverDirection::SendOnly,
                stream_ids: vec!["loopback".to_owned()],
                send_encodings: Vec::new(),
            },
        )
        .unwrap();
    let offer = sender.create_offer(OfferOptions::default()).await.unwrap();
    sender.set_local_description(offer.clone()).await.unwrap();
    receiver.set_remote_description(offer).await.unwrap();
    let answer = receiver
        .create_answer(AnswerOptions::default())
        .await
        .unwrap();
    receiver
        .set_local_description(answer.clone())
        .await
        .unwrap();
    sender.set_remote_description(answer).await.unwrap();
    let s = sender.clone();
    let r = receiver.clone();
    let relay = tokio::spawn(async move {
        loop {
            tokio::select! {
                Some(c)=for_receiver.recv()=>{let _=r.add_ice_candidate(c).await;}
                Some(c)=for_sender.recv()=>{let _=s.add_ice_candidate(c).await;}
                else=>break,
            }
        }
    });
    assert!(select_output(&factory, &DeviceChoice::SystemDefault));
    assert!(!factory.adm_recording_enabled());
    let mut tone = SineGenerator::new(500., 0.045);
    let mut tick = tokio::time::interval(Duration::from_millis(10));
    for frame in 0..180 {
        tick.tick().await;
        let data = if (100..135).contains(&frame) {
            tone.next_frame()
        } else {
            vec![0; 480]
        };
        source
            .capture_frame(&AudioFrame {
                data: data.into(),
                sample_rate: 48000,
                num_channels: 1,
                samples_per_channel: 480,
            })
            .await
            .unwrap();
    }
    sleep(Duration::from_millis(150)).await;
    let mut energy = 0.0;
    let mut packets = 0;
    for stats in receiver.get_stats().await.unwrap() {
        if let RtcStats::InboundRtp(rx) = stats
            && rx.stream.kind == "audio"
        {
            energy += rx.inbound.total_audio_energy;
            packets += rx.received.packets_received;
        }
    }
    let initialized = factory.playout_is_initialized();
    println!("packets={packets} received_energy={energy:.7} initialized={initialized}");
    relay.abort();
    sender.close();
    receiver.close();
    factory.stop_playout();
    factory.release_platform_adm();
    assert!(initialized && packets > 10 && energy > 0.);
}
