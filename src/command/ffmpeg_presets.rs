//! Read-only, versioned HEVC planning. No media I/O, subprocesses or approval.
use super::{Code, Error, error, strict_json};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub(super) const MAX_BYTES: usize = 65_536;
const MAX_STEPS: usize = 16;
const VERSION: u32 = 1;
const SCHEMA: &str = "flow.ffmpeg-pipeline/v1";

fn invalid(message: &str) -> Error {
    error(Code::InvalidInput, message)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pipeline {
    schema_version: String,
    source: String,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    input: String,
    output: String,
    preset: Preset,
    #[serde(default = "initial_receipt")]
    receipt_version: u8,
}

pub(crate) fn initial_receipt() -> u8 { 1 }

#[derive(Deserialize, Serialize)]
#[serde(tag = "id", deny_unknown_fields)]
enum Preset {
    #[serde(rename = "hevc-software-quality")]
    Software {
        version: u32,
        #[serde(default = "default_crf")]
        crf: u8,
    },
    #[serde(rename = "hevc-macos-quality")]
    MacOs {
        version: u32,
        #[serde(default = "default_quality")]
        quality: u8,
        pixel_format: HardwareFormat,
    },
}

#[derive(Deserialize, Serialize)]
enum HardwareFormat {
    #[serde(rename = "nv12")]
    Nv12,
    #[serde(rename = "p010le")]
    P010Le,
}

const fn default_crf() -> u8 {
    22
}

const fn default_quality() -> u8 {
    65
}

impl Preset {
    fn bit_depth(&self) -> u8 {
        match self {
            Self::MacOs { pixel_format: HardwareFormat::Nv12, .. } => 8,
            _ => 10,
        }
    }

    fn settings(&self) -> Result<Value, Error> {
        match self {
            Self::Software { version, .. } | Self::MacOs { version, .. } if *version != VERSION => {
                Err(invalid("HEVC preset version 1 required"))
            }
            Self::Software { crf, .. } => {
                if *crf > 51 {
                    return Err(invalid("libx265 CRF must be in 0..=51"));
                }
                Ok(json!({
                    "encoder": "libx265", "speed": "slow", "crf": crf,
                    "pixel_format": "yuv420p10le", "bit_depth": self.bit_depth(),
                    "x265_log_level": "error",
                    "requires": ["libx265_10_bit", "slow_preset", "crf_control"]
                }))
            }
            Self::MacOs { quality, pixel_format, .. } => {
                if !(1..=100).contains(quality) {
                    return Err(invalid("VideoToolbox quality must be in 1..=100"));
                }
                Ok(json!({
                    "encoder": "hevc_videotoolbox", "quality": quality,
                    "pixel_format": pixel_format, "bit_depth": self.bit_depth(),
                    "requires": ["macos", "hardware_session", "quality_control",
                        "requested_pixel_format_and_bit_depth"]
                }))
            }
        }
    }
}

// These are conditions on a future Renderflow operation. No observed capabilities
// or observed streams can be inferred from the path suffix or the host.
fn contract() -> Value {
    json!({
        "provider": "renderflow",
        "capability": "video.transcode.whole_file",
        "required_tool": "ffmpeg",
        "provider_binding": null,
        "execution": "unavailable",
        "qualification": "unprobed",
        "fallback": "none",
        "input": {
            "container": "mp4",
            "video": "one_progressive_h264_or_hevc_square_pixels_no_rotation",
            "color": "limited_bt709_sdr_no_bit_depth_reduction",
            "geometry": "require_even_dimensions_and_unchanged_display_aspect",
            "audio": "zero_or_more_mp4_compatible_aac",
            "subtitles": "zero_or_more_mp4_compatible_mov_text",
            "reject": ["artwork", "other_streams", "chapters", "unsupported_metadata"]
        },
        "output": {
            "container": "mp4", "video": "hevc", "tag": "hvc1", "faststart": true,
            "scale": "scale=trunc(iw/2)*2:trunc(ih/2)*2",
            "map": "all_streams", "metadata": "preserve", "audio": "copy",
            "subtitles": "copy", "max_muxing_queue_size": 1024,
            "publication": "validated_temporary_candidate_no_replace"
        },
        "required_checks": [
            "provider_and_ffmpeg_identity", "selected_encoder_initialization",
            "input_identity_and_stream_compatibility", "distinct_absent_output",
            "full_decode_and_timing", "dimensions_aspect_and_color",
            "codec_pixel_format_and_bit_depth", "stream_copy_and_metadata",
            "hvc1_and_faststart", "output_identity_and_receipt"
        ]
    })
}

/// Discover the two source presets and their provider requirements.
#[must_use]
pub fn catalog() -> Value {
    json!({
        "schema_version": "flow.ffmpeg-presets/v1",
        "commands": {
            "plan": "ffmpeg-plan", "readiness": "ffmpeg-probe", "export": "ffmpeg-export",
            "step_selection": "zero_based_index_required_for_multiple_steps",
            "approval": "independent_preview_digest_per_operation",
            "readiness_sample": "two_generated_frames_320x240",
            "readiness_authorizes_export": false,
            "release_qualified": false
        },
        "request": {
            "schema_version": SCHEMA, "max_bytes": MAX_BYTES, "max_steps": MAX_STEPS,
            "paths": "absolute_posix_mp4",
            "step_input": "source_or_earlier_output",
            "receipt_version": {"choices":[1,2], "default":1, "measurements":2}
        },
        "contract": contract(),
        "presets": [
            {
                "id": "hevc-software-quality", "version": VERSION,
                "description": "Software HEVC for a slower 10-bit encode.",
                "encoder": "libx265", "pixel_format": "yuv420p10le", "speed": "slow",
                "crf": {"integer": [0, 51], "default": default_crf()}
            },
            {
                "id": "hevc-macos-quality", "version": VERSION,
                "description": "Hardware HEVC for a qualified Mac with explicit bit depth.",
                "encoder": "hevc_videotoolbox",
                "pixel_format": {"required": true, "choices": ["nv12", "p010le"]},
                "quality": {"integer": [1, 100], "default": default_quality()}
            }
        ]
    })
}

// Lexical checks only. The provider must independently rebind file identities
// and refuse aliases, symlinks and existing destinations on the target volume.
fn media_path(path: &str) -> bool {
    path.len() <= 4096
        && path.starts_with('/')
        && !path.contains('\\')
        && !path.chars().any(char::is_control)
        && path[1..].split('/').all(|part| !matches!(part, "" | "." | ".."))
        && path.rsplit('/').next().is_some_and(|name| {
            name.len() > 4 && name.to_ascii_lowercase().ends_with(".mp4")
        })
}

/// Resolve an ordered pipeline without opening the media or selecting a fallback.
///
/// # Errors
/// Returns invalid input for ambiguous JSON, unknown options or versions,
/// out-of-range settings, unsafe path spellings or unresolved dependencies.
pub fn plan(bytes: &[u8]) -> Result<Value, Error> {
    // Serde can otherwise accept positional sequences for named structs.
    let raw: Value = strict_json::decode(bytes, MAX_BYTES)?;
    let steps = raw.get("steps").and_then(Value::as_array)
        .ok_or_else(|| invalid("pipeline object with steps required"))?;
    if !(1..=MAX_STEPS).contains(&steps.len()) || !steps.iter().all(Value::is_object) {
        return Err(invalid("expected 1 to 16 named step objects"));
    }
    let request: Pipeline = serde_json::from_value(raw)
        .map_err(|_| invalid("closed HEVC pipeline and encoder-specific options required"))?;
    if request.schema_version != SCHEMA || !media_path(&request.source) {
        return Err(invalid("expected flow.ffmpeg-pipeline/v1 and absolute MP4 source"));
    }

    let mut outputs: Vec<&str> = Vec::new();
    let mut resolved = Vec::new();
    for step in &request.steps {
        let dependency = if step.input == request.source {
            None
        } else {
            let index = outputs.iter().position(|path| *path == step.input.as_str())
                .ok_or_else(|| invalid("step must read the source or an earlier output"))?;
            if request.steps[index].preset.bit_depth() > step.preset.bit_depth() {
                return Err(invalid("preset chain would reduce the previous output bit depth"));
            }
            Some(index)
        };
        if !media_path(&step.output)
            || step.output == request.source
            || outputs.contains(&step.output.as_str())
        {
            return Err(invalid("distinct absolute MP4 output required for each step"));
        }
        let settings = step.preset.settings()?;
        if !matches!(step.receipt_version, 1 | 2) {
            return Err(invalid("receipt_version must be 1 or 2"));
        }
        let mut item = json!({
            "index": outputs.len(), "depends_on": dependency,
            "input": step.input, "output": step.output,
            "preset": step.preset, "settings": settings
        });
        // Omitting v1 preserves existing Studio and evidence bindings.
        if step.receipt_version == 2 { item["receipt_version"] = json!(2); }
        resolved.push(item);
        outputs.push(&step.output);
    }
    Ok(json!({
        "schema_version": "flow.ffmpeg-plan/v1",
        "source": request.source, "steps": resolved, "contract": contract(),
        "media_inspected": false, "execution_authorized": false
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::delivery::{Outcome, execute, parse};

    const EXAMPLE: &[u8] = include_bytes!("../../examples/hevc-presets.json");

    fn example() -> Value {
        serde_json::from_slice(EXAMPLE).unwrap()
    }

    fn resolve(value: &Value) -> Result<Value, Error> {
        plan(&serde_json::to_vec(value).unwrap())
    }

    #[test]
    fn receipt_choice_is_explicit_and_scoped_per_step() {
        let mut request = example();
        let legacy = resolve(&request).unwrap();
        request["steps"][0]["receipt_version"] = json!(1);
        assert_eq!(resolve(&request).unwrap(), legacy);
        request["steps"][0]["receipt_version"] = json!(2);
        let planned = resolve(&request).unwrap();
        assert_eq!(planned["steps"][0]["receipt_version"], 2);
        assert_eq!(planned["steps"][1], legacy["steps"][1]);
        for bad in [json!(0), json!(3), json!("2"), Value::Null] {
            request["steps"][0]["receipt_version"] = bad;
            assert!(resolve(&request).is_err());
        }
    }

    #[test]
    fn discovers_both_presets_without_a_provider_or_execution_authority() {
        let result = plan(EXAMPLE).unwrap();
        assert_eq!(result, plan(EXAMPLE).unwrap());
        let discovery = catalog();
        let commands = &discovery["commands"];
        for (role, name) in [("plan","ffmpeg-plan"), ("readiness","ffmpeg-probe"), ("export","ffmpeg-export")] {
            assert_eq!(commands[role], name);
            assert!(crate::command::delivery::COMMANDS.contains(&name));
        }
        assert_eq!(commands["readiness_authorizes_export"], false);
        assert_eq!(commands["release_qualified"], false);
        assert_eq!(result["contract"], discovery["contract"]);
        assert_eq!(result["contract"]["provider"], "renderflow");
        assert_eq!(result["contract"]["required_tool"], "ffmpeg");
        assert!(result["contract"]["provider_binding"].is_null());
        assert_eq!(result["contract"]["execution"], "unavailable");
        assert_eq!(result["contract"]["fallback"], "none");
        assert_eq!(result["execution_authorized"], false);
        assert_eq!(result["media_inspected"], false);
        assert_eq!(result["source"], "/media/Passionate 夢/master.mp4");
        for index in 0..2 {
            let step = &result["steps"][index];
            let entry = &discovery["presets"][index];
            assert_eq!(step["input"], result["source"]);
            assert!(step["depends_on"].is_null());
            assert_eq!(step["preset"]["id"], entry["id"]);
            assert_eq!(step["preset"]["version"], entry["version"]);
            assert_eq!(step["settings"]["encoder"], entry["encoder"]);
        }
        let sw = &result["steps"][0]["settings"];
        let mac = &result["steps"][1]["settings"];
        assert_eq!(sw["crf"], 22);
        assert!(sw.get("quality").is_none());
        assert_eq!(mac["quality"], 65);
        assert_eq!(mac["bit_depth"], 10);
        for key in ["crf", "speed", "x265_log_level"] {
            assert!(mac.get(key).is_none());
        }
    }

    #[test]
    fn resolves_explicit_dependencies_and_per_encoder_bounds() {
        let mut req = example();
        req["steps"][1]["input"] = req["steps"][0]["output"].clone();
        let result = resolve(&req).unwrap();
        assert_eq!(result["steps"][1]["depends_on"], 0);
        req["steps"][1]["preset"]["pixel_format"] = json!("nv12");
        assert!(resolve(&req).is_err());
        req = example();
        for (crf, quality) in [(0, 1), (51, 100)] {
            req["steps"][0]["preset"]["crf"] = json!(crf);
            req["steps"][1]["preset"]["quality"] = json!(quality);
            req["steps"][1]["preset"]["pixel_format"] = json!("nv12");
            let result = resolve(&req).unwrap();
            assert_eq!(result["steps"][0]["settings"]["crf"], crf);
            assert_eq!(result["steps"][1]["settings"]["quality"], quality);
            assert_eq!(result["steps"][1]["settings"]["bit_depth"], 8);
        }
    }

    #[test]
    fn refuses_mismatched_and_unbounded_parameters() {
        for (index, key, value) in [
            (0, "crf", json!(52)),
            (0, "crf", json!(null)),
            (0, "quality", json!(65)),
            (0, "args", json!(["-y"])),
            (0, "version", json!(2)),
            (1, "id", json!("other")),
            (1, "crf", json!(22)),
            (1, "quality", json!(0)),
            (1, "quality", json!(101)),
            (1, "quality", json!(22.5)),
            (1, "pixel_format", json!("auto")),
            (1, "fallback", json!("software")),
        ] {
            let mut req = example();
            req["steps"][index]["preset"][key] = value;
            assert!(resolve(&req).is_err(), "{key}");
        }
        let mut req = example();
        req["steps"][1]["preset"].as_object_mut().unwrap().remove("pixel_format");
        assert!(resolve(&req).is_err());
    }

    #[test]
    fn blocks_ambiguous_documents_and_unsafe_bindings() {
        let raw = std::str::from_utf8(EXAMPLE).unwrap().replacen(
            "\"version\": 1", "\"version\": 9, \"version\": 1", 1,
        );
        assert!(plan(raw.as_bytes()).is_err());
        let mut oversized = EXAMPLE.to_vec();
        oversized.resize(MAX_BYTES + 1, b' ');
        assert!(plan(&oversized).is_err());
        let mut req = example();
        req["steps"][0]["input"] = req["steps"][1]["output"].clone();
        assert!(resolve(&req).is_err());
        for path in [
            "relative.mp4", "/a/../out.mp4", "/./out.mp4", "//out.mp4", "/bad\n.mp4",
            "/a.mkv", "/media/Passionate 夢/master.mp4", "/media/Passionate 夢/software.mp4",
        ] {
            let mut req = example();
            req["steps"][1]["output"] = json!(path);
            assert!(resolve(&req).is_err(), "{path}");
        }
        let mut req = example();
        req["steps"] = json!([]);
        assert!(resolve(&req).is_err());
        req["steps"] = json!([["/a.mp4", "/b.mp4", example()["steps"][0]["preset"]]]);
        assert!(resolve(&req).is_err());
    }

    #[test]
    fn command_grammar_and_example_use_the_product_envelope() {
        assert!(parse(vec!["ffmpeg-plan".into()]).is_err());
        assert!(parse(vec!["ffmpeg-presets".into(), "--request".into(), "x".into()]).is_err());
        let list = parse(vec!["ffmpeg-presets".into(), "--format".into(), "json".into()]).unwrap();
        assert_eq!(execute(&list, &|| false).result, Some(catalog()));
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/hevc-presets.json").canonicalize().unwrap();
        let args = parse(vec!["ffmpeg-plan".into(), "--request".into(), path.into_os_string()]).unwrap();
        let response = execute(&args, &|| false);
        assert_eq!(response.outcome, Outcome::Complete);
        assert_eq!(response.result, Some(plan(EXAMPLE).unwrap()));
        assert_eq!(execute(&args, &|| true).exit_code, 130);
    }
}
