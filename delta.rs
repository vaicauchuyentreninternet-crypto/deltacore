use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{env, error::Error, fs, io::{self, Write}, path::{Path, PathBuf}, process};

type AnyResult<T> = Result<T, Box<dyn Error>>;
const LIMIT: usize = 65_536;
const SCHEMA: u32 = 1;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Pack {
    schema: u32,
    name: String,
    parent: Option<String>,
    mode: Mode,
    principle: String,
    when: String,
    unless: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Mode { TextMatch, Ownership }

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Signal {
    trigger: Trigger,
    user_owns_value: bool,
    legacy_typing: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Trigger { Background, ExplicitReset }

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Decision { KeepUserState, NoRecommendation }

fn decide(pack: &Pack, signal: &Signal) -> Decision {
    let keep = matches!(signal.trigger, Trigger::Background) && match pack.mode {
        Mode::TextMatch => signal.legacy_typing,
        Mode::Ownership => signal.user_owns_value,
    };
    if keep { Decision::KeepUserState } else { Decision::NoRecommendation }
}

fn hash(bytes: &[u8]) -> String { format!("{:x}", Sha256::digest(bytes)) }
fn valid_hash(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn parse(bytes: &[u8]) -> AnyResult<Pack> {
    if bytes.len() > LIMIT { return Err("pack exceeds size limit".into()); }
    let p: Pack = serde_json::from_slice(bytes)?;
    if p.schema != SCHEMA { return Err("unsupported pack schema".into()); }
    if p.parent.as_deref().is_some_and(|p| !valid_hash(p)) { return Err("invalid parent digest".into()); }
    for field in [&p.name, &p.principle, &p.when, &p.unless] {
        if field.trim().is_empty() || field.len() > 4_000 { return Err("empty or oversized pack field".into()); }
    }
    Ok(p)
}
fn read_limited(path: &Path) -> AnyResult<Vec<u8>> {
    use io::Read;
    let mut data = Vec::new();
    fs::File::open(path)?.take((LIMIT + 1) as u64).read_to_end(&mut data)?;
    if data.len() > LIMIT { return Err("input exceeds size limit".into()); }
    Ok(data)
}
fn write_atomic(path: &Path, bytes: &[u8]) -> AnyResult<()> {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let tmp = path.with_extension(format!("tmp.{}.{nonce}", process::id()));
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
    let result = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::rename(&tmp, path));
    if result.is_err() { let _ = fs::remove_file(&tmp); }
    result?;
    Ok(())
}
fn load(store: &Path, id: &str) -> AnyResult<(Pack, Vec<u8>)> {
    if !valid_hash(id) { return Err("expected a lowercase SHA-256 digest".into()); }
    let bytes = read_limited(&store.join("packs").join(id))?;
    if hash(&bytes) != id { return Err("stored pack digest mismatch".into()); }
    Ok((parse(&bytes)?, bytes))
}
fn install(store: &Path, bytes: &[u8], expected: &str) -> AnyResult<String> {
    parse(bytes)?;
    let id = hash(bytes);
    if id != expected { return Err("pack digest mismatch".into()); }
    // Parent is lineage metadata, not a runtime dependency.
    let folder = store.join("packs");
    fs::create_dir_all(&folder)?;
    write_atomic(&folder.join(&id), bytes)?;
    Ok(id)
}
fn activate(store: &Path, id: &str) -> AnyResult<()> {
    load(store, id)?;
    write_atomic(&store.join("active"), id.as_bytes())
}
fn active_id(store: &Path) -> AnyResult<String> {
    Ok(String::from_utf8(read_limited(&store.join("active"))?)?)
}
fn print_json<T: Serialize>(value: &T) -> AnyResult<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

const OLD: &[u8] = include_bytes!("pack-v1.json");
const NEW: &[u8] = include_bytes!("pack-v2.json");
const FORM: &str = r#"{"trigger":"background","user_owns_value":true,"legacy_typing":false}"#;
const SYNC: &str = r#"{"trigger":"background","user_owns_value":true,"legacy_typing":false}"#;
const NO_OWNERSHIP: &str = r#"{"trigger":"background","user_owns_value":false,"legacy_typing":true}"#;
const RESET: &str = r#"{"trigger":"explicit_reset","user_owns_value":true,"legacy_typing":true}"#;

fn demo(store: &Path) -> AnyResult<()> {
    if store.join("active").exists() { return Err("demo needs a separate store with no active pack".into()); }
    let v1 = install(store, OLD, &hash(OLD))?;
    activate(store, &v1)?;
    let (old, _) = load(store, &active_id(store)?)?;
    let v2 = install(store, NEW, &hash(NEW))?;
    activate(store, &v2)?;
    let (new, _) = load(store, &active_id(store)?)?;
    print_json(&serde_json::json!({
        "mode": "deterministic synthetic demo; no model",
        "old_digest": v1, "active_digest": v2,
        "form_before_typing_old": decide(&old, &serde_json::from_str(FORM)?),
        "form_before_typing_new": decide(&new, &serde_json::from_str(FORM)?),
        "order_sync_new": decide(&new, &serde_json::from_str(SYNC)?),
        "explicit_reset_new": decide(&new, &serde_json::from_str(RESET)?),
        "unowned_background_new": decide(&new, &serde_json::from_str(NO_OWNERSHIP)?)
    }))
}

fn run(args: &[String]) -> AnyResult<()> {
    let mut args = args;
    let mut store = PathBuf::from(".deltacore");
    if let [option, path, rest @ ..] = args {
        if option == "--store" { store = PathBuf::from(path); args = rest; }
    }
    match args {
        [cmd, path] if cmd == "digest" => println!("{}", hash(&read_limited(Path::new(path))?)),
        [cmd, path, expected] if cmd == "import" => println!("{}", install(&store, &read_limited(Path::new(path))?, expected)?),
        [cmd, id] if cmd == "activate" => activate(&store, id)?,
        [cmd] if cmd == "active" => {
            let id = active_id(&store)?;
            let (pack, _) = load(&store, &id)?;
            print_json(&serde_json::json!({"digest":id,"pack":pack}))?;
        }
        [cmd, target] if cmd == "export" => {
            let (_, bytes) = load(&store, &active_id(&store)?)?;
            let mut file = fs::OpenOptions::new().write(true).create_new(true).open(target)?;
            file.write_all(&bytes)?;
        }
        [cmd, signal] if cmd == "decide" => {
            let id = active_id(&store)?;
            let (pack, _) = load(&store, &id)?;
            let signal = serde_json::from_slice(&read_limited(Path::new(signal))?)?;
            print_json(&serde_json::json!({"digest":id,"decision":decide(&pack,&signal)}))?;
        }
        [cmd] if cmd == "demo" => demo(&store)?,
        _ => return Err("usage: deltacore [--store DIR] <digest FILE | import FILE SHA256 | activate SHA256 | active | export FILE | decide SIGNAL_FILE | demo>".into()),
    }
    Ok(())
}
fn main() {
    if let Err(err) = run(&env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("deltacore: {err}");
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(id: &str) -> PathBuf {
        let path = env::temp_dir().join(format!("deltacore-test-{}-{id}",process::id()));
        fs::create_dir(&path).unwrap();
        path
    }

    #[test]
    fn new_snapshot_transfers_and_respects_negative_control() {
        let old = parse(OLD).unwrap();
        let new = parse(NEW).unwrap();
        let signal = serde_json::from_str(FORM).unwrap();
        assert_eq!(decide(&old, &signal), Decision::NoRecommendation);
        assert_eq!(decide(&new,&signal), Decision::KeepUserState);
        assert_eq!(decide(&new,&serde_json::from_str(SYNC).unwrap()), Decision::KeepUserState);
        assert_eq!(decide(&new,&serde_json::from_str(RESET).unwrap()), Decision::NoRecommendation);
        assert_eq!(decide(&new,&serde_json::from_str(NO_OWNERSHIP).unwrap()), Decision::NoRecommendation);
    }

    #[test]
    fn version_switch_never_stacks_old_behavior() {
        let dir = fixture("switch");
        let a = install(&dir,OLD,&hash(OLD)).unwrap();
        activate(&dir,&a).unwrap();
        let b = install(&dir,NEW,&hash(NEW)).unwrap();
        assert_eq!(active_id(&dir).unwrap(),a);
        activate(&dir,&b).unwrap();
        assert_eq!(active_id(&dir).unwrap(),b);
        assert_eq!(load(&dir,&b).unwrap().0.mode,Mode::Ownership);
        activate(&dir,&a).unwrap();
        assert_eq!(load(&dir,&active_id(&dir).unwrap()).unwrap().0.mode,Mode::TextMatch);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn bad_digest_is_rejected_and_child_import_is_standalone() {
        let dir = fixture("invalid");
        assert!(install(&dir,OLD,&"0".repeat(64)).is_err());
        assert!(install(&dir,NEW,&hash(NEW)).is_ok());
        assert!(!dir.join("active").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn corrupt_pack_cannot_be_activated() {
        let dir = fixture("corrupt");
        let a=install(&dir,OLD,&hash(OLD)).unwrap();
        fs::write(dir.join("packs").join(&a), b"corrupted").unwrap();
        assert!(activate(&dir,&a).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unknown_fields_are_rejected() {
        let mut pack: serde_json::Value = serde_json::from_slice(OLD).unwrap();
        pack["command"] = serde_json::json!("anything");
        assert!(parse(&serde_json::to_vec(&pack).unwrap()).is_err());
    }
}
