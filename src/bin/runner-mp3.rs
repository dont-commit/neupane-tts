//! Standalone encoder, separate from the editor. See licenses/shine-rs.
use std::io::{Read, Write};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bytes = vec![];
    std::io::stdin().read_to_end(&mut bytes)?;
    let samples: Vec<i16> = bytes
        .chunks_exact(2)
        .map(|s| i16::from_le_bytes([s[0], s[1]]))
        .collect();
    let mut args = std::env::args().skip(1);
    let rate = args.next().unwrap_or("24000".into()).parse()?;
    let bitrate = args.next().unwrap_or("96".into()).parse()?;
    let channels = args.next().unwrap_or("1".into()).parse()?;
    let config = shine_rs::Mp3EncoderConfig {
        sample_rate: rate,
        bitrate,
        channels,
        stereo_mode: if channels == 1 {
            shine_rs::StereoMode::Mono
        } else {
            shine_rs::StereoMode::Stereo
        },
        ..Default::default()
    };
    std::io::stdout().write_all(&shine_rs::encode_pcm_to_mp3(config, &samples)?)?;
    Ok(())
}
