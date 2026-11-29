//! Public control-plane journeys: policy effects, failure rollback and plan ownership.
//!
//! Test cases include `file_candidate_preserves_live_state_and_applies_audit_policy_on_next_write`,
//! `retention_changes_wait_for_next_append`, `age_retention_can_replace_byte_limit_while_stopped`,
//! `jsonl_only_reload_does_not_require_an_audit_sink`, among related boundary cases. The file is
//! grouped under `crates/of_runtime/tests/config`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

use of_adapters::{CredentialsRef, MockAdapter, ProviderKind};
use of_core::{DataQualityFlags, Side, SymbolId, TradePrint};
use of_persist::RollingStore;
use of_runtime::{
    build_default_engine, load_engine_config_report_from_path, ConfigCompatibilityMode,
    ConfigReloadError, ConfigReloadField, DefaultEngine, Engine, EngineConfig,
};
use of_signals::DeltaMomentumSignal;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "orderflow-reload-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn config(&self) -> EngineConfig {
        EngineConfig {
            instance_id: "reload-test".into(),
            audit_log_path: self.0.join("audit.log").to_str().unwrap().into(),
            data_root: self.0.join("data").to_str().unwrap().into(),
            enable_persistence: true,
            data_retention_max_bytes: 1_000_000,
            ..EngineConfig::default()
        }
    }

    fn engine(&self) -> DefaultEngine {
        let mut engine = build_default_engine(self.config()).unwrap();
        engine.start().unwrap();
        engine
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn symbol(name: &str) -> SymbolId {
    SymbolId {
        venue: "TEST".into(),
        symbol: name.into(),
    }
}

fn trade(sequence: u64) -> TradePrint {
    TradePrint {
        symbol: symbol("ES"),
        price: 100,
        size: 10,
        aggressor_side: Side::Bid,
        sequence,
        ts_exchange_ns: sequence,
        ts_recv_ns: sequence,
    }
}

#[test]
fn file_candidate_preserves_live_state_and_applies_audit_policy_on_next_write() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    engine
        .ingest_trade(trade(7), DataQualityFlags::NONE)
        .unwrap();
    let state = engine.state_hash();
    let cfg = fixture.config();
    let path = fixture.0.join("candidate.json");
    fs::write(
        &path,
        serde_json::json!({
            "instance_id": cfg.instance_id, "enable_persistence": true,
            "data_root": cfg.data_root, "audit_log_path": cfg.audit_log_path,
            "data_retention_max_bytes": cfg.data_retention_max_bytes,
            "audit_max_bytes": 1, "audit_max_files": 1,
            "audit_redact_tokens": ["confidentialSymbol"]
        })
        .to_string(),
    )
    .unwrap();
    let loaded = load_engine_config_report_from_path(path.to_str().unwrap()).unwrap();
    assert_eq!(loaded.compatibility_mode, ConfigCompatibilityMode::Strict);
    let before = fs::read(&cfg.audit_log_path).unwrap();
    let plan = engine.prepare_config_reload(loaded.config).unwrap();
    assert_eq!(
        plan.changes(),
        &[
            ConfigReloadField::AuditMaxBytes,
            ConfigReloadField::AuditMaxFiles,
            ConfigReloadField::AuditRedactTokens
        ]
    );
    assert!(!format!("{plan:?}").contains("confidentialSymbol"));
    assert_eq!(fs::read(&cfg.audit_log_path).unwrap(), before);
    assert_eq!(engine.state_hash(), state);
    let report = engine.apply_config_reload(plan).unwrap();
    assert_eq!((report.previous_revision(), report.revision()), (0, 1));
    assert!(report.audit_recorded());
    assert_eq!(engine.state_hash(), state);
    let intent = fs::read_to_string(&cfg.audit_log_path).unwrap();
    assert!(intent.contains("runtime_config_reload_intent"));
    assert!(!intent.contains("confidentialSymbol"));
    engine.subscribe(symbol("confidentialSymbol"), 5).unwrap();
    let audit = fs::read_to_string(&cfg.audit_log_path).unwrap();
    assert!(audit.contains("[REDACTED]"));
    assert!(!audit.contains("confidentialSymbol"));
    assert!(fixture.0.join("audit.log.1").exists());
    engine.subscribe(symbol("ES"), 5).unwrap();
    assert!(!fixture.0.join("audit.log.2").exists());
    // The continuing sequence domain remains healthy, matching an unreloaded engine.
    let control_fixture = Fixture::new();
    let mut control = control_fixture.engine();
    control
        .ingest_trade(trade(7), DataQualityFlags::NONE)
        .unwrap();
    control.subscribe(symbol("confidentialSymbol"), 5).unwrap();
    control.subscribe(symbol("ES"), 5).unwrap();
    engine
        .ingest_trade(trade(8), DataQualityFlags::NONE)
        .unwrap();
    control
        .ingest_trade(trade(8), DataQualityFlags::NONE)
        .unwrap();
    assert_eq!(engine.state_hash(), control.state_hash());
}

#[test]
fn retention_changes_wait_for_next_append() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    let sentinel = PathBuf::from(&engine.configuration().data_root).join("old.jsonl");
    fs::write(&sentinel, "old retained data").unwrap();
    let mut candidate = engine.configuration().clone();
    candidate.data_retention_max_bytes = 1;
    candidate.data_retention_max_age_secs = 1;
    let plan = engine.prepare_config_reload(candidate).unwrap();
    assert_eq!(
        plan.changes(),
        &[
            ConfigReloadField::DataRetentionMaxBytes,
            ConfigReloadField::DataRetentionMaxAgeSecs
        ]
    );
    assert!(sentinel.exists());
    engine.apply_config_reload(plan).unwrap();
    assert!(sentinel.exists());
    engine
        .ingest_trade(trade(1), DataQualityFlags::NONE)
        .unwrap();
    assert!(!sentinel.exists());
}

#[test]
fn age_retention_can_replace_byte_limit_while_stopped() {
    let fixture = Fixture::new();
    let mut engine = build_default_engine(fixture.config()).unwrap();
    let root = PathBuf::from(&engine.configuration().data_root);
    let sentinel = root.join("expired.jsonl");
    fs::write(&sentinel, "expired data").unwrap();
    fs::File::options()
        .write(true)
        .open(&sentinel)
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH)
        .unwrap();
    let mut candidate = engine.configuration().clone();
    candidate.data_retention_max_bytes = 0;
    assert!(matches!(
        engine.prepare_config_reload(candidate.clone()),
        Err(ConfigReloadError::InvalidConfiguration(_))
    ));
    candidate.data_retention_max_age_secs = 60;
    let plan = engine.prepare_config_reload(candidate).unwrap();
    engine.apply_config_reload(plan).unwrap();
    assert!(sentinel.exists());
    engine.start().unwrap();
    engine
        .ingest_trade(trade(1), DataQualityFlags::NONE)
        .unwrap();
    assert!(!sentinel.exists());
    let persisted = RollingStore::new(root)
        .unwrap()
        .read_trades("TEST", "ES")
        .unwrap();
    assert_eq!(persisted.len(), 1);
    assert_eq!(persisted[0].sequence, 1);
}

#[test]
fn jsonl_only_reload_does_not_require_an_audit_sink() {
    let fixture = Fixture::new();
    let cfg = fixture.config();
    let root = PathBuf::from(&cfg.data_root);
    let mut engine = Engine::new(cfg, MockAdapter::default(), DeltaMomentumSignal::new(100))
        .with_persistence(Some(RollingStore::new(&root).unwrap()));
    let mut candidate = engine.configuration().clone();
    candidate.data_retention_max_bytes = 1;
    let plan = engine.prepare_config_reload(candidate).unwrap();
    let report = engine.apply_config_reload(plan).unwrap();
    assert_eq!(report.revision(), 1);
    assert!(!report.audit_recorded());
    engine.start().unwrap();
    let sentinel = root.join("old.jsonl");
    fs::write(&sentinel, "retained until append").unwrap();
    engine
        .ingest_trade(trade(1), DataQualityFlags::NONE)
        .unwrap();
    assert!(!sentinel.exists());
    assert!(!fixture.0.join("audit.log").exists());
}

#[test]
fn audit_failure_rolls_back_all_policies_and_retry_works() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    let original = engine.configuration().clone();
    let mut candidate = original.clone();
    candidate.audit_max_bytes = 1;
    candidate.audit_max_files = 0;
    candidate.audit_redact_tokens = vec!["newToken".into()];
    candidate.data_retention_max_bytes = 1;
    let state = engine.state_hash();
    let plan = engine.prepare_config_reload(candidate.clone()).unwrap();
    fs::remove_file(&original.audit_log_path).unwrap();
    fs::create_dir(&original.audit_log_path).unwrap();
    assert!(matches!(
        engine.apply_config_reload(plan),
        Err(ConfigReloadError::Audit(_))
    ));
    assert_eq!(engine.state_hash(), state);
    assert_eq!(engine.config_reload_revision(), 0);
    assert_eq!(
        engine.configuration().audit_max_bytes,
        original.audit_max_bytes
    );
    assert_eq!(
        engine.configuration().audit_redact_tokens,
        original.audit_redact_tokens
    );
    assert_eq!(
        engine.configuration().data_retention_max_bytes,
        original.data_retention_max_bytes
    );
    // A no-op does not consult even a broken sink.
    let noop = engine.prepare_config_reload(original.clone()).unwrap();
    assert!(!engine.apply_config_reload(noop).unwrap().audit_recorded());
    fs::remove_dir(&original.audit_log_path).unwrap();
    engine.subscribe(symbol("newToken"), 5).unwrap();
    assert!(fs::read_to_string(&original.audit_log_path)
        .unwrap()
        .contains("newToken"));
    let sentinel = PathBuf::from(&original.data_root).join("old.jsonl");
    fs::write(&sentinel, "still retained").unwrap();
    engine
        .ingest_trade(trade(1), DataQualityFlags::NONE)
        .unwrap();
    assert!(sentinel.exists());
    let retry = engine.prepare_config_reload(candidate).unwrap();
    assert_eq!(engine.apply_config_reload(retry).unwrap().revision(), 1);
}

#[test]
fn foreign_stale_and_replaced_backend_plans_are_rejected() {
    let fixture = Fixture::new();
    let mut engine = fixture.engine();
    let mut candidate = engine.configuration().clone();
    candidate.audit_max_files += 1;
    let first = engine.prepare_config_reload(candidate.clone()).unwrap();
    let stale = engine.prepare_config_reload(candidate.clone()).unwrap();
    let foreign = engine.prepare_config_reload(candidate.clone()).unwrap();
    // Identical configuration and revision do not confer ownership.
    let mut other = build_default_engine(fixture.config()).unwrap();
    assert!(matches!(
        other.apply_config_reload(foreign),
        Err(ConfigReloadError::WrongContext)
    ));
    engine.apply_config_reload(first).unwrap();
    let state = engine.state_hash();
    let audit = fs::read(&engine.configuration().audit_log_path).unwrap();
    assert!(matches!(
        engine.apply_config_reload(stale),
        Err(ConfigReloadError::StalePlan {
            prepared_revision: 0,
            current_revision: 1
        })
    ));
    assert_eq!(engine.state_hash(), state);
    assert_eq!(
        fs::read(&engine.configuration().audit_log_path).unwrap(),
        audit
    );
    candidate.audit_max_files += 1;
    let obsolete = engine.prepare_config_reload(candidate).unwrap();
    engine = engine.with_persistence(Some(
        RollingStore::new(fixture.0.join("replacement")).unwrap(),
    ));
    assert!(matches!(
        engine.apply_config_reload(obsolete),
        Err(ConfigReloadError::WrongContext)
    ));
}

#[test]
fn incompatible_candidates_require_restart_without_side_effects() {
    let fixture = Fixture::new();
    let engine = fixture.engine();
    let cfg = engine.configuration().clone();
    let state = engine.state_hash();
    let before = fs::read(&cfg.audit_log_path).unwrap();
    let mut cases = Vec::new();
    macro_rules! changed {
        ($field:ident, $value:expr) => {{
            let mut candidate = cfg.clone();
            candidate.$field = $value;
            cases.push((candidate, stringify!($field)));
        }};
    }
    changed!(instance_id, "another".into());
    changed!(enable_persistence, false);
    changed!(data_root, "another".into());
    changed!(audit_log_path, "another".into());
    changed!(signal_threshold, 200);
    let mut candidate = cfg.clone();
    candidate.adapter.provider = ProviderKind::Binance;
    cases.push((candidate, "adapter.provider"));
    let mut candidate = cfg.clone();
    candidate.adapter.endpoint = Some("another".into());
    cases.push((candidate, "adapter.endpoint"));
    let mut candidate = cfg.clone();
    candidate.adapter.app_name = Some("another".into());
    cases.push((candidate, "adapter.app_name"));
    let mut candidate = cfg.clone();
    candidate.adapter.credentials = Some(CredentialsRef {
        key_id_env: "RELOAD_TEST_KEY".into(),
        secret_env: "RELOAD_TEST_SECRET".into(),
    });
    cases.push((candidate, "adapter.credentials"));
    for (mut candidate, expected) in cases {
        candidate.audit_max_files += 1;
        assert!(matches!(engine.prepare_config_reload(candidate),
            Err(ConfigReloadError::RestartRequired {field}) if field == expected));
    }
    assert_eq!(engine.state_hash(), state);
    assert_eq!(engine.config_reload_revision(), 0);
    assert_eq!(fs::read(&cfg.audit_log_path).unwrap(), before);
}

#[test]
fn invalid_candidates_and_missing_backends_fail_during_preparation() {
    let cfg = EngineConfig::default();
    let mut engine = Engine::new(
        cfg.clone(),
        MockAdapter::default(),
        DeltaMomentumSignal::new(100),
    );
    for (bytes, files) in [(0, 5), (10, 1001)] {
        let mut candidate = cfg.clone();
        candidate.audit_max_bytes = bytes;
        candidate.audit_max_files = files;
        assert!(matches!(
            engine.prepare_config_reload(candidate),
            Err(ConfigReloadError::InvalidConfiguration(_))
        ));
    }
    let mut candidate = cfg.clone();
    candidate.audit_max_files += 1;
    assert!(matches!(
        engine.prepare_config_reload(candidate),
        Err(ConfigReloadError::TargetUnavailable { target: "audit" })
    ));
    let mut candidate = cfg.clone();
    candidate.data_retention_max_age_secs = 1;
    assert!(matches!(
        engine.prepare_config_reload(candidate),
        Err(ConfigReloadError::TargetUnavailable {
            target: "jsonl_persistence"
        })
    ));
    let noop = engine.prepare_config_reload(cfg).unwrap();
    let report = engine.apply_config_reload(noop).unwrap();
    assert_eq!(report.revision(), 0);
    assert!(report.changes().is_empty());
    assert!(!report.audit_recorded());
}
