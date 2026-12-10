//! An exact preparation receipt and separate ordinary-native media approval.
//! No new workflow runner or provider algorithm is introduced.
use super::*;
pub const PLAN_SCHEMA:&str="flow.upscale-plan/v1";
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub schema_version:String,pub plan_sha256:String,
    pub preparation:native::managed::Pin,pub native:native::Plan,
}
impl Plan {
    pub fn from_json_slice(raw:&[u8])->Result<Self,Error>{
        if raw.len()>16_777_216{return Err(error(Code::InvalidInput,"upscale plan bound"));}
        let value:Self=serde_json::from_slice(raw).map_err(|_|error(Code::InvalidInput,"closed upscale plan required"))?;
        value.validate()?;Ok(value)
    }
    pub fn validate(&self)->Result<(),Error>{
        self.native.validate()?;let mut unsigned=self.clone();unsigned.plan_sha256.clear();
        if self.schema_version!=PLAN_SCHEMA||hash(&unsigned)?!=self.plan_sha256
            ||!release_cohort::is_digest(&self.preparation.receipt_sha256)
            ||self.native.row.tool!=Tool::Aniflow||self.native.row.profile!="music-video-source-v1"
            ||native::path(&self.native.configuration.path)?!=native::path(&self.preparation.directory)?.join("native/configuration.json") {
            return Err(error(Code::StalePlan,"upscale plan/preparation subject differs"));
        }
        Ok(())
    }
    pub fn require_current(&self,token:&dyn CancellationSignal)->Result<(),Error>{
        self.validate()?;let prepared=native::managed::status(&self.preparation,token)?;
        if prepared.selection!=self.native.request||prepared.configuration!=self.native.configuration
            ||self.native.sources!=vec![prepared.source] {
            return Err(error(Code::StalePlan,"upscale plan does not select this current frozen preparation"));
        }
        self.native.require_current(token)
    }
}
pub fn plan(preparation:&native::managed::Pin,token:&dyn CancellationSignal)->Result<Plan,Error>{
    let native=native::managed::bind(preparation,token)?;
    let mut value=Plan{schema_version:PLAN_SCHEMA.into(),plan_sha256:String::new(),preparation:preparation.clone(),native};
    value.plan_sha256=hash(&value)?;value.require_current(token)?;Ok(value)
}
pub fn save_document<T:Serialize>(plan:&Plan,output:&Path,value:&T)->Result<(),Error>{
    plan.validate()?;let output=command::absolute(output)?;let preparation=native::path(&plan.preparation.directory)?;
    if overlap(&output,&preparation){return Err(error(Code::InvalidInput,"upscale plan/approval output overlaps preparation"));}
    native::save_document(&plan.native,&output,value)
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Approval {pub schema_version:String,pub plan_sha256:String,pub native_approval:native::Approval}
impl Approval {
    fn validate(&self,plan:&Plan)->Result<(),Error>{
        plan.validate()?;
        let expected=native::approve(&plan.native,self.native_approval.approved_by.clone(),
            self.native_approval.trusted_unconfined,self.native_approval.unqualified_candidate)?;
        if self.schema_version!="flow.upscale-approval/v1"||self.plan_sha256!=plan.plan_sha256||self.native_approval!=expected{
            return Err(error(Code::ApprovalRequired,"separate exact upscale/media approval required"));
        }Ok(())
    }
}
pub fn approve(plan:&Plan,approved_by:String,trusted_unconfined:bool,unqualified_candidate:bool)->Result<Approval,Error>{
    plan.validate()?;let value=Approval{schema_version:"flow.upscale-approval/v1".into(),plan_sha256:plan.plan_sha256.clone(),
        native_approval:native::approve(&plan.native,approved_by,trusted_unconfined,unqualified_candidate)?};
    value.validate(plan)?;Ok(value)
}
#[derive(Debug,Serialize)]
pub struct Completion {
    pub schema_version:String,pub plan_sha256:String,pub preparation:native::managed::Pin,
    pub native:native::Receipt,pub current_preparation_observed:bool,pub release_qualified:bool,
}
pub fn run(plan:&Plan,approval:&Approval,token:&dyn CancellationSignal)->Result<Completion,Error>{
    approval.validate(plan)?;plan.require_current(token)?;
    let receipt=native::run(&plan.native,&approval.native_approval,token)?;
    plan.require_current(token)?;
    Ok(Completion{schema_version:"flow.upscale-completion/v1".into(),plan_sha256:plan.plan_sha256.clone(),preparation:plan.preparation.clone(),
        native:receipt,current_preparation_observed:true,release_qualified:false})
}
fn retained(plan:&Plan)->Result<std::path::PathBuf,Error>{
    let root=native::path(&plan.native.request.run_directory)?;
    let old=native::Plan::from_json_slice(&command::read_document(&root.join("operation-plan.json"),16_777_216)?)?;
    if old!=plan.native{return Err(error(Code::StalePlan,"retained native operation is not this exact upscale plan"));}
    Ok(root)
}
#[derive(Debug,Serialize)]
pub struct Status {
    pub schema_version:String,pub plan_sha256:String,pub preparation:native::managed::Pin,
    pub native:native::Status,pub current_preparation_observed:bool,pub release_qualified:bool,
}
pub fn status(plan:&Plan,token:&dyn CancellationSignal)->Result<Status,Error>{
    plan.require_current(token)?;let root=retained(plan)?;let native=native::status(&root,token)?;
    plan.require_current(token)?;
    Ok(Status{schema_version:"flow.upscale-status/v1".into(),plan_sha256:plan.plan_sha256.clone(),preparation:plan.preparation.clone(),
        native,current_preparation_observed:true,release_qualified:false})
}
/// Explicit native locator only. Completed work is reobserved by the existing owner.
pub fn resume(plan:&Plan,native_run:&Path,token:&dyn CancellationSignal)->Result<Completion,Error>{
    plan.require_current(token)?;let root=retained(plan)?;
    let receipt=native::resume(&root,native_run,token)?;plan.require_current(token)?;
    Ok(Completion{schema_version:"flow.upscale-completion/v1".into(),plan_sha256:plan.plan_sha256.clone(),preparation:plan.preparation.clone(),
        native:receipt,current_preparation_observed:true,release_qualified:false})
}
