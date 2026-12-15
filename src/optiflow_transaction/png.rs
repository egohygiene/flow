//! Fixed source-preserving PNG production -> independent native review ->
//! separately approved restorable replacement -> separately approved disposal.
use super::{error,sha,blake,read,write,text,location,closed,overlap,safe_id};
use crate::{CancellationSignal,command::{self,Code,Error},native::{self,FilePin},
    optiflow::NativePath,release_cohort::{self,Cohort,Row},
    release_evidence::{Admission,VerifiedEvidence}};
use serde::{Serialize,Deserialize};
use serde_json::{Value,json};
use std::{ffi::OsString,fs,path::{Path,PathBuf},time::Instant};
pub const PROFILE:&str="lossless-png-replacement-v1";
pub(crate) const VALIDATOR:&str="optiflow.png-idat-preserve.v1";
pub(crate) const OXIPNG_VERSION:&str="10.2.1";
pub(crate) const VALIDATOR_CONTRACT:&[u8]=include_bytes!("../../schemas/provider-snapshots/optiflow/png-candidate-evidence-v1.schema.json");
const CONTRACTS:&[(&str,&str)]=&[
    ("png-candidate-contract-v1.schema.json",include_str!("../../schemas/provider-snapshots/optiflow/png-candidate-contract-v1.schema.json")),
    ("png-candidate-evidence-v1.schema.json",include_str!("../../schemas/provider-snapshots/optiflow/png-candidate-evidence-v1.schema.json")),
    ("png-candidate-artifact-set-v1.schema.json",include_str!("../../schemas/provider-snapshots/optiflow/png-candidate-artifact-set-v1.schema.json")),
    ("replacement-plan-v1.schema.json",include_str!("../../schemas/provider-snapshots/optiflow/replacement-plan-v1.schema.json")),
    ("replacement-approval-v1.schema.json",include_str!("../../schemas/provider-snapshots/optiflow/replacement-approval-v1.schema.json")),
    ("replacement-event-v1.schema.json",include_str!("../../schemas/provider-snapshots/optiflow/replacement-event-v1.schema.json")),
    ("png-finalization-preview-v1.schema.json",include_str!("../../schemas/provider-snapshots/optiflow/png-finalization-preview-v1.schema.json")),
    ("png-finalization-authorization-v1.schema.json",include_str!("../../schemas/provider-snapshots/optiflow/png-finalization-authorization-v1.schema.json")),
];
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection{
    pub schema_version:String,pub cohort:FilePin,pub row_id:String,pub provider:FilePin,pub descriptor:FilePin,
    pub source:FilePin,pub oxipng:FilePin,pub state_directory:NativePath,pub retention_directory:NativePath,
    pub workspace:NativePath,pub maximum_file_bytes:u64,pub reserve_bytes:u64,pub timeout_ms:u64,
}
impl Selection{
    pub fn from_json_slice(raw:&[u8])->Result<Self,Error>{
        let value:Self=command::strict_json::decode(raw,262_144)?;value.validate()?;Ok(value)
    }
    fn validate(&self)->Result<(),Error>{
        if self.schema_version!="flow.optiflow-png-selection/v1"||self.maximum_file_bytes==0||self.maximum_file_bytes>16_777_216
            ||self.reserve_bytes==0||self.reserve_bytes>1_099_511_627_776||self.timeout_ms==0||self.timeout_ms>600_000
            ||self.row_id.is_empty()||self.row_id.len()>4096||self.source.byte_count==0||self.source.byte_count>self.maximum_file_bytes
            ||self.oxipng.byte_count==0||self.oxipng.byte_count>67_108_864{
            return Err(error(Code::InvalidInput,"closed bounded PNG selection required"));
        }
        let workspace=native::path(&self.workspace)?;
        let state=native::path(&self.state_directory)?;
        let retention=native::path(&self.retention_directory)?;
        if overlap(&workspace,&state)||overlap(&workspace,&retention)||overlap(&state,&retention){
            return Err(error(Code::InvalidInput,"PNG workspace, state and original retention must be disjoint"));
        }
        for pin in [&self.cohort,&self.provider,&self.descriptor,&self.source,&self.oxipng]{
            let path=native::path(&pin.path)?;
            if pin.byte_count==0||!release_cohort::is_digest(&pin.sha256)
                ||overlap(&workspace,&path)||overlap(&state,&path)||overlap(&retention,&path){
                return Err(error(Code::InvalidInput,"PNG inputs/tools/evidence must stay outside mutable state and retention"));
            }
        }Ok(())
    }
    pub fn sha256(&self)->Result<String,Error>{self.validate()?;sha(self)}
    pub(crate) fn current(&self,source:bool,token:&dyn CancellationSignal)->Result<Row,Error>{
        self.validate()?;
        let cohort:Cohort=read(&self.cohort,1_048_576,token)?;
        cohort.validate().map_err(|_|error(Code::InvalidInput,"PNG cohort invalid"))?;
        let row=cohort.rows.iter().find(|r|r.id==self.row_id).cloned().ok_or_else(||error(Code::Unavailable,"PNG row missing"))?;
        if cohort.flow_version!=env!("CARGO_PKG_VERSION")||!super::valid_row(&row,PROFILE)
            ||row.artifact.as_ref().is_none_or(|a|a.sha256!=self.provider.sha256||a.byte_count!=self.provider.byte_count)
            ||!row.contracts.iter().any(|c|c.identifier=="optiflow.release-contract/v1"&&c.sha256==self.descriptor.sha256){
            return Err(error(Code::Unavailable,"exact independent v0.2 PNG row/artifact/contracts required"));
        }
        self.provider.current(536_870_912,token)?;self.oxipng.current(67_108_864,token)?;
        if source{self.source.current(self.maximum_file_bytes,token)?;}
        let descriptor:Value=read(&self.descriptor,8_388_608,token)?;
        if descriptor["schema_version"]!="optiflow.release-contract/v1"||descriptor["version"]!="0.2.0"
            ||!descriptor["profiles"].as_array().is_some_and(|rows|rows.iter().any(|r|r["id"]==PROFILE&&r["source_mutation"]==true
                &&r["validator_profile"]==VALIDATOR&&r["oxipng_version"]==OXIPNG_VERSION&&r["finalization_requires_separate_authority"]==true))
            ||!CONTRACTS.iter().all(|(name,doc)|descriptor["schemas"].as_array().is_some_and(|rows|rows.iter().any(|r|r["name"]==*name&&r["document"]==*doc))){
            return Err(error(Code::Unavailable,"native PNG profile/producer/validator/contract pin differs"));
        }
        for path in std::iter::once(&self.state_directory).chain(source.then_some(&self.retention_directory)){
            let p=native::path(path)?;
            if p.canonicalize().ok().as_deref()!=Some(p.as_path())||!fs::metadata(&p).is_ok_and(|m|m.is_dir()){
                return Err(error(Code::InvalidInput,"existing private native PNG state/retention directory required"));
            }
        }Ok(row)
    }
    pub(crate) fn protected(&self)->Result<Vec<PathBuf>,Error>{
        [&self.state_directory,&self.retention_directory,&self.source.path].into_iter().map(native::path).collect()
    }
}
pub fn save_document<T:Serialize>(selection:&Selection,output:&Path,value:&T)->Result<(),Error>{
    selection.validate()?;let output=command::absolute(output)?;
    let mut protected=selection.protected()?;
    protected.extend([&selection.workspace,&selection.cohort.path,&selection.provider.path,&selection.descriptor.path,&selection.oxipng.path]
        .into_iter().map(native::path).collect::<Result<Vec<_>,_>>()?);
    if protected.iter().any(|p|overlap(p,&output)){return Err(error(Code::InvalidInput,"PNG document overlaps selected protected scope"));}
    command::write_document(&output,value)
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationApproval{
    pub schema_version:String,pub selection_sha256:String,pub approved_by:String,
    pub trusted_unconfined:bool,pub source_preserving_generation_only:bool,pub admission:Admission,
}
impl GenerationApproval{
    fn validate(&self,s:&Selection,e:&VerifiedEvidence,t:&dyn CancellationSignal)->Result<(),Error>{
        s.current(true,t)?;
        if self.schema_version!="flow.optiflow-png-generation-approval/v1"||self.selection_sha256!=s.sha256()?
            ||self.approved_by.is_empty()||self.approved_by.len()>256||self.approved_by.chars().any(char::is_control)
            ||!self.trusted_unconfined||!self.source_preserving_generation_only
            ||self.admission!=e.admit_optiflow_png(s,None,false,t)?{
            return Err(error(Code::ApprovalRequired,"separate exact source-preserving PNG generation authority required"));
        }Ok(())
    }
}
pub fn approve_generation(s:&Selection,approved_by:String,trusted_unconfined:bool,e:&VerifiedEvidence,
    t:&dyn CancellationSignal)->Result<GenerationApproval,Error>{
    let a=GenerationApproval{schema_version:"flow.optiflow-png-generation-approval/v1".into(),selection_sha256:s.sha256()?,
        approved_by,trusted_unconfined,source_preserving_generation_only:true,admission:e.admit_optiflow_png(s,None,false,t)?};
    a.validate(s,e,t)?;Ok(a)
}
fn file_blake(pin:&FilePin,maximum:u64,t:&dyn CancellationSignal)->Result<String,Error>{
    use std::io::Read;
    use sha2::Digest;
    pin.current(maximum,t)?;
    let mut options=fs::OpenOptions::new();options.read(true);
    #[cfg(unix)]{
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(nix::libc::O_NOFOLLOW|nix::libc::O_CLOEXEC|nix::libc::O_NONBLOCK);
    }
    let mut file=options.open(native::path(&pin.path)?).map_err(|_|error(Code::Io,"PNG pin open failed"))?;
    if !file.metadata().is_ok_and(|m|m.is_file()&&m.len()==pin.byte_count){
        return Err(error(Code::StalePlan,"PNG pin file shape changed"));
    }
    let mut content=blake3::Hasher::new();let mut identity=sha2::Sha256::new();
    let mut count=0_u64;let mut buffer=[0_u8;65536];
    loop{
        if t.is_cancelled(){return Err(error(Code::Cancelled,"PNG byte observation cancelled"));}
        let n=file.read(&mut buffer).map_err(|_|error(Code::Io,"PNG pin read failed"))?;
        if n==0{break;}
        count=count.checked_add(n as u64).filter(|v|*v<=maximum&&*v<=pin.byte_count)
            .ok_or_else(||error(Code::StalePlan,"PNG pin grew beyond selected bound"))?;
        content.update(&buffer[..n]);identity.update(&buffer[..n]);
    }
    if count!=pin.byte_count||format!("{:x}",identity.finalize())!=pin.sha256{
        return Err(error(Code::StalePlan,"PNG bytes differ from exact selected pin"));
    }
    pin.current(maximum,t)?;Ok(content.finalize().to_hex().to_string())
}
struct Context<'a>{selection:&'a Selection,evidence:&'a VerifiedEvidence,review:Option<&'a Review>,root:PathBuf,directory:PathBuf,started:Instant,token:&'a dyn CancellationSignal}
impl Context<'_>{
    fn base(&self)->Result<Vec<OsString>,Error>{Ok(vec!["--no-config".into(),"--state-directory".into(),native::path(&self.selection.state_directory)?.into_os_string(),"--json".into()])}
    fn invoke(&self,label:&str,command:&str,args:&[OsString],mutation:bool)->Result<Value,Error>{
        self.selection.current(false,self.token)?;
        self.evidence.admit_optiflow_png(self.selection,if mutation{self.review}else{None},false,self.token)?;
        let remaining=self.selection.timeout_ms.checked_sub(self.started.elapsed().as_millis().try_into().unwrap_or(u64::MAX))
            .filter(|n|*n>0).ok_or_else(||error(Code::RecoveryRequired,"PNG operation deadline exceeded"))?;
        let value=super::invoke_provider(&self.selection.provider,&self.directory,label,command,args,remaining,self.token)?;
        self.selection.current(false,self.token)?;Ok(value)
    }
    fn contract(&self)->Result<(),Error>{
        let mut args=self.base()?;args.push("release-contract".into());
        if self.invoke("contract","release-contract",&args,false)?!=read::<Value>(&self.selection.descriptor,8_388_608,self.token)?{
            return Err(error(Code::Unavailable,"running PNG descriptor differs from selected artifact"));
        }Ok(())
    }
}
fn context<'a>(s:&'a Selection,e:&'a VerifiedEvidence,review:Option<&'a Review>,t:&'a dyn CancellationSignal)->Result<Context<'a>,Error>{
    let root=native::path(&s.workspace)?;
    let directory=(1..=128).map(|i|root.join(format!("attempt-{i:04}"))).find(|p|fs::symlink_metadata(p).is_err())
        .ok_or_else(||error(Code::RecoveryRequired,"PNG attempt bound reached"))?;
    crate::project::create(&directory)?;
    Ok(Context{selection:s,evidence:e,review,root,directory,started:Instant::now(),token:t})
}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Candidate{
    pub schema_version:String,pub selection_sha256:String,pub set_id:String,pub directory:NativePath,
    pub marker:FilePin,pub evidence:FilePin,pub candidate:FilePin,pub source_blake3:String,pub candidate_blake3:String,
    pub encoded_logical_reduction_bytes:u64,pub native_status:Value,
}

fn preservation(evidence:&Value)->Result<(),Error>{
    let validation=&evidence["validation"];
    let source=&validation["source_png"];let candidate=&validation["candidate_png"];
    if ["independent_byte_validation","exact_decoded_samples","ordered_non_idat_chunks_preserved","strict_encoded_reduction"]
        .iter().any(|k|validation[*k]!=true){
        return Err(error(Code::ProviderRefused,"native independent PNG preservation checks are incomplete"));
    }
    for facts in [source,candidate]{
        if facts["width"].as_u64().is_none_or(|n|n==0)||facts["height"].as_u64().is_none_or(|n|n==0)
            ||facts["bit_depth"]!=8||!matches!(facts["color_type"].as_u64(),Some(2|6))||facts["frames"]!=1
            ||facts["complete_decode"]!=true||facts["animation_chunks"]!=false||facts["unknown_unsafe_to_copy_chunks"]!=false
            ||facts["decoded_bytes"].as_u64().is_none_or(|n|n==0||n>67_108_864){
            return Err(error(Code::ProviderRefused,"native PNG facts do not match the finite static RGB/RGBA8 profile"));
        }
    }
    for key in ["width","height","bit_depth","color_type","frames","decoded_bytes",
        "ihdr_digest","decoded_samples_digest","non_idat_chunks_digest"]{
        if source[key]!=candidate[key]{return Err(error(Code::ProviderRefused,"native PNG preservation facts/digests disagree"));}
    }
    Ok(())
}

fn validate_candidate(s:&Selection,c:&Candidate,t:&dyn CancellationSignal)->Result<Value,Error>{
    let expected=native::path(&s.state_directory)?.join("candidates").join(&c.set_id);
    if c.schema_version!="flow.optiflow-png-candidate/v1"||c.selection_sha256!=s.sha256()?||!safe_id(&c.set_id)
        ||native::path(&c.directory)?!=expected||native::path(&c.marker.path)?!=expected.join("candidate-artifact-set.json")
        ||native::path(&c.evidence.path)?!=expected.join("evidence.json")||native::path(&c.candidate.path)?!=expected.join("candidate.png")
        ||c.candidate.byte_count==0||c.candidate.byte_count>=s.source.byte_count
        ||c.encoded_logical_reduction_bytes!=s.source.byte_count-c.candidate.byte_count{
        return Err(error(Code::ProviderRefused,"exact committed PNG source/candidate mapping and positive encoded reduction required"));
    }
    let marker:Value=read(&c.marker,16_384,t)?;let evidence:Value=read(&c.evidence,1_048_576,t)?;
    if marker["schema"]!="optiflow.png-candidate-artifact-set.v1"||marker["set_id"]!=c.set_id||marker["state"]!="committed"
        ||evidence["schema"]!="optiflow.png-candidate-evidence.v1"||evidence["profile"]!=VALIDATOR
        ||evidence["artifact_set_id"]!=c.set_id||location(&evidence["source"]["path"])?!=native::path(&s.source.path)?
        ||evidence["source"]["content"]["logical_bytes"].as_u64()!=Some(s.source.byte_count)
        ||evidence["source"]["content"]["digest"]["algorithm"]!="blake3-256"
        ||evidence["source"]["content"]["digest"]["value"]!=c.source_blake3
        ||evidence["candidate"]["content"]["digest"]["algorithm"]!="blake3-256"
        ||evidence["candidate"]["content"]["digest"]["value"]!=c.candidate_blake3
        ||evidence["candidate"]["content"]["logical_bytes"].as_u64()!=Some(c.candidate.byte_count)
        ||file_blake(&c.candidate,s.maximum_file_bytes,t)?!=c.candidate_blake3
        ||evidence["validation"]["independent_byte_validation"]!=true
        ||evidence["validation"]["exact_decoded_samples"]!=true
        ||evidence["validation"]["ordered_non_idat_chunks_preserved"]!=true
        ||evidence["validation"]["strict_encoded_reduction"]!=true
        ||evidence["producer"]["name"]!="oxipng"||evidence["producer"]["version"]!=OXIPNG_VERSION
        ||location(&evidence["producer"]["executable"])?!=native::path(&s.oxipng.path)?
        ||evidence["producer"]["binary_digest"]["algorithm"]!="blake3-256"
        ||evidence["producer"]["binary_digest"]["value"]!=file_blake(&s.oxipng,67_108_864,t)?
        ||evidence["cleanup"]["source_mutation"]!=false
        ||c.native_status["status"]!="committed"||c.native_status["set_id"]!=c.set_id
        ||c.native_status["manifest"]!=marker{
        return Err(error(Code::ProviderRefused,"native committed PNG evidence/independent validation differs"));
    }
    preservation(&evidence)?;
    let members=marker["members"].as_array().ok_or_else(||error(Code::ProviderRefused,"PNG member inventory missing"))?;
    if members.len()!=2{return Err(error(Code::ProviderRefused,"exact native PNG candidate/evidence members required"));}
    for (name,pin,maximum) in [("candidate.png",&c.candidate,s.maximum_file_bytes),("evidence.json",&c.evidence,1_048_576)]{
        let digest=file_blake(pin,maximum,t)?;
        if members.iter().filter(|m|m["file_name"]==name&&m["size_bytes"].as_u64()==Some(pin.byte_count)
            &&m["digest"]["algorithm"]=="blake3-256"&&m["digest"]["value"]==digest).count()!=1{
            return Err(error(Code::ProviderRefused,"native PNG member bytes differ from committed marker"));
        }
    }Ok(evidence)
}
/// Starts only the native source-preserving producer. No replacement or discard.
pub fn generate(s:&Selection,a:&GenerationApproval,e:&VerifiedEvidence,t:&dyn CancellationSignal)->Result<Candidate,Error>{
    a.validate(s,e,t)?;let root=native::path(&s.workspace)?;
    crate::project::create(&root)?;let _lock=native::lock(&root,true)?;
    write(&root.join("selection.json"),s)?;write(&root.join("generation-approval.json"),a)?;
    let result=(||{
        let c=context(s,e,None,t)?;c.contract()?;
        s.source.current(s.maximum_file_bytes,t)?;
        write(&c.directory.join("generation-started.json"),&json!({"selection_sha256":s.sha256()?,"source_mutation":false}))?;
        let mut args=c.base()?;args.extend(["candidate".into(),"png".into(),"--source".into(),native::path(&s.source.path)?.into_os_string(),
            "--oxipng".into(),native::path(&s.oxipng.path)?.into_os_string()]);
        let produced=c.invoke("produce","candidate png",&args,false)?;
        let id=text(&produced,"set_id")?;
        if !safe_id(id)||location(&produced["directory"])?!=native::path(&s.state_directory)?.join("candidates").join(id)||produced["status"]!="committed"{
            return Err(error(Code::ProviderRefused,"native PNG producer did not commit exact owned candidate set"));
        }
        let directory=native::path(&s.state_directory)?.join("candidates").join(id);
        let mut status_args=c.base()?;status_args.extend(["candidate".into(),"status".into(),"--id".into(),id.into()]);
        let status=c.invoke("candidate-status","candidate status",&status_args,false)?;
        let marker=FilePin::observe(&NativePath::from_path(&directory.join("candidate-artifact-set.json")),16_384,t)?;
        let evidence=FilePin::observe(&NativePath::from_path(&directory.join("evidence.json")),1_048_576,t)?;
        let candidate=FilePin::observe(&NativePath::from_path(&directory.join("candidate.png")),s.maximum_file_bytes,t)?;
        let source_blake3=file_blake(&s.source,s.maximum_file_bytes,t)?;
        let candidate_blake3=file_blake(&candidate,s.maximum_file_bytes,t)?;
        let reduction=s.source.byte_count.checked_sub(candidate.byte_count).filter(|n|*n>0)
            .ok_or_else(||error(Code::ProviderRefused,"PNG candidate must be strictly smaller"))?;
        let result=Candidate{schema_version:"flow.optiflow-png-candidate/v1".into(),selection_sha256:s.sha256()?,set_id:id.into(),
            directory:NativePath::from_path(&directory),marker,evidence,candidate,source_blake3,candidate_blake3,
            encoded_logical_reduction_bytes:reduction,native_status:status};
        validate_candidate(s,&result,t)?;s.source.current(s.maximum_file_bytes,t)?;
        write(&root.join("candidate.json"),&result)?;Ok(result)
    })();
    result.map_err(|mut err:Error|{err.recovery_directory=Some(s.workspace.clone());err})
}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review{
    pub schema_version:String,pub plan_sha256:String,pub row_subject_sha256:String,pub selection:Selection,
    pub candidate:Candidate,pub native_plan:FilePin,pub native_intent:Value,
}
impl Review{
    pub fn from_json_slice(raw:&[u8])->Result<Self,Error>{let r:Self=command::strict_json::decode(raw,8_388_608)?;r.validate()?;Ok(r)}
    fn validate(&self)->Result<(),Error>{
        let mut unsigned=self.clone();unsigned.plan_sha256.clear();self.selection.validate()?;
        let n=&self.native_intent;let b=&n["body"];
        if self.schema_version!="flow.optiflow-png-review/v1"||self.plan_sha256!=sha(&unsigned)?
            ||self.candidate.schema_version!="flow.optiflow-png-candidate/v1"
            ||self.candidate.selection_sha256!=self.selection.sha256()?
            ||self.candidate.candidate.byte_count==0||self.candidate.candidate.byte_count>=self.selection.source.byte_count
            ||self.candidate.encoded_logical_reduction_bytes!=self.selection.source.byte_count-self.candidate.candidate.byte_count
            ||n["schema"]!="optiflow.replacement-plan.v1"||n["fingerprint"]!=blake(b)?
            ||b["operation"]!="replace_validated_png.v1"||b["original_disposition"]!="retain_for_restore"
            ||b["qualification"]!="unqualified_source_checkpoint"
            ||location(&b["source"]["path"])?!=native::path(&self.selection.source.path)?
            ||b["source"]["blake3"]!=self.candidate.source_blake3||b["source"]["size_bytes"].as_u64()!=Some(self.selection.source.byte_count)
            ||location(&b["candidate"]["path"])?!=native::path(&self.candidate.candidate.path)?
            ||b["candidate"]["blake3"]!=self.candidate.candidate_blake3||b["candidate"]["size_bytes"].as_u64()!=Some(self.candidate.candidate.byte_count)
            ||location(&b["candidate_set"])?!=native::path(&self.candidate.directory)?
            ||location(&b["state"]["path"])?!=native::path(&self.selection.state_directory)?
            ||location(&b["retention"]["path"])?!=native::path(&self.selection.retention_directory)?
            ||b["source"]["identity"]["filesystem_id"]!=b["retention"]["identity"]["filesystem_id"]
            ||b["limits"]["maximum_file_bytes"].as_u64()!=Some(self.selection.maximum_file_bytes)
            ||b["limits"]["free_space_reserve_bytes"].as_u64()!=Some(self.selection.reserve_bytes)
            ||b["limits"]["journal_budget_bytes"]!=1_048_576
            ||b["encoded_logical_reduction_bytes"].as_u64()!=Some(self.candidate.encoded_logical_reduction_bytes){
            return Err(error(Code::InvalidInput,"native PNG review changed source/candidate/preservation/retention/limits"));
        }Ok(())
    }
    pub(crate) fn current(&self,t:&dyn CancellationSignal)->Result<Row,Error>{
        self.validate()?;let row=self.selection.current(false,t)?;
        retained_selection(&self.selection)?;
        let retained:Candidate=command::strict_json::decode(&command::read_document(
            &native::path(&self.selection.workspace)?.join("candidate.json"),4_194_304)?,4_194_304)?;
        if retained!=self.candidate{return Err(error(Code::StalePlan,"PNG review changed retained generation candidate"));}
        if self.row_subject_sha256!=release_cohort::subject(&row).map_err(|_|error(Code::InvalidInput,"PNG row subject"))?
            ||read::<Value>(&self.native_plan,4_194_304,t)?!=self.native_intent{
            return Err(error(Code::StalePlan,"native PNG review or selected row changed"));
        }
        let evidence=validate_candidate(&self.selection,&self.candidate,t)?;
        let b=&self.native_intent["body"];
        if b["marker_blake3"]!=file_blake(&self.candidate.marker,16_384,t)?
            ||b["evidence_blake3"]!=file_blake(&self.candidate.evidence,1_048_576,t)?
            ||b["evidence_policy_fingerprint"]!=evidence["effective_policy_fingerprint"]["value"]{
            return Err(error(Code::StalePlan,"native independent review did not bind exact candidate marker/evidence/policy"));
        }Ok(row)
    }
    pub(crate) fn scope(&self)->Result<(Vec<PathBuf>,Vec<Value>,Vec<String>),Error>{
        let b=&self.native_intent["body"];
        let mut paths=self.selection.protected()?;paths.push(native::path(&self.candidate.directory)?);
        let bindings=vec![b["source"].clone(),b["candidate"].clone(),b["state"].clone(),b["retention"].clone()];
        let topology=if b["source"]["identity"]["filesystem_id"]==b["candidate"]["identity"]["filesystem_id"]{"same_filesystem"}else{"cross_filesystem"};
        Ok((paths,bindings,vec![topology.into()]))
    }
}
fn retained_selection(s:&Selection)->Result<(),Error>{
    let root=native::path(&s.workspace)?;
    let actual:Selection=command::strict_json::decode(&command::read_document(&root.join("selection.json"),262_144)?,262_144)?;
    if actual!=*s{return Err(error(Code::StalePlan,"retained PNG source selection differs"));}Ok(())
}
/// Separate current native re-decode/metadata/sample validation. No mutation.
pub fn review(s:&Selection,e:&VerifiedEvidence,t:&dyn CancellationSignal)->Result<Review,Error>{
    s.current(true,t)?;let root=native::path(&s.workspace)?;let _lock=native::lock(&root,false)?;retained_selection(s)?;
    let candidate:Candidate=command::strict_json::decode(&command::read_document(&root.join("candidate.json"),4_194_304)?,4_194_304)?;
    validate_candidate(s,&candidate,t)?;
    let c=context(s,e,None,t)?;c.contract()?;
    let output=c.directory.join("native-replacement-plan.json");
    let mut args=c.base()?;args.extend(["replacement".into(),"review".into(),"--source".into(),native::path(&s.source.path)?.into_os_string(),
        "--candidate-set".into(),native::path(&candidate.directory)?.into_os_string(),"--retention".into(),native::path(&s.retention_directory)?.into_os_string(),
        "--maximum-file-bytes".into(),s.maximum_file_bytes.to_string().into(),"--reserve-bytes".into(),s.reserve_bytes.to_string().into(),"--output".into(),output.as_os_str().to_owned()]);
    let intent=c.invoke("review","replacement review",&args,false)?;
    let native_plan=FilePin::observe(&NativePath::from_path(&output),4_194_304,t)?;
    if read::<Value>(&native_plan,4_194_304,t)?!=intent{return Err(error(Code::ProviderRefused,"native PNG review saved different plan"));}
    let row=s.current(true,t)?;
    let mut result=Review{schema_version:"flow.optiflow-png-review/v1".into(),plan_sha256:String::new(),
        row_subject_sha256:release_cohort::subject(&row).map_err(|_|error(Code::InvalidInput,"PNG row subject"))?,
        selection:s.clone(),candidate,native_plan,native_intent:intent};
    result.plan_sha256=sha(&result)?;result.current(t)?;
    write(&c.directory.join("flow-review.json"),&result)?;Ok(result)
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Approval{
    pub schema_version:String,pub plan_sha256:String,pub native_approval:FilePin,pub approved_by:String,
    pub trusted_unconfined:bool,pub restorable_replacement_only:bool,pub admission:Admission,
}
fn approval_native(r:&Review,a:&Approval,e:&VerifiedEvidence,t:&dyn CancellationSignal)->Result<Value,Error>{
    r.current(t)?;let native:Value=read(&a.native_approval,16_384,t)?;
    closed(&native,&["schema","authorization_id","plan_fingerprint","approved_by","authority","approved_at"])?;
    let mut unsigned=native.clone();unsigned["authorization_id"]=json!("");
    if a.schema_version!="flow.optiflow-png-replacement-approval/v1"||a.plan_sha256!=r.plan_sha256
        ||!a.trusted_unconfined||!a.restorable_replacement_only||a.approved_by.is_empty()||a.approved_by.len()>256
        ||a.approved_by.chars().any(char::is_control)||native["schema"]!="optiflow.replacement-approval.v1"
        ||native["authorization_id"]!=blake(&unsigned)?||native["plan_fingerprint"]!=r.native_intent["fingerprint"]
        ||native["authority"]!="restorable_png_replacement_only"||native["approved_by"]!=a.approved_by
        ||a.admission!=e.admit_optiflow_png(&r.selection,Some(r),false,t)?{
        return Err(error(Code::ApprovalRequired,"separate exact restorable PNG/native/Flow authority and qualification required"));
    }
    let path=native::path(&a.native_approval.path)?;
    if r.selection.protected()?.iter().any(|p|overlap(p,&path)){
        return Err(error(Code::InvalidInput,"PNG approval overlaps mutable native scope"));
    }Ok(native)
}
pub fn approve(r:&Review,native_approval:FilePin,approved_by:String,trusted_unconfined:bool,e:&VerifiedEvidence,
    t:&dyn CancellationSignal)->Result<Approval,Error>{
    let a=Approval{schema_version:"flow.optiflow-png-replacement-approval/v1".into(),plan_sha256:r.plan_sha256.clone(),
        native_approval,approved_by,trusted_unconfined,restorable_replacement_only:true,
        admission:e.admit_optiflow_png(&r.selection,Some(r),false,t)?};approval_native(r,&a,e,t)?;Ok(a)
}
fn native_status(c:&Context<'_>,r:&Review,label:&str)->Result<Value,Error>{
    let mut args=c.base()?;args.extend(["replacement".into(),"status".into(),"--plan".into(),native::path(&r.native_plan.path)?.into_os_string()]);
    let value=c.invoke(label,"replacement status",&args,false)?;
    validate_events(r,&value)?;Ok(value)
}
fn validate_events(r:&Review,value:&Value)->Result<(),Error>{
    let events=value.as_array().ok_or_else(||error(Code::ProviderRefused,"native PNG event array required"))?;
    if events.len()>32{return Err(error(Code::ProviderRefused,"PNG event bound exceeded"));}
    let mut prior:Option<&Value>=None;
    for (index,event) in events.iter().enumerate(){
        if !matches!(event["phase"].as_str(),Some("planned"|"staged"|"retain_pending"|"retained"|"publish_pending"|
            "committed"|"restore_pending"|"restored"|"discard_pending"|"discarded"|"cleanup_pending"|"cleaned"))
            ||event["schema"]!="optiflow.replacement-event.v1"||event["plan_fingerprint"]!=r.native_intent["fingerprint"]
            ||event["sequence"].as_u64()!=Some(index as u64)||event.get("video_action").is_some_and(|v|!v.is_null())
            ||prior.is_some_and(|p|p["authorization_id"]!=event["authorization_id"]){
            return Err(error(Code::RecoveryRequired,"PNG native journal changed schema/plan/authority/order"));
        }prior=Some(event);
    }Ok(())
}
#[derive(Debug,Serialize)]
pub struct Observation{
    pub schema_version:String,pub plan_sha256:String,pub events:Value,pub observation:FilePin,
    pub source_bytes_freshly_verified:bool,pub physical_reclamation_inferred:bool,
}
fn finish(c:&Context<'_>,r:&Review,events:Value)->Result<Observation,Error>{
    validate_events(r,&events)?;write(&c.directory.join("native-events.json"),&events)?;
    let observation=FilePin::observe(&NativePath::from_path(&c.directory.join("native-events.json")),4_194_304,c.token)?;
    Ok(Observation{schema_version:"flow.optiflow-png-observation/v1".into(),plan_sha256:r.plan_sha256.clone(),events,observation,
        source_bytes_freshly_verified:false,physical_reclamation_inferred:false})
}
pub fn status(r:&Review,e:&VerifiedEvidence,t:&dyn CancellationSignal)->Result<Observation,Error>{
    r.current(t)?;let root=native::path(&r.selection.workspace)?;let _lock=native::lock(&root,false)?;retained_selection(&r.selection)?;
    let c=context(&r.selection,e,Some(r),t)?;c.contract()?;let value=native_status(&c,r,"status")?;finish(&c,r,value)
}
fn execute(r:&Review,a:&Approval,restore:bool,e:&VerifiedEvidence,t:&dyn CancellationSignal)->Result<Observation,Error>{
    let native_auth=approval_native(r,a,e,t)?;
    let root=native::path(&r.selection.workspace)?;let _lock=native::lock(&root,false)?;retained_selection(&r.selection)?;
    let latch=root.join("replacement-started.json");
    if restore{
        let marker:Value=command::strict_json::decode(&command::read_document(&latch,16_384)?,16_384)?;
        if marker["plan_sha256"]!=r.plan_sha256||marker["native_approval_sha256"]!=a.native_approval.sha256{
            return Err(error(Code::RecoveryRequired,"original exact PNG replacement marker required for restore"));
        }
    }else if fs::symlink_metadata(&latch).is_ok(){
        return Err(error(Code::RecoveryRequired,"previous PNG apply start is retained; inspect native journal, never replay"));
    }
    let c=context(&r.selection,e,Some(r),t)?;c.contract()?;
    let before=native_status(&c,r,"before")?;
    if restore{
        let last=before.as_array().and_then(|v|v.last()).ok_or_else(||error(Code::RecoveryRequired,"committed PNG journal absent"))?;
        if last["phase"]!="committed"||last["authorization_id"]!=native_auth["authorization_id"]{
            return Err(error(Code::RecoveryRequired,"only exact committed retained PNG may restore; ambiguous/disposed work needs inspection"));
        }
    }else{
        if !before.as_array().is_some_and(Vec::is_empty){return Err(error(Code::RecoveryRequired,"PNG replacement has prior/uncertain events; never replay"));}
        r.selection.source.current(r.selection.maximum_file_bytes,t)?;
    }
    write(&c.directory.join("native-plan.json"),&r.native_intent)?;write(&c.directory.join("native-approval.json"),&native_auth)?;
    if !restore{write(&latch,&json!({"schema_version":"flow.optiflow-png-replacement-start/v1",
        "plan_sha256":r.plan_sha256,"native_approval_sha256":a.native_approval.sha256}))?;}
    write(&c.directory.join("mutation-started.json"),&json!({"schema_version":"flow.optiflow-png-mutation-attempt/v1",
        "plan_sha256":r.plan_sha256,"native_approval_sha256":a.native_approval.sha256,"operation":if restore{"restore"}else{"apply"}}))?;
    let operation=if restore{"restore"}else{"apply"};
    let mut args=c.base()?;args.extend(["replacement".into(),operation.into(),"--plan".into(),c.directory.join("native-plan.json").into_os_string(),
        "--approval".into(),c.directory.join("native-approval.json").into_os_string()]);
    let result=c.invoke("mutation",&format!("replacement {operation}"),&args,true)?;
    let after=native_status(&c,r,"after")?;
    let last=after.as_array().and_then(|v|v.last()).ok_or_else(||error(Code::RecoveryRequired,"native PNG mutation journal empty"))?;
    if last["authorization_id"]!=native_auth["authorization_id"]||last["phase"]!=if restore{"restored"}else{"committed"}
        ||restore&&result["status"]!="restored"||!restore&&result!=*last{
        return Err(error(Code::RecoveryRequired,"native PNG result/journal did not accept exact requested transition"));
    }finish(&c,r,after)
}
pub fn apply(r:&Review,a:&Approval,e:&VerifiedEvidence,t:&dyn CancellationSignal)->Result<Observation,Error>{execute(r,a,false,e,t)}
pub fn restore(r:&Review,a:&Approval,e:&VerifiedEvidence,t:&dyn CancellationSignal)->Result<Observation,Error>{execute(r,a,true,e,t)}

pub mod finalization;
#[cfg(test)]
mod tests;

/// Read/hash-only selection preview. No provider, dependency or mutation starts.
pub fn preview(s:&Selection,t:&dyn CancellationSignal)->Result<Value,Error>{
    let row=s.current(true,t)?;
    Ok(json!({"schema_version":"flow.optiflow-png-preview/v1","selection_sha256":s.sha256()?,
        "source":s.source,"oxipng":s.oxipng,"row":row,"provider_invoked":false,
        "native_qualified":false,"source_mutated":false,"replacement_approval_created":false,
        "next_action":"separately approve source-preserving generation; independent native review and exact restorable approval precede any replacement"}))
}

#[cfg(test)]
pub(crate) use tests::fixture as png_review_fixture;
