//! Closed transport and protected locators for the explicit native spatial selector.
//! No model/runtime admission, file lookup, package acquisition or execution.
use super::*;
fn invalid(message:&str)->Error{error(Code::InvalidInput,message)}
fn record<'a>(value:&'a Value,allowed:&[&str],required:&[&str])->Result<&'a serde_json::Map<String,Value>,Error>{
    let fields=value.as_object().ok_or_else(||invalid("spatial selection needs object records"))?;
    if fields.keys().any(|key|!allowed.contains(&key.as_str()))||required.iter().any(|key|!fields.contains_key(*key)){
        return Err(invalid("spatial selection has missing or unknown transport fields"));
    }Ok(fields)
}
fn text(value:&Value,maximum:usize)->Result<(),Error>{
    if !value.as_str().is_some_and(|s|!s.is_empty()&&s.len()<=maximum&&!s.chars().any(char::is_control)){
        return Err(invalid("bounded spatial selection string required"));
    }Ok(())
}
fn digest(value:&Value)->Result<(),Error>{
    if !value.as_str().is_some_and(release_cohort::is_digest){return Err(invalid("exact spatial SHA-256 pin required"));}Ok(())
}
pub(crate) fn is_cpu(settings:&Value)->bool{
    settings["spatial_backend"]["backend"]=="cpu_realesrgan"
}
/// Return every selected external locator for the existing overlap guards.
/// Complete semantic ranges, exact model/scale/Python/layout and current bytes
/// stay with the selected Aniflow provider. Nothing is defaulted or rewritten.
fn spatial_paths(settings:&Value)->Result<Vec<PathBuf>,Error>{
    let Some(backend)=settings.get("spatial_backend").filter(|v|!v.is_null())else{return Ok(vec![]);};
    let fields=backend.as_object().ok_or_else(||invalid("spatial_backend must be an object or null"))?;
    match fields.get("backend").and_then(Value::as_str){
        Some("upscayl_vulkan")=>{
            record(backend,&["backend"],&["backend"])?;Ok(vec![])
        },
        Some("cpu_realesrgan")=>{
            record(backend,&["backend","selection","tile_size"],&["backend","selection"])?;
            if backend.get("tile_size").is_some_and(|v|!v.as_u64().is_some_and(|n|n>0&&n<=u64::from(u32::MAX))){
                return Err(invalid("spatial tile_size must be an unsigned integer; complete bounds are native-owned"));
            }
            let selection=&backend["selection"];
            let fields=selection.as_object().ok_or_else(||invalid("CPU selection must be an object"))?;
            match fields.get("source").and_then(Value::as_str){
                Some("local")=>{
                    let keys=["source","python","runtime","model","weights","weights_sha256"];
                    record(selection,&keys,&keys)?;
                    text(&selection["model"],200)?;digest(&selection["weights_sha256"])?;
                    let pin=&selection["python"];let pin_keys=["executable","version","sha256"];
                    record(pin,&pin_keys,&pin_keys)?;text(&pin["version"],256)?;digest(&pin["sha256"])?;
                    let runtime=&selection["runtime"];
                    let keys=["root","sha256","byte_count","file_count","site_packages"];
                    record(runtime,&keys,&keys)?;digest(&runtime["sha256"])?;text(&runtime["site_packages"],4096)?;
                    if ["byte_count","file_count"].iter().any(|k|!runtime[*k].is_u64()){
                        return Err(invalid("CPU prefix counts must be unsigned integers"));
                    }
                    Ok(vec![absolute_string(&pin["executable"])?,absolute_string(&runtime["root"])?,
                        absolute_string(&selection["weights"])?])
                },
                Some("managed")=>{
                    let keys=["source","catalog","catalog_sha256","package_id","package_sha256","model"];
                    record(selection,&keys,&keys)?;
                    digest(&selection["catalog_sha256"])?;digest(&selection["package_sha256"])?;
                    text(&selection["package_id"],180)?;text(&selection["model"],200)?;
                    Ok(vec![absolute_string(&selection["catalog"])?])
                },
                _=>Err(invalid("CPU source must select explicit local pins or a pinned managed catalog")),
            }
        },
        _=>Err(invalid("unknown explicit spatial backend; no fallback selected")),
    }
}

/// Finite structural transport only. RIFE host/device/model admission stays native.
fn temporal_paths(settings:&Value)->Result<Vec<PathBuf>,Error>{
    let Some(value)=settings.get("interpolation").filter(|v|!v.is_null())else{return Ok(vec![]);};
    record(value,&["schema","tools","host","device_id","preset"],&["schema","tools","host"])?;
    if value["schema"]!="aniflow.managed-rife/v1"{return Err(invalid("explicit managed RIFE family required"));}
    let host=&value["host"];
    let keys=["operating_system","architecture","total_memory_mib","available_memory_mib"];
    record(host,&keys,&keys)?;
    for field in ["operating_system","architecture"]{text(&host[field],128)?;}
    if ["total_memory_mib","available_memory_mib"].iter().any(|field|!host[*field].is_u64()){
        return Err(invalid("explicit RIFE memory declarations must be unsigned integers"));
    }
    if value.get("device_id").is_some_and(|v|!v.as_i64().is_some_and(|id|i32::try_from(id).is_ok())){
        return Err(invalid("RIFE device declaration must fit an integer; complete bounds are native-owned"));
    }
    if let Some(preset)=value.get("preset"){text(preset,128)?;}
    let tools=&value["tools"];
    record(tools,&["cache_directory","offline","no_download","upscayl","rife"],&["cache_directory"])?;
    let mut paths=vec![absolute_string(&tools["cache_directory"])?];
    for field in ["offline","no_download"]{
        if tools.get(field).is_some_and(|v|!v.is_boolean()){return Err(invalid("RIFE transport policy must be boolean"));}
    }
    for role in ["upscayl","rife"]{
        if let Some(selected)=tools.get(role){
            record(selected,&["executable","model_directory","model_param","model_weights","version","model"],&[])?;
            for field in ["executable","model_directory","model_param","model_weights"]{
                if let Some(path)=selected.get(field).filter(|v|!v.is_null()){paths.push(absolute_string(path)?);}
            }
            for field in ["version","model"]{
                if let Some(text_value)=selected.get(field).filter(|v|!v.is_null()){text(text_value,128)?;}
            }
        }
    }
    Ok(paths)
}
pub(crate) fn protected(settings:&Value)->Result<Vec<PathBuf>,Error>{
    let mut paths=spatial_paths(settings)?;paths.extend(temporal_paths(settings)?);Ok(paths)
}

#[cfg(test)]
mod tests{
    use super::*;
    fn local()->Value{json!({"spatial_backend":{"backend":"cpu_realesrgan","selection":{"source":"local",
        "python":{"executable":"/selected CPU/bin/python3","version":"3.11.9","sha256":"a".repeat(64)},
        "runtime":{"root":"/selected CPU","sha256":"b".repeat(64),"byte_count":123,"file_count":4,
            "site_packages":"lib/python3.11/site-packages"},"model":"realesrgan_x2plus",
        "weights":"/models/曲.pth","weights_sha256":"c".repeat(64)}}})}
    #[test]fn explicit_transport_preserves_unicode_pins_and_every_protected_locator(){
        let selected=local();let before=serde_json::to_vec(&selected).unwrap();assert!(is_cpu(&selected));
        assert_eq!(protected(&selected).unwrap(),vec![PathBuf::from("/selected CPU/bin/python3"),
            PathBuf::from("/selected CPU"),PathBuf::from("/models/曲.pth")]);
        assert_eq!(before,serde_json::to_vec(&selected).unwrap());
        // Intentionally missing files: pure authoring must not observe or launch them.
    }
    #[test]fn managed_catalog_is_protected_and_legacy_does_not_select_cpu(){
        let settings=json!({"spatial_backend":{"backend":"cpu_realesrgan","selection":{"source":"managed",
            "catalog":"/catalogs/cpu.json","catalog_sha256":"a".repeat(64),"package_id":"selected-package",
            "package_sha256":"b".repeat(64),"model":"realesrgan_x4plus_anime6b"}}});
        assert_eq!(protected(&settings).unwrap(),vec![PathBuf::from("/catalogs/cpu.json")]);
        for legacy in [json!({}),json!({"spatial_backend":null}),json!({"spatial_backend":{"backend":"upscayl_vulkan"}})]{
            assert!(!is_cpu(&legacy));assert!(protected(&legacy).unwrap().is_empty());
        }
    }
    #[test]fn unknown_fields_aliases_relative_paths_and_nonstring_models_are_refused(){
        let mut v=local();v["spatial_backend"]["selection"]["model"]=json!({"realesrgan_x2plus":null});assert!(protected(&v).is_err());
        let mut v=local();v["spatial_backend"]["selection"]["python"]=json!(["/python","3.11.9","a".repeat(64)]);assert!(protected(&v).is_err());
        let mut v=local();v["spatial_backend"]["fallback"]=json!(true);assert!(protected(&v).is_err());
        let mut v=local();v["spatial_backend"]["selection"]["weights"]=json!("relative.pth");assert!(protected(&v).is_err());
        let mut v=local();v["spatial_backend"]["backend"]=json!("automatic");assert!(protected(&v).is_err());
        let mut v=local();v["spatial_backend"]["selection"]["runtime"]["sha256"]=json!("wrong");assert!(protected(&v).is_err());
    }
    #[test]fn interpolation_is_explicit_closed_and_protected_without_any_file_observation(){
        let mut v=local();v["interpolation"]=json!({"schema":"aniflow.managed-rife/v1",
            "tools":{"cache_directory":"/temporal-cache","rife":{"executable":"/temporal/rife","model_param":"/temporal/model.param",
                "model_weights":"/temporal/model.bin"}},"host":{"operating_system":"macos","architecture":"arm64",
                "total_memory_mib":16384,"available_memory_mib":8192},"device_id":-1});
        let paths=protected(&v).unwrap();assert_eq!(paths.len(),7);assert!(paths.contains(&PathBuf::from("/temporal/model.bin")));
        let before=serde_json::to_vec(&v).unwrap();protected(&v).unwrap();assert_eq!(before,serde_json::to_vec(&v).unwrap());
        for field in ["cache_directory"]{let mut changed=v.clone();changed["interpolation"]["tools"][field]=Value::Null;assert!(protected(&changed).is_err());}
        let mut changed=v.clone();changed["interpolation"]["host"]["memory"]="invented".into();assert!(protected(&changed).is_err());
        let mut changed=v.clone();changed["interpolation"]["tools"]["rife"]["model_weights"]="relative.bin".into();assert!(protected(&changed).is_err());
        let mut changed=v;changed["interpolation"]["fallback"]=true.into();assert!(protected(&changed).is_err());
    }

}
