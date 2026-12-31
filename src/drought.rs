
// Simplified standardized drought indices from caller-supplied monthly series.
// Concept reference: international MIT SPI/SPEI/SGI/SSFI packages; no code copied.
// Simplified z-score, NOT gamma/log-logistic official SPI/SPEI.
use axum::{http::StatusCode, response::{IntoResponse, Json}};
use serde::Deserialize;
#[derive(Deserialize)]
pub struct DroughtInput{pub kind:String,pub monthly_values:Vec<f64>,#[serde(default="def_window")]pub window_months:usize}
fn def_window()->usize{3}
pub fn compute(i:&DroughtInput)->Result<serde_json::Value,String>{
 let kind=i.kind.to_ascii_uppercase();
 if !["SPI","SPEI","SGI","SSFI"].contains(&kind.as_str()){return Err("cannot_judge: kind must be SPI/SPEI/SGI/SSFI".into())}
 let w=i.window_months;let v=&i.monthly_values;
 if w==0||v.len()<w+12||v.iter().any(|x|!x.is_finite()){return Err("cannot_judge: need window+12 finite monthly values".into())}
 if kind!="SPEI"&&v.iter().any(|x|*x<0.0){return Err("cannot_judge: negative value for this index".into())}
 let rolled:Vec<f64>=v.windows(w).map(|s|if kind=="SGI"{s.iter().sum::<f64>()/w as f64}else{s.iter().sum()}).collect();
 let mean=rolled.iter().sum::<f64>()/rolled.len() as f64;
 let sd=(rolled.iter().map(|x|(x-mean).powi(2)).sum::<f64>()/(rolled.len()-1) as f64).sqrt();
 if sd<=0.0||!sd.is_finite(){return Err("cannot_judge: zero variance".into())}
 let z=(rolled[rolled.len()-1]-mean)/sd;
 let class=if z<=-2.0{"extremely_dry"}else if z<=-1.5{"severely_dry"}else if z<=-1.0{"moderately_dry"}else if z<1.0{"near_normal"}else{"wet"};
 Ok(serde_json::json!({"kind":kind,"window_months":w,"index_simplified":z,"classification":class,"n_months":v.len(),"evidence":"caller_supplied_model","note_zh":"簡化標準化異常，非官方SPI/SPEI分布擬合、非官方旱災警戒；SPEI輸入應為降雨減潛勢蒸發散","note_en":"Simplified standardized anomaly, not official distribution-fitted SPI/SPEI or drought warning; SPEI input should be precipitation minus PET"}))}
pub async fn api_drought(Json(i):Json<DroughtInput>)->impl IntoResponse{match compute(&i){Ok(v)=>Json(v).into_response(),Err(e)=>(StatusCode::UNPROCESSABLE_ENTITY,Json(serde_json::json!({"status":"cannot_judge","error":e}))).into_response()}}
#[cfg(test)]mod tests{use super::*;#[test]fn dry(){let mut v=vec![100.0;24];v.extend([10.0,10.0,10.0]);let o=compute(&DroughtInput{kind:"SPI".into(),monthly_values:v,window_months:3}).unwrap();assert!(o["index_simplified"].as_f64().unwrap()< -1.0);}#[test]fn short(){assert!(compute(&DroughtInput{kind:"SPI".into(),monthly_values:vec![1.0;5],window_months:3}).is_err());}}
