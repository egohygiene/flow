//! Generate one private, re-readable work selection without provider execution.
use super::*;

#[derive(Default)]
pub(crate) struct Starter {
    pub work_id: String,
    pub title: Option<String>,
    pub language: Option<String>,
    pub creator: Option<String>,
    pub video: Option<PathBuf>,
    pub video_audio: Option<String>,
    pub recipe: Option<PathBuf>,
    pub preparation: Option<PathBuf>,
    pub audio: Option<PathBuf>,
    pub manual_srt: Option<PathBuf>,
    pub installation: Option<PathBuf>,
    pub receipt: Option<String>,
    pub tools: Option<PathBuf>,
    pub tools_version: Option<String>,
}

fn regular(input: &Path, max: u64) -> Result<(), Error> {
    utf8(input)?;
    if input.canonicalize().ok().as_deref() != Some(input)
        || !fs::symlink_metadata(input).is_ok_and(|m| m.is_file() && (1..=max).contains(&m.len())) {
        return Err(invalid("select a canonical, nonempty regular input within the configured size limit"));
    }
    Ok(())
}

fn configuration(s: &Starter, token: &dyn CancellationSignal) -> Result<Option<Source>, Error> {
    if let Some(recipe) = &s.recipe {
        if s.video.is_none() || s.video_audio.is_some() || s.tools_version.is_some() {
            return Err(invalid("a source recipe requires video and owns its own audio and encoder settings"));
        }
        let _:Value = command::strict_json::decode(&command::read_document(recipe, 131_072)?, 131_072)?;
        let preparation = s.preparation.as_ref().map(|path|
            FilePin::observe(&NativePath::from_path(path),16_384,token)).transpose()?;
        return Ok(Some(Source::Recipe { configuration:recipe.clone(), preparation }));
    }
    if s.preparation.is_some() { return Err(invalid("a preparation pin requires a source recipe")); }
    if s.video.is_none() {
        if s.video_audio.is_some() || s.tools_version.is_some() {
            return Err(invalid("video settings require a selected video"));
        }
        return Ok(None);
    }
    let audio = s.video_audio.as_deref().ok_or_else(|| invalid("select --video-audio aac_stream1 or no_audio"))?;
    if s.installation.is_some() && s.tools.is_none() {
        return Err(invalid("a live import requires the selected FFmpeg tool directory and version"));
    }
    if !matches!((&s.tools, s.tools_version.as_deref()), (None, None) | (Some(_), Some("8.0.1"))) {
        return Err(invalid("the import contract requires FFmpeg and FFprobe 8.0.1 together"));
    }
    // Reuse the assembly defaults, replacing every example tool and media locator.
    let example:Value = serde_json::from_slice(include_bytes!("../../../examples/publishing/studio.json"))
        .map_err(|_| invalid("assembly defaults unavailable"))?;
    let mut tools = example["source"]["tools"].clone();
    for name in ["ffmpeg","ffprobe"] {
        tools[name] = if let Some(dir) = &s.tools {
            let path = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
            let file = FilePin::observe(&NativePath::from_path(&path),536_870_912,token)?;
            json!({"executable":utf8(&path)?, "sha256":file.sha256,"version":"8.0.1"})
        } else {
            json!({"executable":null,"sha256":null,"version":"8.0.1"})
        };
    }
    Ok(Some(Source::Import {audio:audio.to_owned(), tools}))
}

pub(crate) fn initialize(s: &Starter, root: &Path, token: &dyn CancellationSignal) -> Result<Value, Error> {
    cancelled(token)?;
    native::path(&NativePath::from_path(root))?;
    utf8(root)?;
    if s.manual_srt.is_some() && s.language.is_none() {
        return Err(invalid("use --language for manually timed lyrics"));
    }
    let limits = native::Limits::default();
    for input in s.video.iter().chain(&s.audio).chain(&s.manual_srt) {
        regular(input, limits.max_input_bytes)?;
    }
    if let Some(input) = &s.audio {
        if !input.extension().and_then(|v| v.to_str()).is_some_and(|v| v.eq_ignore_ascii_case("wav")) {
            return Err(invalid("the starter audio profile selects a WAV source"));
        }
    }
    if let Some(srt) = &s.manual_srt { regular(srt,16_777_216)?; }
    let installation = match (&s.installation, &s.receipt) {
        (None, None) => None,
        (Some(path), Some(sha)) if !overlap(root, path) => {
            distribution::selected_installation(path, sha, token)?;
            Some(Installation { root:NativePath::from_path(path), receipt_sha256:sha.clone() })
        }
        _ => return Err(invalid("select both a separate installation root and its trusted receipt digest")),
    };
    if let Some(dir) = &s.tools {
        if dir.canonicalize().ok().as_deref() != Some(dir) || !dir.is_dir() || overlap(dir, root) {
            return Err(invalid("choose a canonical tool directory separate from Studio files"));
        }
        utf8(dir)?;
    }
    let preset = Studio {
        schema_version:"flow.studio-preset/v1".into(), preset_id:"local-archive".into(),
        installation, source:configuration(s, token)?, hevc:None, optiflow_executable:None,
        audio:s.audio.as_ref().map(|_| AudioSettings { format:"wav".into(), options:root.join("audio-options.json") }),
        finishes:vec![], rows:RowSelection::default(), finishing_row:None,
        destinations:vec![Destination::Archive],
        tool_directories:s.tools.iter().map(|path| NativePath::from_path(path)).collect(),
        limits,
    };
    let work = Work {
        schema_version:"flow.studio-work/v1".into(),
        metadata:pilot::Metadata {
            work_id:s.work_id.clone(), title:s.title.clone().unwrap_or_else(|| s.work_id.clone()),
            language:s.language.clone().unwrap_or_else(|| "und".into()),
        },
        workspace:root.join("workspace"), retries:Default::default(), video:s.video.clone(), audio:s.audio.clone(),
        manual_srt:s.manual_srt.clone(), variants:vec![], hevc:vec![], inspection:None,
        destinations:None, handoff:Some(handoff::SelectionFields {
            metadata:crate::delivery::OperatorMetadata {
                creators:s.creator.iter().cloned().collect(), ..Default::default()
            }, assignments:vec![], artwork:None,
        }),
    };
    let config = bytes(&preset)?;
    let selection = bytes(&work)?;
    let checked = Selection::read(&config,&selection)?;
    let mut files = vec![("studio.json",config),("work.json",selection)];
    if preset.audio.is_some() {
        files.push(("audio-options.json",include_bytes!("../../../examples/publishing/audio-options.json").to_vec()));
    }
    cancelled(token)?;
    create(root)?;
    let result = (|| -> Result<Value, Error> {
        let mut inventory = vec![];
        for (name, data) in files {
            cancelled(token)?;
            let path = root.join(name);
            write(&path, &data)?;
            if command::read_document(&path, 262_144)? != data {
                return Err(error(Code::StalePlan, "starter file changed during creation"));
            }
            inventory.push(json!({"name":name,"sha256":command::hash(&data)}));
        }
        let config = root.join("studio.json");
        let work = root.join("work.json");
        plan::current(&checked, &config, &work)?;
        Ok(json!({
            "schema_version":"flow.studio-starter/v1","directory":root,"files":inventory,
            "installation_selected":preset.installation.is_some(),
            "import_tools_missing":s.video.is_some() && s.recipe.is_none() && s.tools.is_none(),
            "tool_versions_probed":false, "provider_invoked":false, "publication_authorized":false,
            "selection":checked.summary()?, "next_argv":["flow","studio","--preset",config,"--work",work]
        }))
    })();
    result.map_err(|mut e| { e.recovery_directory = Some(NativePath::from_path(root)); e })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn starter_round_trip_is_private_and_never_replaces_an_existing_selection() {
        let temp = std::env::temp_dir().canonicalize().unwrap()
            .join(format!("studio-init-{}", std::process::id()));
        create(&temp).unwrap();
        let root = temp.join("A song 雪");
        let video = temp.join("video.mp4");
        let srt = temp.join("manual.srt");
        let audio = temp.join("source.wav");
        write(&video,b"synthetic bytes").unwrap();
        write(&srt,b"1\n00:00:00,000 --> 00:00:01,000\nExample\n").unwrap();
        write(&audio,b"synthetic audio bytes").unwrap();
        let mut spec = Starter {work_id:"example".into(), video:Some(video.clone()),
            manual_srt:Some(srt), audio:Some(audio), ..Default::default()};
        let token = &crate::NeverCancelled;
        assert!(initialize(&spec,&root,token).is_err());
        spec.language = Some("en".into());
        assert!(initialize(&spec,&root,token).is_err());
        spec.video_audio = Some("aac_stream1".into());
        assert!(initialize(&spec,&root,&|| true).is_err());
        assert!(!root.exists());
        let result = initialize(&spec,&root,token).unwrap();
        assert_eq!(result["files"].as_array().unwrap().len(),3);
        assert_eq!(result["import_tools_missing"],true);
        let config = root.join("studio.json");
        let work = root.join("work.json");
        let raw = fs::read_to_string(&config).unwrap();
        assert!(!raw.contains("/synthetic/"));
        let report = guide(&config,&work,None,None,None,token).unwrap();
        assert_eq!(report["phase"],"preview_only");
        assert_eq!(report["selection"]["required_artifacts"],json!(["clean_master","lyrics_bundle","audio_bundle"]));
        assert!(!root.join("workspace").exists());
        assert!(initialize(&spec,&root,token).is_err());
        assert_eq!(fs::read_to_string(&config).unwrap(),raw);
        assert_eq!(fs::read(&video).unwrap(),b"synthetic bytes");
        fs::remove_dir_all(temp).unwrap();
    }
}
