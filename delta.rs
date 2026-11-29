use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{env, error::Error, fs, io::{self, Write}, path::{Path, PathBuf}, process};

type AnyResult<T> = Result<T, Box<dyn Error>>;
const LIMIT: usize = 65_536;
const SCHEMA: u32 = 2;
const POLICY_LIMIT: usize = 2_400;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Pack {
    schema: u32,
    name: String,
    parent: Option<String>,
    policy: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyPack {
    schema: u32,
    name: String,
    parent: Option<String>,
    mode: String,
    principle: String,
    when: String,
    unless: String,
}

fn migrate_legacy(bytes: &[u8]) -> AnyResult<Pack> {
    let old: LegacyPack = serde_json::from_slice(bytes)?;
    if old.schema != 1 || !matches!(old.mode.as_str(), "text_match" | "ownership") {
        return Err("not a supported legacy pack".into());
    }
    if old.parent.as_deref().is_some_and(|id| !valid_hash(id)) {
        return Err("invalid legacy parent digest".into());
    }
    let new = Pack {
        schema: SCHEMA,
        name: old.name,
        parent: Some(hash(bytes)),
        policy: format!("{} Apply when: {} Do not apply when: {}", old.principle, old.when, old.unless),
    };
    parse(&serde_json::to_vec(&new)?)?;
    Ok(new)
}

fn context(store: &Path) -> AnyResult<serde_json::Value> {
    let id = active_id(store)?;
    let (pack, _) = load(store, &id)?;
    Ok(serde_json::json!({"digest": id, "policy": pack.policy}))
}

fn hash(bytes: &[u8]) -> String { format!("{:x}", Sha256::digest(bytes)) }
fn valid_hash(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn parse(bytes: &[u8]) -> AnyResult<Pack> {
    if bytes.len() > LIMIT { return Err("pack exceeds size limit".into()); }
    let raw: serde_json::Value = serde_json::from_slice(bytes)?;
    if raw.get("schema").and_then(|v| v.as_u64()) != Some(SCHEMA.into()) {
        return Err("unsupported schema; use migrate for a schema-1 pack".into());
    }
    let p: Pack = serde_json::from_slice(bytes)?;
    if p.parent.as_deref().is_some_and(|p| !valid_hash(p)) { return Err("invalid parent digest".into()); }
    if p.name.trim().is_empty() || p.name.len() > 128 || p.policy.trim().is_empty()
        || p.policy.len() > POLICY_LIMIT
    { return Err("invalid name or policy length".into()); }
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

fn demo(store: &Path) -> AnyResult<()> {
    if store.join("active").exists() { return Err("demo needs a separate store with no active pack".into()); }
    let v1 = install(store, OLD, &hash(OLD))?;
    activate(store, &v1)?;
    let before = context(store)?;
    let v2 = install(store, NEW, &hash(NEW))?;
    activate(store, &v2)?;
    let after = context(store)?;
    activate(store, &v1)?;
    print_json(&serde_json::json!({
        "mode": "engine smoke test; no model",
        "before": before, "after": after,
        "rollback_restored": context(store)? == before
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
        [cmd] if cmd == "context" => print_json(&context(&store)?)?,
        [cmd, source, target] if cmd == "migrate" => {
            let pack = migrate_legacy(&read_limited(Path::new(source))?)?;
            let payload = serde_json::to_vec_pretty(&pack)?;
            let mut file = fs::OpenOptions::new().write(true).create_new(true).open(target)?;
            file.write_all(&payload)?;
            println!("{}", hash(&payload));
        }
        [cmd] if cmd == "demo" => demo(&store)?,
        _ => return Err("usage: deltacore [--store DIR] <digest FILE | import FILE SHA256 | activate SHA256 | active | export FILE | context | migrate LEGACY_FILE NEW_FILE | demo>".into()),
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
    fn accepts_new_policy_without_engine_changes() {
        let p = br#"{"schema":2,"name":"unseen-domain","parent":null,"policy":"Keep an explicit grant separate from a temporary request."}"#;
        assert_eq!(parse(p).unwrap().name,"unseen-domain");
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
        assert_eq!(context(&dir).unwrap()["policy"], parse(NEW).unwrap().policy);
        activate(&dir,&a).unwrap();
        assert_eq!(context(&dir).unwrap()["policy"], parse(OLD).unwrap().policy);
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

    #[test]
    fn legacy_migration_is_explicit_and_tracks_original_bytes() {
        let old = br#"{"schema":1,"name":"legacy","parent":null,"mode":"ownership","principle":"Preserve edits.","when":"Background refresh.","unless":"Explicit reset."}"#;
        assert!(parse(old).is_err());
        let migrated = migrate_legacy(old).unwrap();
        assert_eq!(migrated.parent.unwrap(), hash(old));
        assert!(migrated.policy.contains("Preserve edits."));
    }
}
