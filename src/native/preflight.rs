//! Fixed Aniflow read-only command delivery over the existing bounded runner.
use super::*;
#[derive(Debug,Clone,Copy)]
pub(crate) enum Phase{Contract,Doctor,Compatibility,Resources,Remaining}
impl Phase{
    pub(crate) fn label(self)->&'static str{match self{
        Self::Contract=>"contract",Self::Doctor=>"doctor",Self::Compatibility=>"compatibility",
        Self::Resources=>"resources",Self::Remaining=>"remaining",
    }}
    fn command(self)->&'static str{match self{
        Self::Contract=>"release_contract",Self::Doctor=>"video_prepare_source_doctor",
        Self::Compatibility=>"video_prepare_source_compatibility",Self::Resources=>"video_prepare_source_resources",
        Self::Remaining=>"video_prepare_source_remaining",
    }}
}
pub(crate) struct Inputs<'a>{
    pub provider:&'a FilePin,pub owner_request:&'a Path,pub prospective_run:&'a Path,
    pub evidence:&'a Path,pub tool_directories:&'a [NativePath],pub source_capture_bytes:u64,
    pub owner_preparation:Option<(&'a Path,&'a str)>,pub native_run:Option<&'a Path>,
}
pub(crate) struct Invocation{pub result:Value,pub envelope:FilePin}
pub(crate) fn invoke(inputs:&Inputs<'_>,phase:Phase,remaining_ms:u64,
    token:&dyn CancellationSignal)->Result<Invocation,Error>{
    cancelled(token)?;inputs.provider.current(536_870_912,token)?;
    let mut args:Vec<OsString>=vec!["--output".into(),"json".into()];
    if matches!(phase,Phase::Contract){args.push("release-contract".into());}else{
        args.extend(["video".into(),"prepare-source".into(),phase.label().into()]);
        if matches!(phase,Phase::Remaining){
            let (directory,sha)=inputs.owner_preparation.ok_or_else(||error(Code::InvalidInput,"exact owner preparation required"))?;
            let run=inputs.native_run.ok_or_else(||error(Code::InvalidInput,"exact native run required"))?;
            args.extend(["--directory".into(),directory.as_os_str().to_owned(),"--receipt-sha256".into(),sha.into(),
                "--source-run-directory".into(),run.as_os_str().to_owned(),
                "--checkpoint-timeout-milliseconds".into(),remaining_ms.min(21_600_000).to_string().into()]);
        }else{
            args.extend(["--request".into(),inputs.owner_request.as_os_str().to_owned()]);
            if matches!(phase,Phase::Compatibility|Phase::Resources){
                args.extend(["--preflight-timeout-milliseconds".into(),remaining_ms.min(21_600_000).to_string().into(),
                    "--preflight-capture-bytes".into(),inputs.source_capture_bytes.to_string().into()]);
            }
            if matches!(phase,Phase::Resources){
                args.extend(["--output-directory".into(),inputs.prospective_run.as_os_str().to_owned(),"--include-managed-cache".into()]);
            }
        }
    }
    let mut environment=vec![];
    if !inputs.tool_directories.is_empty(){
        environment.push((OsString::from("PATH"),std::env::join_paths(inputs.tool_directories.iter().map(path)
            .collect::<Result<Vec<_>,_>>()?).map_err(|_|error(Code::InvalidInput,"preflight tool PATH encoding"))?));
    }
    let capture=crate::runner::capture_native(&path(&inputs.provider.path)?,&args,&environment,remaining_ms,
        16_777_216,65_536,token).map_err(|e|match e{
            crate::runner::ProcessRunnerError::Cancelled{..}=>error(Code::Cancelled,"preflight cancelled; preserve private evidence"),
            _=>error(Code::RecoveryRequired,"preflight provider failed/exceeded bounds; preserve private evidence"),
        })?;
    let label=phase.label();
    write_bytes(&inputs.evidence.join(format!("{label}.stdout.json")),&capture.stdout)?;
    write_bytes(&inputs.evidence.join(format!("{label}.stderr")),&capture.stderr)?;
    write(&inputs.evidence.join(format!("{label}.exit.json")),&serde_json::json!({"code":capture.code}))?;
    inputs.provider.current(536_870_912,token)?;
    let envelope=FilePin::observe(&NativePath::from_path(&inputs.evidence.join(format!("{label}.stdout.json"))),MAX_DOCUMENT,token)?;
    if envelope.sha256!=release_cohort::sha256(&capture.stdout){return Err(error(Code::StalePlan,"retained preflight envelope changed"));}
    Ok(Invocation{result:aniflow::decode_capture(&capture,phase.command())?,envelope})
}
