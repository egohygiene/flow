//! Validate only evidence for the approved provider contract. Never infer
//! media quality from encoder settings, process success or file existence.
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Measurements {
    width: u64,
    height: u64,
    source_pixel_format: String,
    sample_aspect_ratio: String,
    field_order: String,
    color_space: String,
    color_transfer: String,
    color_primaries: String,
    color_range: String,
    source_duration_us: u64,
    output_duration_us: u64,
    preserved_tags: u64,
    tracks: Vec<Track>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Track {
    source_codec: String,
    output_codec: String,
    packets: u64,
    max_pts_delta_us: u64,
    max_duration_delta_us: u64,
}

pub(super) fn consistent(receipt: &Value, step: &Value) -> bool {
    let info = &receipt["measurements"];
    if !info.is_object() || !info["tracks"].as_array().is_some_and(|items|
        (1..=16).contains(&items.len()) && items.iter().all(Value::is_object)) {
        return false;
    }
    let Ok(m) = serde_json::from_value::<Measurements>(info.clone()) else { return false };
    let settings = &step["settings"];
    if receipt["encoder"] != settings["encoder"]
        || receipt["input_pixel_format"] != settings["pixel_format"]
        || receipt["host_os"] != std::env::consts::OS
        || !receipt["host_arch"].as_str().is_some_and(|name| !name.is_empty() && name.len() <= 64
            && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'))
        || (receipt["encoder"] == "hevc_videotoolbox" && receipt["host_os"] != "macos")
        || receipt["fallback"] != "none" || receipt["release_qualified"] != false
        || receipt["streams"].as_u64() != Some(m.tracks.len() as u64)
        || ![m.width, m.height].iter().all(|n| (2..=8192).contains(n) && *n % 2 == 0)
        || m.sample_aspect_ratio != "1:1" || m.field_order != "progressive"
        || m.color_range != "tv" || m.color_space != "bt709"
        || m.color_transfer != "bt709" || m.color_primaries != "bt709"
        || !(m.source_pixel_format == "yuv420p" ||
            (m.source_pixel_format == "yuv420p10le" && receipt["decoded_pixel_format"] == "yuv420p10le"))
        || !(1..=3_600_000_000).contains(&m.source_duration_us)
        || !(1..=3_600_000_000).contains(&m.output_duration_us)
        || m.source_duration_us.abs_diff(m.output_duration_us) > 1000
        || m.preserved_tags > 16_777_216 {
        return false;
    }
    let mut video = 0;
    for track in &m.tracks {
        if track.packets == 0 || track.max_pts_delta_us > 1000 || track.max_duration_delta_us > 1000 {
            return false;
        }
        match (track.source_codec.as_str(), track.output_codec.as_str()) {
            ("h264" | "hevc", "hevc") if receipt["frames"].as_u64() == Some(track.packets) => video += 1,
            ("aac", "aac") | ("mov_text", "mov_text") => {}
            _ => return false,
        }
    }
    video == 1
}
