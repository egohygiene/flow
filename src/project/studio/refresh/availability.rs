//! Explain capability reachability independently of this run's selection.
use super::*;

pub(super) fn roots(work: &Work) -> [(&'static str, Option<&Path>); 3] {
    [("video", work.video.as_deref()), ("manual_srt", work.manual_srt.as_deref()),
        ("audio", work.audio.as_deref())]
}

// These are hints from the selected work, not a probe or a content claim.
fn media(path: &Path) -> Option<&'static str> {
    Some(match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "mp4" => "video/mp4",
        "mov" => "video/quicktime",
        "mkv" => "video/x-matroska",
        "webm" => "video/webm",
        "wav" => "audio/wav",
        "flac" => "audio/flac",
        "mp3" => "audio/mpeg",
        "m4a" => "audio/mp4",
        "srt" => "application/x-subrip",
        _ => return None,
    })
}

fn matches_type(patterns: &Value, actual: &str) -> bool {
    let Some((family, subtype)) = actual.split_once('/') else { return false };
    !family.is_empty() && !subtype.is_empty() && !actual.contains('*')
        && !subtype.contains('/') && patterns.as_array().is_some_and(|items| {
            items.iter().filter_map(Value::as_str).any(|p|
                p == actual || p.strip_suffix("/*") == Some(family))
        })
}

fn class(cap: &Value) -> &'static str {
    if cap.is_null() { return "unresolved"; }
    if cap["effects"].as_array().is_none_or(|list| list.iter().any(|e|
        !matches!(e.as_str(), Some("filesystem-read" | "filesystem-write" |
            "environment-read" | "subprocess" | "gpu")))) {
        return "external_action";
    }
    if cap["content_changes"] == false { "observation" } else { "transformation" }
}

pub(super) fn index(packet: &Packet, id: &str) -> Result<usize, Error> {
    packet.targets.iter().position(|t| t.id == id)
        .ok_or_else(|| invalid("missing refresh target"))
}

pub(super) fn annotate(
    packet: &Packet, work: &Work, order: &[String], rows: &mut [Value],
) -> Result<(), Error> {
    let sources = roots(work);
    for id in order {
        let i = index(packet, id)?;
        let t = &packet.targets[i];
        let cap = &rows[i]["binding"]["capability"];
        let kind = class(cap);
        let input = if let Some((_, source)) = sources.iter().find(|(k, _)| *k == t.source) {
            match source {
                None => Err("missing_source"),
                Some(path) => media(path).ok_or("unknown_input_format"),
            }
        } else {
            let parent = index(packet, &t.source)?;
            if rows[parent]["available"] == true {
                Ok(packet.targets[parent].media_type.as_str())
            } else { Err("upstream_blocked") }
        };
        let reason = match input {
            _ if cap.is_null() => "unresolved_capability",
            _ if kind == "external_action" => "separate_authority_required",
            Err(why) => why,
            Ok(mime) if !matches_type(&cap["accepts"], mime) => "input_not_accepted",
            Ok(_) if !matches_type(&cap["produces"], &t.media_type) => "output_not_declared",
            Ok(_) => "reachable",
        };
        let row = &mut rows[i];
        row["class"] = json!(kind);
        row["input_type_hint"] = json!(input.ok());
        row["available"] = json!(reason == "reachable");
        row["reason"] = json!(reason);
        row["state"] = json!(if row["included"] != true { "excluded" }
            else if reason != "reachable" { "blocked" } else { "available" });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_missing_processor_unavailable_parent_and_separate_authority() {
        let raw = include_bytes!("../../../../examples/publishing/refresh.json");
        let packet = parse(raw, &command::hash(raw)).unwrap();
        let mut work: Work = serde_json::from_slice(
            include_bytes!("../../../../examples/publishing/work.json")).unwrap();
        let mut rows = resolve(&packet, &crate::NeverCancelled).unwrap();
        let order = profiles::choose(&packet, &mut rows, "default", None).unwrap();
        let row = |id: &str| index(&packet, id).unwrap();
        annotate(&packet, &work, &order, &mut rows).unwrap();
        assert_eq!(rows[row("timing")]["class"], "observation");
        assert_eq!(rows[row("archive")]["state"], "available");
        assert_eq!(rows[row("compact")]["reason"], "unresolved_capability");
        assert_eq!(rows[row("listening")]["state"], "excluded");
        assert_eq!(rows[row("listening")]["available"], true);
        work.audio = None;
        rows[row("lyrics")]["binding"]["capability"]["effects"] = json!(["publish"]);
        annotate(&packet, &work, &order, &mut rows).unwrap();
        assert_eq!(rows[row("lyrics")]["class"], "external_action");
        assert_eq!(rows[row("archive")]["reason"], "missing_source");
        assert_eq!(rows[row("listening")]["reason"], "upstream_blocked");
        assert!(!matches_type(&json!(["video/*"]), "audio/wav"));
    }
}
