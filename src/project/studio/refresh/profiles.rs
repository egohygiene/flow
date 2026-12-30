//! Finite selection. Explicit choices may narrow a profile, never widen one.
use super::*;

const NAMED: [&str; 4] = ["default", "quality", "storage", "compatibility"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Saved {
    profile: String,
    targets: Option<Vec<String>>,
}

pub(super) struct Choice {
    pub(super) profile: String,
    pub(super) targets: Option<String>,
    pub(super) origin: Value,
    pub(super) order: Vec<String>,
}

pub(super) fn select(
    packet: &Packet, rows: &mut [Value], profile_arg: Option<&str>, targets_arg: Option<&str>,
) -> Result<Choice, Error> {
    let saved = packet.selection_defaults.as_ref();
    let preset = saved.map_or("default", |s| s.profile.as_str());
    let subset = saved.and_then(|s| s.targets.as_deref());
    if subset.is_some_and(|ids| ids.is_empty() || ids.len() > MAX_TARGETS
        || ids.iter().any(|id| !identifier(id))) {
        return Err(invalid("saved targets must be a nonempty list of bounded target IDs"));
    }
    let configured = subset.map(|ids| ids.join(","));
    // A CLI override must not hide an invalid saved choice. The same selector
    // validates both sets and annotates all rows again if flags changed them.
    let original = choose(packet, rows, preset, configured.as_deref())?;
    let profile = profile_arg.unwrap_or(preset);
    let targets = targets_arg.or(configured.as_deref());
    let order = if profile_arg.is_some() || targets_arg.is_some() {
        choose(packet, rows, profile, targets).map_err(|cause| {
            if targets_arg.is_none() && configured.is_some()
                && (profile == "full" || NAMED.contains(&profile)) {
                error(Code::Usage, "saved targets are outside this profile, select compatible --targets")
            } else {
                cause
            }
        })?
    } else { original };
    let origin = |flag: bool, configured: bool| {
        if flag { "cli" } else if configured { "packet" } else { "default" }
    };
    Ok(Choice {
        profile: profile.to_owned(),
        targets: targets.map(str::to_owned),
        origin: json!({
            "profile":origin(profile_arg.is_some(), saved.is_some()),
            "targets":origin(targets_arg.is_some(), configured.is_some()),
        }),
        order,
    })
}

pub(super) fn defaults() -> Vec<String> {
    vec!["default".into()]
}

pub(super) fn choose(
    packet: &Packet, rows: &mut [Value], profile: &str, requested: Option<&str>,
) -> Result<Vec<String>, Error> {
    if !NAMED.contains(&profile) && profile != "full" {
        return Err(error(Code::Usage, "choose default, quality, storage, compatibility or full"));
    }
    let mut eligible = BTreeSet::new();
    let mut all = BTreeSet::new();
    for t in &packet.targets {
        if t.profiles.len() > NAMED.len()
            || t.profiles.iter().enumerate().any(|(i, p)|
                !NAMED.contains(&p.as_str()) || t.profiles[..i].contains(p)) {
            return Err(invalid("each named profile may appear only once"));
        }
        if profile == "full" || t.profiles.iter().any(|p| p == profile) {
            eligible.insert(t.id.clone());
        }
        all.insert(t.id.clone());
    }
    let mut chosen = BTreeSet::new();
    if let Some(raw) = requested {
        for id in raw.split(',') {
            if !eligible.contains(id) || !chosen.insert(id.to_owned()) {
                return Err(error(Code::Usage, "select unique target IDs inside the reviewed profile"));
            }
        }
    } else {
        chosen = eligible.clone();
    }
    // Sort the complete graph, including inactive branches. No back edge may
    // be concealed by changing the selected profile or the declaration order.
    let mut order = Vec::new();
    let mut seen = BTreeSet::new();
    while order.len() < all.len() {
        let next = packet.targets.iter().filter(|t| !seen.contains(&t.id))
            .filter(|t| matches!(t.source.as_str(), "video" | "manual_srt" | "audio")
                || seen.contains(&t.source))
            .min_by(|a,b| a.id.cmp(&b.id))
            .ok_or_else(|| invalid("refresh graph contains a cycle or missing input"))?;
        seen.insert(next.id.clone());
        order.push(next.id.clone());
    }
    let mut included = chosen.clone();
    for id in order.iter().rev() {
        if included.contains(id) {
            let parent = &packet.targets.iter().find(|t| &t.id == id)
                .ok_or_else(|| invalid("missing refresh target"))?.source;
            if all.contains(parent) { included.insert(parent.clone()); }
        }
    }
    for (row, t) in rows.iter_mut().zip(&packet.targets) {
        row["included"] = json!(included.contains(&t.id));
        row["selection"] = json!(if chosen.contains(&t.id) { "requested" }
            else if included.contains(&t.id) { "dependency" }
            else if eligible.contains(&t.id) { "not_selected" }
            else { "outside_profile" });
    }
    Ok(order)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Packet {
        let raw = include_bytes!("../../../../examples/publishing/refresh.json");
        parse(raw, &command::hash(raw)).unwrap()
    }

    #[test]
    fn reviewed_subset_survives_profile_changes_and_flags_are_local() {
        let mut p = sample();
        let mut rows = vec![json!({}); p.targets.len()];
        let small = select(&p, &mut rows, None, None).unwrap();
        assert_eq!(small.profile, "default");
        assert_eq!(small.origin["targets"], "default");
        p.selection_defaults = Some(Saved {
            profile: "storage".into(), targets: Some(vec!["listening".into()]),
        });
        let planned = select(&p, &mut rows, None, None).unwrap();
        assert_eq!(planned.profile, "storage");
        assert_eq!(planned.targets.as_deref(), Some("listening"));
        assert_eq!(planned.origin["profile"], "packet");
        assert_eq!(rows[availability::index(&p, "archive").unwrap()]["selection"], "dependency");
        let narrow = select(&p, &mut rows, Some("full"), None).unwrap();
        assert_eq!(narrow.targets, planned.targets);
        assert_eq!(narrow.origin["targets"], "packet");
        assert!(select(&p, &mut rows, Some("quality"), None).is_err());
        let flags = select(&p, &mut rows, Some("quality"), Some("review")).unwrap();
        assert_eq!(flags.origin, json!({"profile":"cli","targets":"cli"}));
        assert_eq!(rows[availability::index(&p,"listening").unwrap()]["included"], false);
        for ids in [vec![], vec!["listening,stream"], vec!["stream","stream"], vec!["lyrics"]] {
            p.selection_defaults.as_mut().unwrap().targets =
                Some(ids.into_iter().map(str::to_owned).collect());
            assert!(select(&p, &mut rows, Some("full"), Some("timing")).is_err());
        }
    }

    #[test]
    fn bounded_choices_retain_required_parents_and_refuse_cycles() {
        let mut p = sample();
        p.targets.truncate(1);
        p.targets[0].profiles = vec!["quality".into()];
        let mut child: Target = serde_json::from_value(json!(&p.targets[0])).unwrap();
        child.source = p.targets[0].id.clone();
        child.id = "copy".into();
        child.profiles = defaults();
        p.targets.push(child);
        let mut rows = vec![json!({}),json!({})];
        let order = choose(&p,&mut rows,"default",Some("copy")).unwrap();
        assert_eq!(order,vec!["timing","copy"]);
        assert_eq!(rows[0]["selection"],"dependency");
        assert!(choose(&p,&mut rows,"quality",Some("copy")).is_err());
        assert!(choose(&p,&mut rows,"full",Some("copy,copy")).is_err());
        for name in ["default","quality","storage","compatibility","full"] {
            choose(&p,&mut rows,name,None).unwrap();
        }
        assert!(rows.iter().all(|r| r["included"] == true));
        p.targets[0].source = "copy".into();
        assert!(choose(&p,&mut rows,"storage",None).is_err());
    }
}
