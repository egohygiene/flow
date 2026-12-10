//! Reject ambiguous JSON object keys before typed decoding or Value normalization.
//! Existing byte limits and serde_json's recursion bound remain in force.
use super::*;
use serde::de::{DeserializeOwned,MapAccess,SeqAccess,Visitor};
use serde_json::{Map,Number,Value};
use std::fmt;
struct Unique(Value);
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D:serde::Deserializer<'de>>(deserializer:D)->Result<Self,D::Error>{
        struct UniqueVisitor;
        impl<'de> Visitor<'de> for UniqueVisitor {
            type Value=Unique;
            fn expecting(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str("bounded JSON with unique object keys")}
            fn visit_bool<E:serde::de::Error>(self,v:bool)->Result<Unique,E>{Ok(Unique(Value::Bool(v)))}
            fn visit_i64<E:serde::de::Error>(self,v:i64)->Result<Unique,E>{Ok(Unique(Value::Number(v.into())))}
            fn visit_u64<E:serde::de::Error>(self,v:u64)->Result<Unique,E>{Ok(Unique(Value::Number(v.into())))}
            fn visit_f64<E:serde::de::Error>(self,v:f64)->Result<Unique,E>{
                Number::from_f64(v).map(|n|Unique(Value::Number(n))).ok_or_else(||E::custom("nonfinite number"))
            }
            fn visit_str<E:serde::de::Error>(self,v:&str)->Result<Unique,E>{Ok(Unique(Value::String(v.into())))}
            fn visit_string<E:serde::de::Error>(self,v:String)->Result<Unique,E>{Ok(Unique(Value::String(v)))}
            fn visit_unit<E:serde::de::Error>(self)->Result<Unique,E>{Ok(Unique(Value::Null))}
            fn visit_none<E:serde::de::Error>(self)->Result<Unique,E>{Ok(Unique(Value::Null))}
            fn visit_seq<A:SeqAccess<'de>>(self,mut access:A)->Result<Unique,A::Error>{
                let mut values=vec![];while let Some(value)=access.next_element::<Unique>()?{values.push(value.0);}
                Ok(Unique(Value::Array(values)))
            }
            fn visit_map<A:MapAccess<'de>>(self,mut access:A)->Result<Unique,A::Error>{
                let mut values=Map::new();
                while let Some(key)=access.next_key::<String>()? {
                    if values.contains_key(&key){return Err(serde::de::Error::custom("duplicate JSON object key"));}
                    values.insert(key,access.next_value::<Unique>()?.0);
                }
                Ok(Unique(Value::Object(values)))
            }
        }
        deserializer.deserialize_any(UniqueVisitor)
    }
}
pub(crate) fn decode<T:DeserializeOwned>(raw:&[u8],maximum:usize)->Result<T,Error>{
    if raw.is_empty()||raw.len()>maximum||maximum>16_777_216{return Err(error(Code::InvalidInput,"bounded unambiguous JSON required"));}
    let value:Unique=serde_json::from_slice(raw).map_err(|_|error(Code::InvalidInput,"JSON must have unique keys, finite values and bounded nesting"))?;
    serde_json::from_value(value.0).map_err(|_|error(Code::InvalidInput,"closed typed JSON contract required"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn duplicate_nested_and_unicode_equivalent_keys_are_rejected(){
        for raw in [br#"{"settings":{"model":"a","model":"b"}}"#.as_slice(),
            br#"{"model":"a","\u006dodel":"b"}"#.as_slice()] {
            assert!(decode::<Value>(raw,1024).is_err());
        }
    }
    #[test]fn signed_unsigned_null_and_nested_values_are_preserved(){
        let value:Value=decode(br#"{"signed":-1,"unsigned":18446744073709551615,"optional":null,"nested":[true,1.25]}"#,1024).unwrap();
        assert_eq!(value["signed"],-1);assert_eq!(value["unsigned"].as_u64(),Some(u64::MAX));
        assert!(value["optional"].is_null());assert_eq!(value["nested"][1],1.25);
    }
}
