use rodio::{OutputStream, Sink, source::SineWave, Source};
use std::time::Duration;

pub fn play_chime() {
    let (_stream, stream_handle) = OutputStream::try_default().unwrap();
    let sink = Sink::try_new(&stream_handle).unwrap();

    // Generate a 440Hz sine wave (A4 note)
    let source = SineWave::new(440.0)
        .take_duration(Duration::from_secs_f32(0.5)) // Chime length
        .amplify(0.20); // Volume control

    sink.append(source);
    sink.sleep_until_end();
}