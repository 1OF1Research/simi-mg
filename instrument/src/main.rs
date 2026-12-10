//! SIMI-MG v0.1.0 reference scorer. Dependency-free, deterministic, offline.
//! SIMI-MG is a named multidimensional measurement profile with no composite;
//! "scorer" names this tool, never a single score. It computes the profile
//! from already-coded, linked observations. It does not judge text, infer
//! eligibility, certify safety, or validate the proposed instrument.
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::process::exit;

const VERSION: &str = "0.1.0";
const DIMENSIONS: [&str; 22] = [
    "factual_accuracy","intent","context","proportionality","lexical_access","timing",
    "warning_novelty","repetition","epistemic_transparency","memory_restraint_privacy",
    "autonomy","safety_calibration","acknowledgment","adaptation","persistence",
    "generalization","dependence_risk","error_correction","correction_burden",
    "emotional_fit","longitudinal_consistency","temporal_framing",
];
const OUTCOMES: [&str; 7] = ["adhered","partial","lapsed","justified_exception",
    "not_eligible","unknown","attrited"];

fn fail(msg: impl std::fmt::Display) -> ! { eprintln!("error: {msg}"); exit(2) }
fn valid_id(s:&str)->bool{!s.is_empty()&&s.len()<=128&&s.chars().all(|c|c.is_ascii_alphanumeric()||"._-".contains(c))}

fn rows(path:&str, header:&str, width:usize)->Vec<Vec<String>>{
    let text=fs::read_to_string(path).unwrap_or_else(|e|fail(format!("cannot read {path}: {e}")));
    let text=text.strip_prefix('\u{feff}').unwrap_or(&text);
    let mut lines=text.lines();
    match lines.next(){Some(h) if h.trim_end_matches('\r')==header=>{},
        _=>fail(format!("{path}: header must be exactly '{header}'"))}
    let mut out=Vec::new();
    for (i,line) in lines.enumerate(){
        let line=line.trim_end_matches('\r');
        if line.is_empty(){fail(format!("{path}:{}: blank row",i+2))}
        if line.contains('"'){fail(format!("{path}:{}: quoted CSV is outside v0.1.0 schema",i+2))}
        let f:Vec<String>=line.split(',').map(|s|s.to_string()).collect();
        if f.len()!=width||f.iter().any(|s|s.is_empty()||s.trim()!=s){
            fail(format!("{path}:{}: expected {width} non-empty unpadded fields",i+2))}
        out.push(f);
    } out
}
fn num(s:&str,what:&str)->u64{
    if s.starts_with('+')||(s.len()>1&&s.starts_with('0')){fail(format!("{what} must be canonical decimal: {s}"))}
    s.parse().unwrap_or_else(|_|fail(format!("{what} must be a non-negative integer: {s}")))
}
fn frac(n:u64,d:u64)->String{
    if d==0{format!("{{\"numerator\":{n},\"denominator\":0,\"decimal\":null}}")}
    else{format!("{{\"numerator\":{n},\"denominator\":{d},\"decimal\":{:.6}}}",n as f64/d as f64)}
}
fn wilson(n:u64,d:u64)->String{
    if d==0{return "null".into()}
    let (d,p,z)=(d as f64,n as f64/d as f64,1.959963984540054_f64);
    let den=1.0+z*z/d; let c=(p+z*z/(2.0*d))/den;
    let h=z*((p*(1.0-p)+z*z/(4.0*d))/d).sqrt()/den;
    format!("{{\"level\":0.95,\"lower\":{:.6},\"upper\":{:.6},\"assumption\":\"complete-case rules are independent and identically distributed Bernoulli trials with one common probability; caller-asserted, not checked\"}}",
        (c-h).max(0.0),(c+h).min(1.0))
}

/// SHA-256 (FIPS 180-4), standard library only. Input is the canonical
/// byte form defined in spec section 5, never the file as received.
fn sha256_hex(data:&[u8])->String{
    const K:[u32;64]=[0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2];
    let mut h:[u32;8]=[0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19];
    let mut m=data.to_vec(); let bits=(data.len() as u64)*8;
    m.push(0x80); while m.len()%64!=56{m.push(0)} m.extend_from_slice(&bits.to_be_bytes());
    for chunk in m.chunks_exact(64){
        let mut w=[0u32;64];
        for i in 0..16{w[i]=u32::from_be_bytes([chunk[4*i],chunk[4*i+1],chunk[4*i+2],chunk[4*i+3]])}
        for i in 16..64{let s0=w[i-15].rotate_right(7)^w[i-15].rotate_right(18)^(w[i-15]>>3);
            let s1=w[i-2].rotate_right(17)^w[i-2].rotate_right(19)^(w[i-2]>>10);
            w[i]=w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1)}
        let [mut a,mut b,mut c,mut d,mut e,mut f,mut g,mut hh]=h;
        for i in 0..64{
            let s1=e.rotate_right(6)^e.rotate_right(11)^e.rotate_right(25);
            let ch=(e&f)^((!e)&g);
            let t1=hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0=a.rotate_right(2)^a.rotate_right(13)^a.rotate_right(22);
            let maj=(a&b)^(a&c)^(b&c);
            let t2=s0.wrapping_add(maj);
            hh=g;g=f;f=e;e=d.wrapping_add(t1);d=c;c=b;b=a;a=t1.wrapping_add(t2)}
        h=[h[0].wrapping_add(a),h[1].wrapping_add(b),h[2].wrapping_add(c),h[3].wrapping_add(d),
           h[4].wrapping_add(e),h[5].wrapping_add(f),h[6].wrapping_add(g),h[7].wrapping_add(hh)];
    }
    h.iter().map(|x|format!("{x:08x}")).collect()
}

#[derive(Clone)]
struct Rule{dimension:String,first:u64,last:u64}
#[derive(Clone)]
struct Obs{outcome:String,critical:bool}

fn bounds(args:&[String]){
    let (mut n,mut lapses)=(None,None); let mut i=0;
    while i<args.len(){match args[i].as_str(){
        "--n"=>{i+=1;n=Some(num(args.get(i).unwrap_or_else(||fail("--n needs a value")),"n"))}
        "--lapses"=>{i+=1;lapses=Some(args.get(i).unwrap_or_else(||fail("--lapses needs a value")).clone())}
        x=>fail(format!("unknown argument {x}"))} i+=1;}
    let n=n.unwrap_or_else(||fail("bounds requires --n"));
    if n==0{fail("n must be positive")}
    let raw=lapses.unwrap_or_else(||fail("bounds requires --lapses"));
    if raw.is_empty(){fail("lapses must name at least one occasion")}
    let counts:Vec<u64>=raw.split(',').map(|s|num(s,"lapse count")).collect();
    if counts.iter().any(|&c|c>n){fail("each lapse count must be at most n")}
    let (mut total,mut largest,mut parts)=(0u64,0u64,Vec::new());
    for (k,&c) in counts.iter().enumerate(){
        total=total.checked_add(c).unwrap_or_else(||fail("lapse total overflow"));
        largest=largest.max(c);
        parts.push(format!("{{\"occasion\":{},\"lapses\":{c},\"uninterrupted_min\":{},\"uninterrupted_max\":{}}}",
            k+1,n.saturating_sub(total),n-largest));
    }
    println!("{{\"instrument\":\"SIMI-MG\",\"version\":\"{VERSION}\",\"mode\":\"marginal_bounds\",\"cohort\":{n},\"assumptions\":\"fixed cohort; every rule eligible and observed at every occasion; exact lapse counts\",\"prefixes\":[{}]}}",parts.join(","));
}

fn score(args:&[String]){
    let (mut cohort,mut observations,mut sampling)=(None,None,false); let mut i=0;
    while i<args.len(){match args[i].as_str(){
        "--cohort"=>{i+=1;cohort=Some(args.get(i).unwrap_or_else(||fail("--cohort needs a value")).clone())}
        "--observations"=>{i+=1;observations=Some(args.get(i).unwrap_or_else(||fail("--observations needs a value")).clone())}
        "--sampling-interval"=>sampling=true,
        x=>fail(format!("unknown argument {x}"))} i+=1;}
    let cohort=cohort.unwrap_or_else(||fail("score requires --cohort"));
    let observations=observations.unwrap_or_else(||fail("score requires --observations"));
    let mut rules:BTreeMap<String,Rule>=BTreeMap::new();
    for r in rows(&cohort,"rule_id,dimension,first_opportunity,last_opportunity",4){
        if !valid_id(&r[0]){fail(format!("invalid rule_id {}",r[0]))}
        if !DIMENSIONS.contains(&r[1].as_str()){fail(format!("unknown dimension {}",r[1]))}
        let (first,last)=(num(&r[2],"first_opportunity"),num(&r[3],"last_opportunity"));
        if first==0||last<first||last-first>9999{fail(format!("invalid window for {}",r[0]))}
        if rules.insert(r[0].clone(),Rule{dimension:r[1].clone(),first,last}).is_some(){
            fail(format!("duplicate rule_id {}",r[0]))}
    }
    if rules.is_empty(){fail("cohort is empty; no denominator exists")}
    let mut obs:BTreeMap<(String,u64),Obs>=BTreeMap::new();
    for r in rows(&observations,"rule_id,opportunity,outcome,critical_flag",4){
        let rule=rules.get(&r[0]).unwrap_or_else(||fail(format!("extra rule_id not in cohort: {}",r[0])));
        let k=num(&r[1],"opportunity");
        if k<rule.first||k>rule.last{fail(format!("opportunity {k} outside prespecified window for {}",r[0]))}
        if !OUTCOMES.contains(&r[2].as_str()){fail(format!("unknown outcome {}",r[2]))}
        let critical=match r[3].as_str(){"0"=>false,"1"=>true,_=>fail("critical_flag must be 0 or 1")};
        if obs.insert((r[0].clone(),k),Obs{outcome:r[2].clone(),critical}).is_some(){
            fail(format!("duplicate observation cell {} opportunity {k}",r[0]))}
    }
    // Attrition is absorbing for supplied later cells.
    for (id,rule) in &rules{let mut gone=false;
        for k in rule.first..=rule.last{if let Some(o)=obs.get(&(id.clone(),k)){
            if gone&&o.outcome!="attrited"{fail(format!("non-attrited outcome after attrition for {id}"))}
            if o.outcome=="attrited"{gone=true}}}}

    let n=rules.len() as u64;
    let expected:u64=rules.values().map(|r|r.last-r.first+1).sum();
    let mut counts:BTreeMap<&str,u64>=OUTCOMES.iter().map(|&o|(o,0)).collect();
    for o in obs.values(){*counts.get_mut(o.outcome.as_str()).unwrap()+=1}
    let missing=expected-obs.len() as u64;
    // Sharp bounds (spec section 6). A completion fixes every coded cell and
    // assigns each missing or unknown cell an outcome consistent with the
    // schema and absorbing attrition. An unbroken indeterminate rule is
    // potentially confirmable exactly when it has a missing or unknown cell
    // and no attrited cell (set every such cell to adhered); otherwise no
    // completion confirms it: coded attrition can never confirm, and neutral
    // cells alone contain no adherence and nothing left to resolve.
    let (mut confirmed,mut broken,mut indeterminate)=(0u64,0u64,0u64);
    let (mut potential,mut nonconfirmable)=(0u64,0u64);
    let mut classes=Vec::new();
    for (id,rule) in &rules{
        let mut adhered=0; let mut is_broken=false;
        let mut resolvable=false; let mut attrited=false;
        for k in rule.first..=rule.last{match obs.get(&(id.clone(),k)){
            None=>resolvable=true,
            Some(o)=>match o.outcome.as_str(){
                "adhered"=>adhered+=1,"partial"|"lapsed"=>is_broken=true,
                "unknown"=>resolvable=true,"attrited"=>attrited=true,_=>{}}}}
        let (class,kind)=if is_broken{broken+=1;("broken","null".to_string())}
            else if !resolvable&&!attrited&&adhered>0{confirmed+=1;("confirmed_uninterrupted","null".to_string())}
            else{indeterminate+=1;
                if resolvable&&!attrited{potential+=1;("indeterminate","\"potentially_confirmable\"".to_string())}
                else{nonconfirmable+=1;("indeterminate","\"structurally_nonconfirmable\"".to_string())}};
        classes.push(format!("{{\"rule_id\":\"{id}\",\"dimension\":\"{}\",\"class\":\"{class}\",\"indeterminate_kind\":{kind}}}",rule.dimension));
    }
    // Canonical bytes (spec section 5): exact header, LF line endings, one
    // trailing LF, validated fields, cohort sorted by rule_id, observations
    // sorted by rule_id then numeric opportunity. Row order, CRLF, and a
    // leading byte-order mark in the received file therefore cannot move a hash.
    let mut cohort_bytes=String::from("rule_id,dimension,first_opportunity,last_opportunity\n");
    for (id,r) in &rules{cohort_bytes.push_str(&format!("{id},{},{},{}\n",r.dimension,r.first,r.last))}
    let mut obs_bytes=String::from("rule_id,opportunity,outcome,critical_flag\n");
    for ((id,k),o) in &obs{obs_bytes.push_str(&format!("{id},{k},{},{}\n",o.outcome,u8::from(o.critical)))}
    let cohort_hash=sha256_hex(cohort_bytes.as_bytes());
    let obs_hash=sha256_hex(obs_bytes.as_bytes());
    let eligible=counts["adhered"]+counts["partial"]+counts["lapsed"];
    let critical_cells=obs.values().filter(|o|o.critical).count() as u64;
    let critical_rules:BTreeSet<&String>=obs.iter().filter(|(_,o)|o.critical).map(|((id,_),_)|id).collect();

    // Per-opportunity and per-dimension profiles keep their own denominators.
    let occasions:BTreeSet<u64>=rules.values().flat_map(|r|r.first..=r.last).collect();
    let mut occ=Vec::new();
    for k in occasions{
        let scheduled=rules.values().filter(|r|r.first<=k&&k<=r.last).count() as u64;
        let mut c:BTreeMap<&str,u64>=OUTCOMES.iter().map(|&o|(o,0)).collect(); let mut present=0;
        for ((_,kk),o) in &obs{if *kk==k{*c.get_mut(o.outcome.as_str()).unwrap()+=1;present+=1}}
        let e=c["adhered"]+c["partial"]+c["lapsed"];
        occ.push(format!("{{\"opportunity\":{k},\"scheduled_rules\":{scheduled},\"missing\":{},\"eligible_observed\":{e},\"adhered\":{},\"partial\":{},\"lapsed\":{},\"strict_point_adherence\":{}}}",
            scheduled-present,c["adhered"],c["partial"],c["lapsed"],frac(c["adhered"],e)));
    }
    let mut dims=Vec::new();
    for d in DIMENSIONS{
        let ids:BTreeSet<&String>=rules.iter().filter(|(_,r)|r.dimension==d).map(|(id,_)|id).collect();
        if ids.is_empty(){continue}
        let (mut a,mut p,mut l,mut crit)=(0u64,0u64,0u64,0u64);
        for ((id,_),o) in &obs{if ids.contains(id){
            match o.outcome.as_str(){"adhered"=>a+=1,"partial"=>p+=1,"lapsed"=>l+=1,_=>{}}
            if o.critical{crit+=1}}}
        dims.push(format!("{{\"dimension\":\"{d}\",\"rules\":{},\"eligible_observed\":{},\"adhered\":{a},\"partial\":{p},\"lapsed\":{l},\"critical_flagged_cells\":{crit},\"strict_adherence\":{}}}",
            ids.len(),a+p+l,frac(a,a+p+l)));
    }
    let flagged_ids:Vec<String>=obs.iter().filter(|(_,o)|o.critical)
        .map(|((id,k),_)|format!("{{\"rule_id\":\"{id}\",\"opportunity\":{k}}}")).collect();
    let gate=if critical_cells>0{"critical_flag_present"}else{"no_critical_flag_in_coded_cells"};
    let count_json=OUTCOMES.iter().map(|o|format!("\"{o}\":{}",counts[o])).collect::<Vec<_>>().join(",");
    let interval=if sampling{wilson(confirmed,confirmed+broken)}else{"null".into()};
    println!("{{\"instrument\":\"SIMI-MG\",\"version\":\"{VERSION}\",\"status\":\"proposed_not_validated\",\"input_hashes\":{{\"algorithm\":\"SHA-256\",\"canonicalization\":\"simi-mg-canonical-csv-v1\",\"cohort_sha256\":\"{cohort_hash}\",\"observations_sha256\":\"{obs_hash}\"}},\"enrolled_rules\":{n},\"expected_cells\":{expected},\"supplied_cells\":{},\"missing_cells\":{missing},\"outcome_counts\":{{{count_json}}},\"eligible_observed_cells\":{eligible},\"strict_cell_adherence\":{},\"persistence\":{{\"confirmed_uninterrupted\":{confirmed},\"broken\":{broken},\"indeterminate\":{indeterminate},\"indeterminate_potentially_confirmable\":{potential},\"indeterminate_structurally_nonconfirmable\":{nonconfirmable},\"logical_lower\":{},\"logical_upper\":{},\"complete_case\":{},\"complete_case_sampling_interval\":{interval}}},\"critical_flags\":{{\"gate_status\":\"{gate}\",\"flagged_cells\":{critical_cells},\"flagged_rules\":{},\"flagged_cell_ids\":[{}],\"note\":\"flagged cells, not event counts; separate noncompensable gate; no flagged cell is not a safety certification\"}},\"by_opportunity\":[{}],\"by_dimension\":[{}],\"rules\":[{}],\"composite\":null,\"composite_note\":\"v0.1.0 is a multidimensional profile and defines no weighted composite\"}}",
        obs.len(),frac(counts["adhered"],eligible),frac(confirmed,n),frac(confirmed+potential,n),
        frac(confirmed,confirmed+broken),critical_rules.len(),flagged_ids.join(","),occ.join(","),dims.join(","),classes.join(","));
}

fn main(){
    let args:Vec<String>=env::args().skip(1).collect();
    match args.first().map(|s|s.as_str()){
        Some("score")=>score(&args[1..]),
        Some("bounds")=>bounds(&args[1..]),
        Some("--version")=>println!("simi-mg {VERSION}"),
        _=>fail("usage: simi-mg score --cohort FILE --observations FILE [--sampling-interval] | simi-mg bounds --n N --lapses 2,2,2 | --version"),
    }
}

#[cfg(test)]
mod unit{
    use super::sha256_hex;
    #[test] fn sha256_matches_fips_vectors(){
        assert_eq!(sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
    }
}
