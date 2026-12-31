//! EPA SWMM interchange (hh-spec-v4): export `.inp` from real section
//! rows and structurally validate `.inp` before an external engine run.
//! No SWMM engine is bundled; simulation results are cannot_judge until
//! run externally (EPA SWMM / PySWMM / swmm_api) and read back.
//! Missing station/invert/ground/shape/Manning n -> cannot_judge errors,
//! never fabricated defaults. Creator: HHHuang. License: MIT.
use serde_json::{json, Value};

fn num(r: &Value, k: &str) -> Option<f64> { r.get(k).and_then(|v| v.as_f64()).filter(|v| v.is_finite()) }
fn sid(r: &Value, i: usize) -> String {
    let s = r.get("sectionId").and_then(|v| v.as_str()).unwrap_or("").trim();
    let clean: String = s.chars().filter(|c| c.is_ascii_alphanumeric() || *c=='-' || *c=='_').collect();
    if clean.is_empty() { format!("S{}", i + 1) } else { clean }
}

/// Build SWMM .inp text. Err(list) = cannot_judge reasons (missing data).
pub fn export_inp(rows: &[Value]) -> Result<String, Vec<String>> {
    if rows.is_empty() { return Err(vec!["rows empty: cannot_judge".into()]); }
    let mut errs = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        let id = sid(r, i);
        for k in ["station", "B", "n", "invert", "groundElev"] {
            if num(r, k).is_none() { errs.push(format!("{id}: missing/invalid {k}")); }
        }
        match r.get("shape").and_then(|v| v.as_str()) {
            Some("rect") | Some("trap") => { if num(r, "H").is_none() { errs.push(format!("{id}: missing/invalid H")); } }
            Some("circle") => {}
            _ => errs.push(format!("{id}: shape must be rect/circle/trap")),
        }
        if let (Some(inv), Some(g)) = (num(r, "invert"), num(r, "groundElev")) {
            if g <= inv { errs.push(format!("{id}: groundElev must exceed invert")); }
        }
    }
    if !errs.is_empty() { return Err(errs); }
    let mut out = String::new();
    out.push_str("[TITLE]\nStorm sewer sections exported by storm-sewer-analyzer (HHHuang, MIT)\n");
    out.push_str(";; Coordinates not in source rows: [COORDINATES] omitted, cannot_judge; add surveyed coordinates before GIS use.\n");
    out.push_str(";; No rainfall/runoff model included: DWF baseline = design Q only. Results cannot_judge until external SWMM run.\n\n");
    out.push_str("[OPTIONS]\nFLOW_UNITS CMS\nINFILTRATION HORTON\nFLOW_ROUTING DYNWAVE\nSTART_DATE 01/01/2026\nSTART_TIME 00:00:00\nEND_DATE 01/01/2026\nEND_TIME 06:00:00\nREPORT_STEP 00:05:00\nWET_STEP 00:01:00\nDRY_STEP 01:00:00\nROUTING_STEP 0:00:05\n\n");
    // Nodes: one junction per row; last node of each chain is an outfall.
    // A chain breaks when station does not increase (new branch/reset).
    let is_last = |i: usize| i + 1 == rows.len()
        || num(&rows[i + 1], "station").unwrap() <= num(&rows[i], "station").unwrap();
    out.push_str("[JUNCTIONS]\n;;Name Elevation MaxDepth InitDepth SurDepth Aponded\n");
    for (i, r) in rows.iter().enumerate() {
        if !is_last(i) {
            out.push_str(&format!("J{} {:.3} {:.3} 0 0 0\n", sid(r, i), num(r,"invert").unwrap(),
                num(r,"groundElev").unwrap() - num(r,"invert").unwrap()));
        }
    }
    out.push_str("\n[OUTFALLS]\n;;Name Elevation Type StageData Gated RouteTo\n");
    for (i, r) in rows.iter().enumerate() {
        if is_last(i) { out.push_str(&format!("J{} {:.3} FREE  NO\n", sid(r, i), num(r,"invert").unwrap())); }
    }
    out.push_str("\n[CONDUITS]\n;;Name FromNode ToNode Length Roughness InOffset OutOffset InitFlow MaxFlow\n");
    for i in 0..rows.len().saturating_sub(1) {
        if is_last(i) { continue; }
        let len = num(&rows[i+1],"station").unwrap() - num(&rows[i],"station").unwrap();
        let q = num(&rows[i], "Q").unwrap_or(0.0);
        out.push_str(&format!("C{} J{} J{} {:.3} {:.4} 0 0 {:.4} 0\n",
            sid(&rows[i], i), sid(&rows[i], i), sid(&rows[i+1], i+1), len, num(&rows[i],"n").unwrap(), q));
    }
    out.push_str("\n[XSECTIONS]\n;;Link Shape Geom1 Geom2 Geom3 Geom4 Barrels\n");
    for i in 0..rows.len().saturating_sub(1) {
        if is_last(i) { continue; }
        let r = &rows[i];
        let (b, h) = (num(r,"B").unwrap(), num(r,"H").unwrap_or_else(|| num(r,"B").unwrap()));
        let line = match r["shape"].as_str().unwrap() {
            "circle" => format!("C{} CIRCULAR {:.3} 0 0 0 1\n", sid(r,i), b),
            "trap" => { let z = num(r,"z").unwrap_or(0.0);
                        format!("C{} TRAPEZOIDAL {:.3} {:.3} {:.3} {:.3} 1\n", sid(r,i), h, b, z, z) }
            _ => format!("C{} RECT_CLOSED {:.3} {:.3} 0 0 1\n", sid(r,i), h, b),
        };
        out.push_str(&line);
    }
    out.push_str("\n[DWF]\n;;Node Constituent Baseline Patterns\n");
    for (i, r) in rows.iter().enumerate() {
        if let Some(q) = num(r, "Q") {
            if q > 0.0 && !is_last(i) { out.push_str(&format!("J{} FLOW {:.4}\n", sid(r,i), q)); }
        }
    }
    out.push_str("\n[REPORT]\nINPUT NO\nCONTROLS NO\nSUBCATCHMENTS NONE\nNODES ALL\nLINKS ALL\n");
    Ok(out)
}

/// Structural validation of .inp text (not a simulation).
pub fn validate_inp(text: &str) -> Value {
    use std::collections::HashSet;
    let mut section = String::new();
    let (mut junctions, mut outfalls, mut conduits, mut xsections): (std::collections::HashSet<String>, std::collections::HashSet<String>, Vec<(String,String,String)>, std::collections::HashSet<String>) =
        (HashSet::new(), HashSet::new(), Vec::new(), HashSet::new());
    let mut sections = HashSet::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with(';') { continue; }
        if t.starts_with('[') && t.ends_with(']') {
            section = t[1..t.len()-1].to_uppercase(); sections.insert(section.clone()); continue;
        }
        let f: Vec<&str> = t.split_whitespace().collect();
        match section.as_str() {
            "JUNCTIONS" => { junctions.insert(f[0].to_string()); }
            "OUTFALLS" => { outfalls.insert(f[0].to_string()); }
            "CONDUITS" if f.len() >= 3 => conduits.push((f[0].into(), f[1].into(), f[2].into())),
            "XSECTIONS" => { xsections.insert(f[0].to_string()); }
            _ => {}
        }
    }
    let nodes: HashSet<&String> = junctions.iter().chain(outfalls.iter()).collect();
    let mut errors = Vec::new();
    for req in ["OPTIONS", "JUNCTIONS", "OUTFALLS", "CONDUITS", "XSECTIONS"] {
        if !sections.contains(req) { errors.push(format!("missing [{req}] section")); }
    }
    if outfalls.is_empty() { errors.push("no outfall node".into()); }
    for (name, from, to) in &conduits {
        if !nodes.contains(from) { errors.push(format!("conduit {name}: unknown FromNode {from}")); }
        if !nodes.contains(to) { errors.push(format!("conduit {name}: unknown ToNode {to}")); }
        if !xsections.contains(name) { errors.push(format!("conduit {name}: missing [XSECTIONS] entry")); }
    }
    json!({"schema":"tw-swmm-validate/1","valid":errors.is_empty(),"errors":errors,
        "counts":{"junctions":junctions.len(),"outfalls":outfalls.len(),
                  "conduits":conduits.len(),"xsections":xsections.len()},
        "note":"structural check only; simulation results cannot_judge until external EPA SWMM/PySWMM run",
        "note_zh":"僅結構檢查；模擬結果須外部 EPA SWMM/PySWMM 執行後才可判讀，之前 cannot_judge"})
}

/// Inline SVG longitudinal profile (invert / ground / design water level
/// when WL present). Low-cost visual, no CDN. Err = cannot_judge reasons.
pub fn profile_svg(rows: &[Value]) -> Result<String, Vec<String>> {
    if rows.len() < 2 { return Err(vec!["need >=2 rows: cannot_judge".into()]); }
    let mut pts = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        match (num(r,"station"), num(r,"invert"), num(r,"groundElev")) {
            (Some(s), Some(inv), Some(g)) => pts.push((s, inv, g, num(r,"WL"))),
            _ => return Err(vec![format!("{}: missing station/invert/groundElev", sid(r,i))]),
        }
    }
    let (w, h, pad) = (900.0, 320.0, 40.0);
    let (smin, smax) = (pts.iter().map(|p|p.0).fold(f64::INFINITY,f64::min),
                        pts.iter().map(|p|p.0).fold(f64::NEG_INFINITY,f64::max));
    let (emin, emax) = (pts.iter().map(|p|p.1).fold(f64::INFINITY,f64::min) - 0.5,
                        pts.iter().map(|p|p.2).fold(f64::NEG_INFINITY,f64::max) + 0.5);
    if smax <= smin || emax <= emin { return Err(vec!["degenerate station/elevation range: cannot_judge".into()]); }
    let x = |s:f64| pad + (s-smin)/(smax-smin)*(w-2.0*pad);
    let y = |e:f64| h-pad - (e-emin)/(emax-emin)*(h-2.0*pad);
    let line = |f:&dyn Fn(&(f64,f64,f64,Option<f64>))->Option<f64>| -> String {
        pts.iter().filter_map(|p| f(p).map(|e| format!("{:.1},{:.1}", x(p.0), y(e)))).collect::<Vec<_>>().join(" ")
    };
    Ok(format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" role="img" aria-label="longitudinal profile">
<rect width="{w}" height="{h}" fill="#0d1117"/>
<polyline points="{}" fill="none" stroke="#9aa7b4" stroke-width="2"/>
<polyline points="{}" fill="none" stroke="#58a6ff" stroke-width="2"/>
<polyline points="{}" fill="none" stroke="#3fb950" stroke-width="2"/>
<text x="{pad}" y="24" fill="#e6edf3" font-size="14">Longitudinal profile / 縱剖面 (grey=ground, blue=invert, green=WL if present)</text>
<text x="{pad}" y="{}" fill="#9aa7b4" font-size="12">station {:.0}-{:.0} m, elev {:.2}-{:.2} m; source rows only, no fabricated values</text>
</svg>"##, line(&|p|Some(p.2)), line(&|p|Some(p.1)), line(&|p|p.3), h-12.0, smin, smax, emin, emax))
}

pub fn info() -> Value {
    json!({"schema":"tw-swmm-interop/1","spec":"hh-spec-v4",
      "export":"POST /api/swmm/export {rows:[{sectionId,station,shape(rect|circle|trap),B,H,z,n,Q,invert,groundElev}]} -> text/plain .inp; missing required fields -> 422 cannot_judge",
      "validate":"POST /api/swmm/validate (text/plain .inp) -> structural check JSON",
      "profile":"POST /api/analysis/profile.svg {rows:[...]} -> inline SVG longitudinal profile",
      "mapping":{"rect":"RECT_CLOSED Geom1=H Geom2=B","circle":"CIRCULAR Geom1=B(diameter)",
                 "trap":"TRAPEZOIDAL Geom1=H Geom2=B Geom3=Geom4=z","Q":"[DWF] FLOW baseline + conduit InitFlow"},
      "limits_zh":"未內建 SWMM 引擎；無座標不產生 [COORDINATES]；無降雨逕流模式；模擬結果外部執行前 cannot_judge，不代表安全/合格",
      "limits_en":"No SWMM engine bundled; no [COORDINATES] without surveyed coords; no rainfall-runoff model; results cannot_judge until external run, never safe/compliant",
      "reference_mit":["MarkusPic/swmm_api","agentic-swmm-workflow","PySWMM (external)"],
      "creator":"HHHuang","license":"MIT"})
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rows() -> Vec<Value> { vec![
        json!({"sectionId":"MD-01","station":0,"shape":"rect","B":1.5,"H":1.8,"n":0.014,"Q":1.12,"invert":20.5,"groundElev":23.3}),
        json!({"sectionId":"MD-02","station":60,"shape":"rect","B":1.5,"H":1.8,"n":0.014,"Q":1.12,"invert":20.29,"groundElev":23.09}),
        json!({"sectionId":"MD-03","station":90,"shape":"circle","B":0.9,"n":0.013,"Q":0.38,"invert":20.18,"groundElev":23.18}),
    ]}
    #[test] fn export_and_validate_roundtrip() {
        let inp = export_inp(&rows()).unwrap();
        assert!(inp.contains("[CONDUITS]") && inp.contains("RECT_CLOSED") && inp.contains("[OUTFALLS]"));
        let v = validate_inp(&inp);
        assert_eq!(v["valid"], true, "{v}");
        assert_eq!(v["counts"]["conduits"], 2);
    }
    #[test] fn missing_data_is_cannot_judge() {
        let bad = vec![json!({"sectionId":"X-01","station":0,"shape":"rect","B":1.0})];
        assert!(export_inp(&bad).is_err());
    }
    #[test] fn profile_svg_ok() { assert!(profile_svg(&rows()).unwrap().contains("<svg")); }
}
