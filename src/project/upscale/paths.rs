//! Pure path selection, then explicit freezing into the project; no implicit config loading.
use super::*;
use std::{collections::BTreeMap,path::PathBuf};
#[derive(Debug,Clone,Default)]
pub struct Settings {
    pub workspace:Option<PathBuf>,pub managed_cache_directory:Option<PathBuf>,
    pub config_directory:Option<PathBuf>,pub state_directory:Option<PathBuf>,
}
#[derive(Debug,Clone,Serialize)]
pub struct Choice {pub path:NativePath,pub selected_from:String}
#[derive(Debug,Clone,Serialize)]
pub struct Resolution {
    pub schema_version:String,pub project_directory:NativePath,pub project_id:String,
    pub workspace:Choice,pub managed_cache_directory:Choice,pub config_directory:Choice,pub state_directory:Choice,
    pub directories_created:bool,pub configuration_loaded:bool,
}
const KEYS:[&str;8]=["FLOW_WORKSPACE","FLOW_MANAGED_CACHE_DIRECTORY","FLOW_CONFIG_DIRECTORY","FLOW_STATE_DIRECTORY",
    "XDG_CACHE_HOME","XDG_CONFIG_HOME","XDG_STATE_HOME","HOME"];
/// Only the explicit path-resolution command reads this environment. Native runs do not.
pub fn environment()->BTreeMap<String,PathBuf>{
    KEYS.into_iter().filter_map(|key|std::env::var_os(key).map(|value|(key.into(),PathBuf::from(value)))).collect()
}
fn checked(value:PathBuf,origin:&str)->Result<Choice,Error>{
    native::path(&NativePath::from_path(&value))?;
    if value.as_os_str().is_empty(){return Err(error(Code::InvalidInput,"explicit path setting cannot be empty"));}
    Ok(Choice{path:NativePath::from_path(&value),selected_from:origin.into()})
}
fn select(explicit:&Option<PathBuf>,env:&BTreeMap<String,PathBuf>,key:&str,fallback:impl FnOnce()->Result<Choice,Error>)->Result<Choice,Error>{
    if let Some(value)=explicit{return checked(value.clone(),"explicit");}
    if let Some(value)=env.get(key){return checked(value.clone(),key);}
    fallback()
}
fn xdg(env:&BTreeMap<String,PathBuf>,key:&str,home_suffix:&str,tool:&str)->Result<Choice,Error>{
    if let Some(root)=env.get(key){
        checked(root.clone(),key)?;return checked(root.join(tool),key);
    }
    let home=env.get("HOME").ok_or_else(||error(Code::InvalidInput,"absolute HOME or an explicit/XDG path is required"))?;
    checked(home.clone(),"HOME")?;checked(home.join(home_suffix).join(tool),"HOME fallback")
}
pub fn resolve(project_directory:&Path,project_id:&str,settings:&Settings,env:&BTreeMap<String,PathBuf>)->Result<Resolution,Error>{
    identifier(project_id)?;native::path(&NativePath::from_path(project_directory))?;
    let workspace=select(&settings.workspace,env,"FLOW_WORKSPACE",||checked(project_directory.join(".cache/flow").join(project_id),"project .cache/flow"))?;
    let managed_cache_directory=select(&settings.managed_cache_directory,env,"FLOW_MANAGED_CACHE_DIRECTORY",||xdg(env,"XDG_CACHE_HOME",".cache","aniflow"))?;
    let config_directory=select(&settings.config_directory,env,"FLOW_CONFIG_DIRECTORY",||xdg(env,"XDG_CONFIG_HOME",".config","flow"))?;
    let state_directory=select(&settings.state_directory,env,"FLOW_STATE_DIRECTORY",||xdg(env,"XDG_STATE_HOME",".local/state","flow"))?;
    for other in [&managed_cache_directory,&config_directory,&state_directory] {
        if overlap(&native::path(&workspace.path)?,&native::path(&other.path)?){
            return Err(error(Code::InvalidInput,"project run workspace must be separate from managed cache/config/state"));
        }
    }
    Ok(Resolution{schema_version:"flow.upscale-path-resolution/v1".into(),project_directory:NativePath::from_path(project_directory),
        project_id:project_id.into(),workspace,managed_cache_directory,config_directory,state_directory,directories_created:false,configuration_loaded:false})
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn explicit_then_flow_then_xdg_then_home_and_project_cache(){
        let env=BTreeMap::from([("HOME".into(),PathBuf::from("/home/person")),("XDG_CACHE_HOME".into(),PathBuf::from("/xdg/cache")),
            ("FLOW_MANAGED_CACHE_DIRECTORY".into(),PathBuf::from("/selected/cache"))]);
        let resolved=resolve(Path::new("/repo"),"passionate",&Settings::default(),&env).unwrap();
        assert_eq!(native::path(&resolved.workspace.path).unwrap(),Path::new("/repo/.cache/flow/passionate"));
        assert_eq!(native::path(&resolved.managed_cache_directory.path).unwrap(),Path::new("/selected/cache"));
        let explicit=Settings{managed_cache_directory:Some("/explicit/cache".into()),..Settings::default()};
        assert_eq!(native::path(&resolve(Path::new("/repo"),"passionate",&explicit,&env).unwrap().managed_cache_directory.path).unwrap(),Path::new("/explicit/cache"));
        assert!(!resolved.directories_created);assert!(!resolved.configuration_loaded);
    }
    #[test]fn relative_or_empty_selected_environment_is_an_error_not_fallback(){
        let mut env=BTreeMap::from([("HOME".into(),PathBuf::from("/home/person")),("XDG_CACHE_HOME".into(),PathBuf::from("relative"))]);
        assert!(resolve(Path::new("/repo"),"passionate",&Settings::default(),&env).is_err());
        env.insert("XDG_CACHE_HOME".into(),PathBuf::new());
        assert!(resolve(Path::new("/repo"),"passionate",&Settings::default(),&env).is_err());
    }
    #[test]fn all_explicit_paths_need_no_home_and_cannot_hide_cache_inside_run(){
        let mut settings=Settings{workspace:Some("/repo/run".into()),managed_cache_directory:Some("/cache".into()),
            config_directory:Some("/config".into()),state_directory:Some("/state".into())};
        assert!(resolve(Path::new("/repo"),"passionate",&settings,&BTreeMap::new()).is_ok());
        settings.managed_cache_directory=Some("/repo/run/cache".into());
        assert!(resolve(Path::new("/repo"),"passionate",&settings,&BTreeMap::new()).is_err());
    }
}
