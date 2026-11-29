use super::*;

/// Makbuz hedefi **yalnız** ana makine + model taşır: yol, sorgu ve anahtar
/// makbuza sızmaz.
#[test]
fn transfer_receipt_destination_hides_path_and_secrets() {
    assert_eq!(
        destination_label("https://api.ornek.com/v1?key=GIZLI", "model-1"),
        "api.ornek.com · model-1"
    );
    assert_eq!(
        destination_label("  https://ornek.com  ", "m"),
        "ornek.com · m"
    );
    assert!(!destination_label("https://a.com/x?api_key=SIR", "m").contains("SIR"));
}

/// Kapsam dışı belgeler sessizce yutulmaz; nedeni tek cümlede yazılır.
#[test]
fn skipped_scope_is_reported_with_reasons() {
    let skipped = vec![
        dim_storage::ScopeSkip {
            document_id: "d1".into(),
            reason: "not_parsed".into(),
        },
        dim_storage::ScopeSkip {
            document_id: "d2".into(),
            reason: "not_parsed".into(),
        },
        dim_storage::ScopeSkip {
            document_id: "d3".into(),
            reason: "empty_text".into(),
        },
    ];
    let note = scope_skip_note(&skipped);
    assert!(note.contains("2 belge ayrıştırılmamış"), "{note}");
    assert!(note.contains("1 belgede metin yok"), "{note}");
    assert_eq!(scope_skip_note(&[]), "");
}

#[test]
fn empty_path_rejected() {
    assert_eq!(resolve_vault_path("   ").unwrap_err().code, "E_PATH");
}

/// **F04-T07/F13 ilerleme olayı:** yalnız sürüm kimliği, **çalıştırma
/// kimliği**, aşama ve sayaç taşır; belge metni, dosya adı veya yol yayımlanmaz.
#[test]
fn parse_progress_event_carries_run_identity_and_counts() {
    let event = ParseProgressEvent::new(
        "version-1",
        Some("run-7"),
        &ParseProgress {
            stage: "pages".to_string(),
            done: 7,
            total: Some(40),
        },
    );
    let value = serde_json::to_value(&event).expect("olay JSON");
    assert_eq!(value["versionId"], "version-1");
    assert_eq!(value["runId"], "run-7");
    assert_eq!(value["stage"], "pages");
    assert_eq!(value["done"], 7);
    assert_eq!(value["total"], 40);
    // Sözleşme: beş alan; metin/yol/ad alanı yok.
    assert_eq!(value.as_object().expect("nesne").len(), 5);
    for forbidden in ["text", "fileName", "path", "quote"] {
        assert!(value.get(forbidden).is_none(), "{forbidden} yayımlanmamalı");
    }
    // Toplam bilinmiyorsa `null` (uydurulmuş sayı yok); kimlik yoksa da `null`
    // — olay kendine kimlik uydurmaz.
    let open = ParseProgressEvent::new(
        "version-1",
        None,
        &ParseProgress {
            stage: "start".to_string(),
            done: 0,
            total: None,
        },
    );
    let value = serde_json::to_value(&open).expect("olay JSON");
    assert!(value["total"].is_null());
    assert!(value["runId"].is_null());
}

/// Çağıranın verdiği çalıştırma kimliği kırpılır; **boş kimlik** kimlik yok
/// sayılır: boş dize arayüzdeki hiçbir çalıştırmayla eşleşmez, dolayısıyla
/// ilerleme sessizce kaybolurdu (`None` bunu açıkça söyler).
#[test]
fn progress_run_id_trims_and_drops_blank() {
    assert_eq!(
        progress_run_id(Some("  run-1 ".to_string())).as_deref(),
        Some("run-1")
    );
    assert_eq!(progress_run_id(Some("   ".to_string())), None);
    assert_eq!(progress_run_id(Some(String::new())), None);
    assert_eq!(progress_run_id(None), None);
}

/// **§17.3 bütçe görünümü:** çekirdekten gelen rapor arayüz tipine **birebir**
/// çevrilir; sınır uydurulmaz, ihlal kodu çekirdeğin kodudur.
#[test]
fn worker_budget_view_mirrors_the_core_report() {
    let budget = WorkerBudget::for_kind(WorkerKind::Ocr);
    let report = BudgetReport {
        budget,
        elapsed: std::time::Duration::from_millis(1234),
        output_bytes: 2048,
        peak_memory_bytes: 96 * 1024 * 1024,
        violated: Some(dim_ingest::budget::BudgetDimension::Memory),
    };
    let view = WorkerBudgetView::from_report(&report);
    assert_eq!(view.kind, "ocr");
    assert_eq!(view.label, "OCR");
    assert_eq!(view.cpu_seconds, budget.cpu_seconds);
    assert_eq!(view.memory_bytes, budget.memory_bytes);
    assert_eq!(view.output_bytes, budget.output_bytes);
    assert_eq!(view.open_files, budget.open_files);
    assert_eq!(view.wall_clock_seconds, budget.wall_clock.as_secs());
    assert_eq!(view.elapsed_ms, 1234);
    assert_eq!(view.observed_output_bytes, 2048);
    assert_eq!(view.peak_memory_bytes, 96 * 1024 * 1024);
    assert_eq!(view.violated.as_deref(), Some("memory"));
    // İhlal yoksa `null` — "0" ya da boş metin değil.
    let clean = WorkerBudgetView::from_report(&BudgetReport {
        violated: None,
        ..report
    });
    assert!(clean.violated.is_none());
}

/// Profiller arayüze **çekirdekten** gelir (`WorkerKind::ALL` sırası korunur);
/// AI profilinde CPU sınırı yoktur (çağrı yerel süreç değil).
#[test]
fn worker_budgets_lists_all_profiles_from_the_core() {
    let profiles = worker_budgets();
    let codes: Vec<&str> = profiles
        .iter()
        .map(|profile| profile.kind.as_str())
        .collect();
    assert_eq!(codes, vec!["render", "extract", "ocr", "redaction", "ai"]);
    for profile in &profiles {
        assert!(!profile.label.is_empty(), "{}: etiket", profile.kind);
        assert!(profile.memory_bytes > 0, "{}: bellek", profile.kind);
        assert!(profile.output_bytes > 0, "{}: çıktı", profile.kind);
        assert!(profile.wall_clock_seconds > 0, "{}: süre", profile.kind);
    }
    let ai = profiles
        .iter()
        .find(|p| p.kind == "ai")
        .expect("ai profili");
    assert_eq!(ai.cpu_seconds, 0, "AI çağrısı yerel süreç değil");
}

/// **Kuyruk sayacı (F04-T07 → kart):** aynı kareler iş satırına yazılır;
/// olay her karede gider ama yazım kapıya uyar (aşama kenarları + aralık).
/// Gerçek kasa (bellek içi) + gerçek kuyruk satırı; worker yok.
#[test]
fn progress_sink_writes_the_job_row_and_respects_the_gate() {
    let db = Database::open_in_memory(&DatabaseKey::new([7u8; 32])).expect("kasa");
    let case = db
        .create_case(&NewCase {
            title: "Sayaç".into(),
            case_kind: dim_storage::CaseKind::Review,
            reference_code: None,
            jurisdiction_label: None,
            practice_area: None,
            sensitivity: dim_storage::Sensitivity::Normal,
            default_ai_policy: dim_storage::AiPolicy::Off,
        })
        .expect("dosya");
    db.enqueue_job_with_priority("parse_document", Some(&case.id), "fp-1", "parse:v1", 0)
        .expect("iş");
    let job = db
        .claim_job_by_key(
            "parse:v1",
            "surec-1",
            dim_storage::DEFAULT_LEASE_SECONDS,
            time::OffsetDateTime::now_utc(),
        )
        .expect("sahiplen")
        .expect("iş var");

    let mut frames: Vec<ParseProgress> = Vec::new();
    let mut emit = |update: &ParseProgress| frames.push(update.clone());
    let mut store = ProgressStore::Direct(&db);
    let mut sink = JobProgressSink::new(Some(job.id.clone()), "surec-1".into(), &mut emit);
    for page in 1..=40u32 {
        sink.record(
            &ParseProgress {
                stage: "pages".into(),
                done: page,
                total: Some(40),
            },
            &mut store,
        );
    }
    sink.record(
        &ParseProgress {
            stage: "store".into(),
            done: 0,
            total: Some(40),
        },
        &mut store,
    );
    sink.record(
        &ParseProgress {
            stage: "store".into(),
            done: 40,
            total: Some(40),
        },
        &mut store,
    );

    let written = sink.written;
    let skipped = sink.skipped;
    let failed = sink.failed;
    let metadata = sink.audit_metadata();
    drop(sink);

    assert_eq!(frames.len(), 42, "olay her karede arayüze gitmeli");
    assert_eq!(failed, 0, "yazım düşmemeli");
    assert!(
        written >= 3,
        "aşama kenarları yazılmalı (ilk kare, store başı, store sonu): {written}"
    );
    assert!(
        written + skipped == 42,
        "her kare ya yazıldı ya atlandı ({written} + {skipped})"
    );
    assert!(
        written < 42,
        "sayfa başına commit yapılmamalı: {written} yazım"
    );

    let row = db.get_job(&job.id).expect("oku").expect("satır");
    assert_eq!(row.state, "running", "sayaç iş durumunu değiştirmez");
    assert_eq!(row.progress_stage.as_deref(), Some("store"));
    assert_eq!(row.progress_done, Some(40));
    assert_eq!(row.progress_total, Some(40));
    assert_eq!(row.progress, 1.0);

    // Denetim yükü **yalnız sayı** taşır; metin/ad/yol yok.
    let object = metadata.as_object().expect("nesne");
    assert_eq!(object.len(), 4);
    for forbidden in ["text", "fileName", "path"] {
        assert!(object.get(forbidden).is_none(), "{forbidden} yazılmamalı");
    }
}

/// **F04-T07 yeniden deneme denetimi — girdi çözümü.** Düğme yalnız satırı
/// `queued` yapmıyor; yürütülebilir işte sürüm çözülüp ayrıştırma
/// başlatılıyor. Maskeleme isteği (terimler/bölgeler) iş satırında
/// **saklanmadığı** için uydurulmuş bir istekle yeniden çalıştırılmaz.
#[test]
fn retry_runs_only_jobs_whose_input_is_known() {
    assert_eq!(
        runnable_parse_version("parse_document", Some("parse:sürüm-7")).as_deref(),
        Some("sürüm-7")
    );
    assert_eq!(
        runnable_parse_version("redaction", Some("redact:sürüm-7:abc")),
        None,
        "maskeleme isteği satırda yok; tahmin edilmez"
    );
    assert_eq!(
        runnable_parse_version("parse_document", Some("import:sürüm-7")),
        None,
        "başka anahtar biçimi sessizce yorumlanmaz"
    );
    assert_eq!(
        runnable_parse_version("parse_document", Some("parse:  ")),
        None
    );
    assert_eq!(runnable_parse_version("parse_document", None), None);
}

/// **Yeniden deneme planı (gerçek kasa, bellek içi, worker yok).**
/// `failed → queued`, deneme bütçesi sıfırlanır, girdi anahtarından sürüm
/// çözülür; yürütücüsü olmayan iş türünde sürüm **uydurulmaz**.
#[test]
fn retry_plan_reopens_failed_jobs_and_resolves_the_parse_version() {
    let db = Database::open_in_memory(&DatabaseKey::new([3u8; 32])).expect("kasa");
    let case = db
        .create_case(&NewCase {
            title: "Yeniden deneme".into(),
            case_kind: dim_storage::CaseKind::Review,
            reference_code: None,
            jurisdiction_label: None,
            practice_area: None,
            sensitivity: dim_storage::Sensitivity::Normal,
            default_ai_policy: dim_storage::AiPolicy::Off,
        })
        .expect("dosya");
    let now = time::OffsetDateTime::now_utc();
    // Enqueue `next_run_at`ı kendi saatinden yazar; sahiplenme ondan **sonra**
    // olmalı (eşitlik yeterli değil).
    let claim_at = now + time::Duration::seconds(1);
    let parse_job = db
        .enqueue_job_with_priority(
            "parse_document",
            Some(&case.id),
            "fp-parse",
            "parse:sürüm-7",
            0,
        )
        .expect("iş");
    let claimed = db
        .claim_job_by_key(
            "parse:sürüm-7",
            "w1",
            dim_storage::DEFAULT_LEASE_SECONDS,
            claim_at,
        )
        .expect("sahiplen")
        .expect("iş var");
    db.fail_job(&claimed.id, "w1", "E_WORKER_TIMEOUT", false, claim_at)
        .expect("başarısız");

    let redact_job = db
        .enqueue_job_with_priority(
            "redaction",
            Some(&case.id),
            "fp-redact",
            "redact:sürüm-7:abc",
            0,
        )
        .expect("iş");
    let claimed_redact = db
        .claim_job_by_key(
            "redact:sürüm-7:abc",
            "w2",
            dim_storage::DEFAULT_LEASE_SECONDS,
            claim_at,
        )
        .expect("sahiplen")
        .expect("iş var");
    db.fail_job(
        &claimed_redact.id,
        "w2",
        "E_WORKER_DISCONNECTED",
        false,
        claim_at,
    )
    .expect("başarısız");

    // Anahtar okuması yürütücünün tek dayanağıdır: arayüze verilmez.
    assert_eq!(
        db.job_idempotency_key(&parse_job)
            .expect("anahtar")
            .as_deref(),
        Some("parse:sürüm-7")
    );

    let state = AppState::default();
    {
        let mut guard = state.lock();
        guard.db = Some(db);
    }
    let hub = state.vault_handle();

    let plan = plan_retry(&hub, &parse_job).expect("yeniden deneme");
    assert_eq!(plan.job.state, "queued", "iş yeniden sıraya alınmalı");
    assert_eq!(plan.job.attempt_count, 0, "deneme bütçesi sıfırlanır");
    assert_eq!(
        plan.version_id.as_deref(),
        Some("sürüm-7"),
        "sürüm anahtardan çözülür"
    );
    assert_eq!(plan.skipped, None);
    assert!(
        plan.options.is_none(),
        "ayar kaydı olmayan işte uydurulmuş ayar dönmez"
    );

    let redact_plan = plan_retry(&hub, &redact_job).expect("yeniden deneme");
    assert_eq!(redact_plan.job.state, "queued");
    assert_eq!(redact_plan.version_id, None, "maskeleme isteği uydurulmaz");
}

/// **F15-T06 süreç öldürme (Tauri ayağı).** `remember` yolunun çağırdığı
/// `recover_at_open` **kiraya bakmaz**: çökme sonrası hemen açılışta satır hâlâ
/// `running` + kira gelecekte olsa da iş kesilir, yeniden sıraya alınır ve
/// denetime **yalnız sayılar** yazılır (iş kimliği/dosya adı yazılmaz).
#[test]
fn opening_a_vault_after_a_crash_requeues_the_running_job() {
    let dir = std::env::temp_dir().join(format!("dim-crash-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dizin");
    let path = dir.join("vault.db");
    let key = DatabaseKey::new([11u8; 32]);
    let job = {
        let db = Database::open(&path, &key).expect("kasa");
        let case = db
            .create_case(&NewCase {
                title: "Çökme".into(),
                case_kind: dim_storage::CaseKind::Review,
                reference_code: None,
                jurisdiction_label: None,
                practice_area: None,
                sensitivity: dim_storage::Sensitivity::Normal,
                default_ai_policy: dim_storage::AiPolicy::Off,
            })
            .expect("dosya");
        db.enqueue_job_with_priority("parse_document", Some(&case.id), "fp", "parse:v1", 0)
            .expect("iş");
        let claimed = db
            .claim_job_by_key(
                "parse:v1",
                "parse-999-1",
                dim_storage::DEFAULT_LEASE_SECONDS,
                time::OffsetDateTime::now_utc() + time::Duration::seconds(1),
            )
            .expect("sahiplen")
            .expect("iş var");
        assert_eq!(claimed.state, "running");
        // Süreç SIGKILL: temizleme kodu çalışmaz, kira gelecekte kalır.
        drop(db);
        claimed.id
    };

    let db = Database::open(&path, &key).expect("yeniden aç");
    let report = recover_at_open(&db);
    assert_eq!(report.interrupted, 1, "çökmüş iş kesildi sayılmalı");
    assert_eq!(report.requeued, 1, "bütçe var → yeniden sıraya");
    let row = db.get_job(&job).expect("oku").expect("var");
    assert_eq!(row.state, "queued");
    assert!(row.lease_owner.is_none());
    let audits: i64 = db
        .conn()
        .query_row(
            "SELECT COUNT(*) FROM audit_events WHERE operation='recover'",
            [],
            |r| r.get(0),
        )
        .expect("denetim");
    assert_eq!(audits, 1, "açılış kurtarması denetime yazılır");
    drop(db);
    let _ = std::fs::remove_dir_all(&dir);
}

/// **Sıradaki işi başlatma planı**: yalnız `queued` ayrıştırma işi başlatılır.
/// Çalışan iş ikinci kez başlatılmaz (`E_JOB_STATE`); yürütücüsü olmayan türde
/// sürüm uydurulmaz (`version_id = None` → arayüz `type_not_runnable` yazar).
#[test]
fn run_plan_only_starts_queued_parse_jobs() {
    let db = Database::open_in_memory(&DatabaseKey::new([13u8; 32])).expect("kasa");
    let case = db
        .create_case(&NewCase {
            title: "Başlat".into(),
            case_kind: dim_storage::CaseKind::Review,
            reference_code: None,
            jurisdiction_label: None,
            practice_area: None,
            sensitivity: dim_storage::Sensitivity::Normal,
            default_ai_policy: dim_storage::AiPolicy::Off,
        })
        .expect("dosya");
    let parse_job = db
        .enqueue_job_with_priority("parse_document", Some(&case.id), "fp-parse", "parse:v9", 0)
        .expect("iş");
    let redact_job = db
        .enqueue_job_with_priority("redaction", Some(&case.id), "fp-redact", "redact:v9", 0)
        .expect("iş");

    let state = AppState::default();
    {
        let mut guard = state.lock();
        guard.db = Some(db);
    }
    let hub = state.vault_handle();

    let plan = plan_run(&hub, &parse_job).expect("başlatma planı");
    assert_eq!(plan.job.state, "queued");
    assert_eq!(plan.version_id.as_deref(), Some("v9"));
    assert_eq!(plan.skipped, None);

    let redact_plan = plan_run(&hub, &redact_job).expect("başlatma planı");
    assert_eq!(redact_plan.version_id, None, "yürütücüsü olmayan tür");

    // İş sahiplenildikten sonra "Başlat" ikinci kez çalışmaz.
    {
        let guard = hub.lock().expect("kasa");
        let db = guard.db.as_ref().expect("db");
        db.claim_job_by_key(
            "parse:v9",
            "w1",
            dim_storage::DEFAULT_LEASE_SECONDS,
            time::OffsetDateTime::now_utc() + time::Duration::seconds(1),
        )
        .expect("sahiplen")
        .expect("iş var");
    }
    let error = plan_run(&hub, &parse_job)
        .err()
        .expect("çalışan iş başlatılamaz");
    assert_eq!(error.code, "E_JOB_STATE");
}

/// **F04-T07 ÖLÇÜMÜ — yeniden deneme gerçekten ayrıştırıyor.**
///
/// Gerçek kasa ve gerçek worker: iş `failed` iken yeniden deneme planı
/// sürümü çözer, `run_parse` sayfaları yazar, iş `completed` olur ve
/// hiçbir adım "Sırada"da asılı kalmaz.
///
/// Elle: `DIM_WORKER_PYTHON=workers/document/.venv/bin/python cargo test
/// --manifest-path apps/desktop/src-tauri/Cargo.toml --lib
/// retry_parses -- --ignored --nocapture`
#[test]
#[ignore = "gerçek worker + gerçek kasa; ölçüm elle koşulur"]
fn retrying_a_failed_parse_job_really_parses_the_document() {
    if require_dev_worker().is_none() {
        return;
    }
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/synthetic/progress-pages.pdf");
    let data = std::fs::read(&fixture).expect("fikstür");
    let (state, _dir, version) = redaction_fixture_with(&data);

    // İş: içe aktarma gibi `parse:<sürüm>` anahtarıyla açılır, bir kez
    // sahiplenilip **başarısız** kapatılır (kullanıcının gördüğü durum).
    let job_id = {
        let guard = state.lock();
        let db = guard.db.as_ref().expect("db");
        let key = format!("parse:{}", version.id);
        db.enqueue_job_with_priority("parse_document", None, "fp", &key, 0)
            .expect("iş");
        let claimed = db
            .claim_job_by_key(
                &key,
                "w-once",
                dim_storage::DEFAULT_LEASE_SECONDS,
                time::OffsetDateTime::now_utc(),
            )
            .expect("sahiplen")
            .expect("iş var");
        db.fail_job(
            &claimed.id,
            "w-once",
            "E_WORKER_TIMEOUT",
            false,
            time::OffsetDateTime::now_utc(),
        )
        .expect("başarısız");
        claimed.id
    };

    let hub = state.vault_handle();
    let slot = state.workers_handle();
    let pool = state.parse_pool_handle();
    let plan = plan_retry(&hub, &job_id).expect("plan");
    assert_eq!(plan.job.state, "queued");
    let version_id = plan.version_id.expect("sürüm çözülmeli");
    assert_eq!(version_id, version.id);

    let frames = Arc::new(Mutex::new(Vec::<ParseProgress>::new()));
    let collected = Arc::clone(&frames);
    let mut emit = |update: &ParseProgress| {
        collected.lock().expect("kare").push(update.clone());
    };
    let started = Instant::now();
    let view = run_parse(
        &hub,
        &slot,
        &pool,
        &version_id,
        ParseOptions {
            ocr: None,
            ocr_lang: None,
            text_encoding: None,
            password: None,
        },
        &mut emit,
    )
    .expect("yeniden deneme ayrıştırması");
    let elapsed = started.elapsed();
    let seen = frames.lock().expect("kare").clone();
    println!(
        "yeniden deneme: {} sayfa, {} segment, {:?}, kareler {:?}",
        view.pages,
        view.stored_segments,
        elapsed,
        seen.iter().map(|f| f.stage.clone()).collect::<Vec<_>>()
    );
    assert_eq!(view.pages, 4, "fikstür 4 sayfa");
    assert!(view.stored_segments > 0, "segment yazılmalı");
    assert!(
        seen.iter().any(|f| f.stage == "pages" && f.done > 0),
        "canlı sayaç gelmeli: {seen:?}"
    );
    let guard = state.lock();
    let job = guard
        .db
        .as_ref()
        .expect("db")
        .get_job(&job_id)
        .expect("oku")
        .expect("satır");
    assert_eq!(
        job.state, "completed",
        "iş terminal olmalı, asılı kalmamalı"
    );
    assert_eq!(
        job.progress_stage.as_deref(),
        Some("store"),
        "son sayaç aşaması kasaya yazma olmalı (ayrıştırma yolunda `scan` yok)"
    );
    assert_eq!(job.attempt_count, 1, "yeniden deneme yeni bir denemedir");
}

/// **Ayarların geri yüklenmesi (saf).** Kayıtlı ayar isteğe birebir geçer;
/// kayıt yoksa varsayılan + `restored=false`. Parola hiçbir yolda taşınmaz.
#[test]
fn retry_options_come_from_the_recorded_job_row() {
    let stored = dim_storage::queue::JobParseOptions {
        ocr: true,
        ocr_lang: "tur+eng".into(),
        text_encoding: "windows-1254".into(),
        requires_password: true,
    };
    let (options, applied) = retry_parse_options(Some(&stored));
    assert_eq!(options.ocr, Some(true));
    assert_eq!(options.ocr_lang.as_deref(), Some("tur+eng"));
    assert_eq!(options.text_encoding.as_deref(), Some("windows-1254"));
    assert!(options.password.is_none(), "parola isteğe taşınmaz");
    assert!(applied.restored, "kayıt geri yüklendi");
    assert!(applied.ocr);
    assert_eq!(applied.ocr_lang, "tur+eng");
    assert_eq!(applied.text_encoding, "windows-1254");

    let (defaults, applied) = retry_parse_options(None);
    assert_eq!(defaults.ocr, None, "kayıt yok → OCR kapalı varsayılanı");
    assert!(defaults.password.is_none());
    assert!(!applied.restored, "kayıt yokluğu dürüstçe bildirilir");
    assert!(!applied.ocr);
    assert_eq!(
        applied.ocr_lang,
        dim_storage::queue::DEFAULT_OCR_LANG,
        "kayıt yoksa ürün varsayılanı yazılır; `eng` Türkçe diyakritikleri kaybettirir"
    );
    assert_eq!(applied.ocr_lang, "tur+eng");
    assert_eq!(applied.text_encoding, "auto");
}

/// Kaydedilmiş ayar planla birlikte gelir; **parola ile açılmış** iş
/// kendiliğinden yeniden başlatılmaz (satır `failed` kalır, sahte "başladı"
/// denmez).
#[test]
fn retry_plan_restores_recorded_options_and_holds_password_jobs() {
    use dim_storage::queue::JobParseOptions;

    let db = Database::open_in_memory(&DatabaseKey::new([5u8; 32])).expect("kasa");
    let case = db
        .create_case(&NewCase {
            title: "Ayarlar".into(),
            case_kind: dim_storage::CaseKind::Review,
            reference_code: None,
            jurisdiction_label: None,
            practice_area: None,
            sensitivity: dim_storage::Sensitivity::Normal,
            default_ai_policy: dim_storage::AiPolicy::Off,
        })
        .expect("dosya");
    let now = time::OffsetDateTime::now_utc();
    let claim_at = now + time::Duration::seconds(1);

    let failed_parse = |key: &str| -> (String, String) {
        let id = db
            .enqueue_job_with_priority("parse_document", Some(&case.id), "fp", key, 0)
            .expect("iş");
        let claimed = db
            .claim_job_by_key(key, "w1", dim_storage::DEFAULT_LEASE_SECONDS, claim_at)
            .expect("sahiplen")
            .expect("iş var");
        db.fail_job(&claimed.id, "w1", "E_WORKER_TIMEOUT", false, claim_at)
            .expect("başarısız");
        (id, claimed.id)
    };
    // Anahtar biçimi `parse:<sürüm>`: sürüm kimliği anahtardan gelir.
    let (with_settings, with_settings_id) = failed_parse("parse:v-tur");
    db.set_job_parse_options(
        &with_settings,
        &JobParseOptions {
            ocr: true,
            ocr_lang: "tur".into(),
            text_encoding: "auto".into(),
            requires_password: false,
        },
        claim_at,
    )
    .expect("ayar");
    let (with_password, with_password_id) = failed_parse("parse:v-parola");
    db.set_job_parse_options(
        &with_password,
        &JobParseOptions {
            ocr: false,
            ocr_lang: "eng".into(),
            text_encoding: "auto".into(),
            requires_password: true,
        },
        claim_at,
    )
    .expect("ayar");

    let state = AppState::default();
    {
        let mut guard = state.lock();
        guard.db = Some(db);
    }
    let hub = state.vault_handle();

    let plan = plan_retry(&hub, &with_settings).expect("plan");
    assert_eq!(plan.job.state, "queued");
    assert_eq!(plan.job.id, with_settings_id);
    assert_eq!(plan.skipped, None);
    let stored = plan.options.as_ref().expect("ayar kaydı");
    assert!(stored.ocr);
    assert_eq!(stored.ocr_lang, "tur");
    let (options, applied) = retry_parse_options(plan.options.as_ref());
    assert_eq!(options.ocr, Some(true), "OCR ayarı isteğe geçer");
    assert_eq!(options.ocr_lang.as_deref(), Some("tur"));
    assert!(applied.restored);

    let plan = plan_retry(&hub, &with_password).expect("plan");
    assert_eq!(plan.job.id, with_password_id);
    assert_eq!(
        plan.skipped,
        Some("password_required"),
        "parola saklanmaz; parolasız deneme başlatılmaz"
    );
    assert_eq!(
        plan.job.state, "failed",
        "satır yeniden sıraya alınmaz (asılı `queued` yok)"
    );
    assert_eq!(plan.version_id, None);
}

/// Kuyruk satırı açılır, **sahiplenilmez**: `run_parse` kendisi sahiplenir.
fn enqueue_parse_job(state: &AppState, version_id: &str) -> String {
    let guard = state.lock();
    let db = guard.db.as_ref().expect("db");
    db.enqueue_job_with_priority(
        "parse_document",
        None,
        "fp",
        &format!("parse:{version_id}"),
        0,
    )
    .expect("iş")
}

/// İş sahiplenilip **başarısız** kapatılır (kullanıcının gördüğü durum).
fn failed_parse_job(state: &AppState, version_id: &str) -> String {
    let key = format!("parse:{version_id}");
    let guard = state.lock();
    let db = guard.db.as_ref().expect("db");
    db.enqueue_job_with_priority("parse_document", None, "fp", &key, 0)
        .expect("iş");
    // `enqueue` `next_run_at`ı kendi saatinden yazar; sahiplenme **sonra**
    // olmalı (eşitlik yeterli değil).
    let claim_at = time::OffsetDateTime::now_utc() + time::Duration::seconds(1);
    let claimed = db
        .claim_job_by_key(&key, "w-once", dim_storage::DEFAULT_LEASE_SECONDS, claim_at)
        .expect("sahiplen")
        .expect("iş var");
    db.fail_job(&claimed.id, "w-once", "E_WORKER_TIMEOUT", false, claim_at)
        .expect("başarısız");
    claimed.id
}

/// **F04-T07 ÖLÇÜMÜ (kusur #58) — yeniden deneme kaydedilmiş ayarla koşar.**
///
/// Gerçek kasa + gerçek worker + **metin katmanı olmayan** fikstür
/// (`fixtures/synthetic/scanned-page.pdf`, 1 sayfa, 33.380 bayt; sayfada
/// yalnız görüntü var, `get_text()` boş).
///
/// 1. OCR **açık** koşu metni çıkarır ve ayarı iş satırına yazar.
/// 2. Ayar kaydı olmayan iş varsayılanlarla (OCR kapalı) koşarsa **metin
///    çıkmaz** — eski davranışın sessiz farkı budur.
/// 3. Kayıtlı ayarla yeniden deneme metni üretir; segment sayısı 1'e eşittir
///    (aynı belge + aynı ayar = aynı çıktı).
///
/// Elle: `DIM_WORKER_PYTHON=workers/document/.venv/bin/python cargo test
/// --manifest-path apps/desktop/src-tauri/Cargo.toml --lib
/// retry_reuses -- --ignored --nocapture`
#[test]
#[ignore = "gerçek worker + gerçek kasa + tesseract; ölçüm elle koşulur"]
fn retry_reuses_the_recorded_ocr_setting_on_a_scanned_document() {
    if require_dev_worker().is_none() {
        return;
    }
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/synthetic/scanned-page.pdf");
    let data = std::fs::read(&fixture).expect("fikstür");
    assert!(data.starts_with(b"%PDF-"), "fikstür PDF olmalı");

    let ocr_on = || ParseOptions {
        ocr: Some(true),
        ocr_lang: Some("eng".to_string()),
        text_encoding: None,
        password: None,
    };
    let text_of = |state: &AppState, run_id: &str| -> String {
        let guard = state.lock();
        let db = guard.db.as_ref().expect("db");
        db.pages_for_run(run_id)
            .expect("sayfalar")
            .into_iter()
            .map(|page| page.text)
            .collect::<Vec<_>>()
            .join("\n")
    };

    // 1 — ayarın kaydı: OCR açık koşu iş satırına yazılır.
    let (state, _dir, version) = redaction_fixture_with(&data);
    let job = enqueue_parse_job(&state, &version.id);
    let mut noop = |_: &ParseProgress| {};
    let first = run_parse(
        &state.vault_handle(),
        &state.workers_handle(),
        &state.parse_pool_handle(),
        &version.id,
        ocr_on(),
        &mut noop,
    )
    .expect("OCR koşusu");
    let first_text = text_of(&state, &first.parse_run.id);
    let recorded = {
        let guard = state.lock();
        guard
            .db
            .as_ref()
            .expect("db")
            .job_parse_options(&job)
            .expect("oku")
    };
    let recorded = recorded.expect("ayar kaydı yazılmalı");
    assert!(recorded.ocr, "OCR açık ayarı iş satırına yazılır");
    assert_eq!(recorded.ocr_lang, "eng");
    assert!(!recorded.requires_password, "parola kullanılmadı");

    // 2 — kayıt yok: varsayılan (OCR kapalı) → metin çıkmaz.
    let (state_default, _dir2, version2) = redaction_fixture_with(&data);
    let job2 = failed_parse_job(&state_default, &version2.id);
    let plan = plan_retry(&state_default.vault_handle(), &job2).expect("plan");
    assert!(plan.options.is_none(), "0023 öncesi iş: ayar kaydı yok");
    let (defaults, applied) = retry_parse_options(plan.options.as_ref());
    assert!(!applied.restored, "varsayılan koşu dürüstçe bildirilir");
    let mut noop2 = |_: &ParseProgress| {};
    let without = run_parse(
        &state_default.vault_handle(),
        &state_default.workers_handle(),
        &state_default.parse_pool_handle(),
        &version2.id,
        defaults,
        &mut noop2,
    )
    .expect("varsayılan koşu");
    let without_text = text_of(&state_default, &without.parse_run.id);

    // 3 — kayıtlı ayar: aynı metin çıkar.
    let (state_recorded, _dir3, version3) = redaction_fixture_with(&data);
    let job3 = failed_parse_job(&state_recorded, &version3.id);
    {
        let guard = state_recorded.lock();
        guard
            .db
            .as_ref()
            .expect("db")
            .set_job_parse_options(
                &job3,
                &dim_storage::queue::JobParseOptions {
                    ocr: true,
                    ocr_lang: "eng".into(),
                    text_encoding: "auto".into(),
                    requires_password: false,
                },
                time::OffsetDateTime::now_utc(),
            )
            .expect("ayar");
    }
    let plan = plan_retry(&state_recorded.vault_handle(), &job3).expect("plan");
    let (options, applied) = retry_parse_options(plan.options.as_ref());
    assert!(applied.restored, "ayar iş satırından geri yüklendi");
    let mut noop3 = |_: &ParseProgress| {};
    let with = run_parse(
        &state_recorded.vault_handle(),
        &state_recorded.workers_handle(),
        &state_recorded.parse_pool_handle(),
        &version3.id,
        options,
        &mut noop3,
    )
    .expect("kayıtlı ayarla koşu");
    let with_text = text_of(&state_recorded, &with.parse_run.id);

    println!(
        "1) OCR açık: {} sayfa / {} segment, metin {:?}\n\
             2) varsayılan (eski davranış): {} sayfa / {} segment, metin {:?}\n\
             3) kayıtlı ayar (yeni davranış): {} sayfa / {} segment, metin {:?}",
        first.pages,
        first.stored_segments,
        first_text.trim(),
        without.pages,
        without.stored_segments,
        without_text.trim(),
        with.pages,
        with.stored_segments,
        with_text.trim()
    );
    assert!(
        first_text.contains("MADDE 1"),
        "OCR metni okunmalı: {first_text:?}"
    );
    assert_eq!(
        without_text.trim(),
        "",
        "varsayılan (OCR kapalı) koşuda metin çıkmaz — ölçülen fark"
    );
    assert!(
        with_text.contains("MADDE 1"),
        "kayıtlı ayarla metin çıkar: {with_text:?}"
    );
    assert_eq!(
        with.stored_segments, first.stored_segments,
        "aynı belge + aynı ayar = aynı segment sayısı"
    );
}

/// **F04-T07 ortamı:** gerçek kasa dosyası + bir belge sürümü; worker yok.
/// Şifreli blob gerçekten yazılır (maskeleme girdisi oradan okunur).
fn redaction_fixture() -> (AppState, PathBuf, DocumentVersion) {
    redaction_fixture_with(b"%PDF-1.7 maskeleme girdisi")
}

fn redaction_fixture_with(data: &[u8]) -> (AppState, PathBuf, DocumentVersion) {
    use dim_storage::{AiPolicy, CaseKind, NewCase, Sensitivity};

    let dir = std::env::temp_dir().join(format!(
        "dim-redact-job-{}-{}",
        std::process::id(),
        PARSE_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dizin");
    let vault_path = dir.join("vault.dimvault");
    let (file, _recovery, unlocked) =
        VaultFile::create(&vault_path, "maskeleme-parola").expect("kasa");
    let vault_id = vault_id_from_master(unlocked.master_key());
    let db = open_database(&file.path, &unlocked, &vault_id).expect("db");
    let case = db
        .create_case(&NewCase {
            title: "Maskeleme".into(),
            case_kind: CaseKind::Review,
            reference_code: None,
            jurisdiction_label: None,
            practice_area: None,
            sensitivity: Sensitivity::Normal,
            default_ai_policy: AiPolicy::Off,
        })
        .expect("dosya");
    let sha = "a".repeat(64);
    let aad = format!("{}:original:{sha}", case.id);
    let blobs = dir.join("blobs");
    let path = unlocked
        .write_blob(&blobs, data, aad.as_bytes())
        .expect("blob");
    let storage_id = path
        .file_stem()
        .and_then(|name| name.to_str())
        .expect("ad")
        .to_string();
    let size = i64::try_from(std::fs::metadata(&path).expect("boyut").len()).unwrap_or(i64::MAX);
    let blob_id = db
        .create_blob_record(&storage_id, size, &aad)
        .expect("blob kaydı");
    let doc = db
        .create_document(&case.id, "sozlesme.pdf", "pdf", None, "unknown")
        .expect("belge");
    let version = db
        .add_version_with_parent(
            &doc.id,
            &case.id,
            &blob_id,
            &sha,
            size,
            "application/pdf",
            None,
        )
        .expect("sürüm");
    let state = AppState::default();
    {
        let mut guard = state.lock();
        guard.unlocked = Some(unlocked);
        guard.db = Some(db);
        guard.path = Some(file.path.clone());
        guard.vault_id = Some(vault_id);
    }
    (state, dir, version)
}

/// Maskeleme artık **kendi iş türünü** açar (`redaction`) ve sahiplenir;
/// yürüyen iş varken ikinci worker başlatılmaz (`E_REDACT_BUSY`).
#[test]
fn redaction_opens_its_own_job_and_refuses_a_second_run() {
    let (state, _dir, version) = redaction_fixture();
    let request = RedactRequest::Terms(vec!["Gizli".into()]);
    let prep = {
        let guard = state.lock();
        prepare_redaction(&guard, &version.id, &request).expect("hazırlık")
    };
    let job = prep.job.as_ref().expect("iş sahiplenilmeli");
    assert_eq!(job.job_type, "redaction");
    assert_eq!(job.state, "running");
    assert_eq!(job.lease_owner.as_deref(), Some(prep.owner.as_str()));
    assert!(
        !prep.data.is_empty(),
        "şifreli blob çözülmeli (maskeleme girdisi)"
    );

    let err = {
        let guard = state.lock();
        prepare_redaction(&guard, &version.id, &request)
            .map(|_| ())
            .expect_err("ikinci koşu reddedilmeli")
    };
    assert_eq!(err.code, "E_REDACT_BUSY");

    let regions = RedactRequest::Regions(vec![(0, [10.0, 10.0, 40.0, 40.0])]);
    let other = {
        let guard = state.lock();
        prepare_redaction(&guard, &version.id, &regions).expect("bölge işi")
    };
    assert_ne!(
        other.job.as_ref().expect("bölge işi").id,
        job.id,
        "farklı maskeleme isteği ayrı iş satırı"
    );
}

/// Bitmiş maskeleme yeniden istenirse **yeni** iş satırı açılır; terminal
/// satır yeniden yazılmaz (§17.2).
#[test]
fn a_completed_redaction_opens_a_fresh_job_row() {
    let (state, _dir, version) = redaction_fixture();
    let request = RedactRequest::Terms(vec!["Gizli".into()]);
    let first = {
        let guard = state.lock();
        prepare_redaction(&guard, &version.id, &request).expect("hazırlık")
    };
    let first_job = first.job.clone().expect("iş");
    {
        let guard = state.lock();
        let db = guard.db.as_ref().expect("db");
        db.complete_job(&first_job.id, &first.owner, time::OffsetDateTime::now_utc())
            .expect("bitir");
    }
    let second = {
        let guard = state.lock();
        prepare_redaction(&guard, &version.id, &request).expect("ikinci hazırlık")
    };
    let second_job = second.job.expect("yeni iş");
    assert_ne!(second_job.id, first_job.id, "yeni niyet, yeni satır");
    assert_eq!(second_job.state, "running");
    let guard = state.lock();
    let row = guard
        .db
        .as_ref()
        .expect("db")
        .get_job(&first_job.id)
        .expect("oku")
        .expect("satır");
    assert_eq!(row.state, "completed", "eski satır terminal kalır");
}

/// Gerçek worker'lı ölçümler için python + worker klasörü.
fn redaction_dev_python() -> Option<PathBuf> {
    let dir = dim_ingest::worker::dev_worker_dir()?;
    // **Uygulamanın** seçeceği yorumlayıcı (`spawn_worker` aynı işlevi kullanır):
    // "herhangi bir python pymupdf'i içe aktarıyor" yetmez — worker'ın gerçekten
    // kullanacağı yorumlayıcı motoru taşımalı.
    dim_ingest::worker::dev_worker_python_with_module(&dir, "pymupdf")
}

/// Gerçek worker'ı **zorunlu** kılan kapı.
///
/// Motor yoksa: `DIM_REQUIRE_WORKER=1` verilmişse test **düşer** (sessiz
/// `return` yok); verilmemişse "atlandı" satırı yazılır. CI bu değişkeni verir,
/// böylece bu beş test venv kurulmadan "yeşil" görünemez — yoksa 5 test
/// **hiçbir şey ölçmeden** geçerdi.
///
/// Ölçüldü (2026-11-06, bu testler ilk kez koşulduğunda): **0 geçti / 5 düştü**.
/// Dördü `E_ENGINE_MISSING` ("PyMuPDF bu worker paketinde yok") verdi çünkü ürün
/// worker'ı çıplak `python3` ile başlatıyordu, test kapısı ise depo venv'ini
/// görüyordu; beşincisi (iptal) ondan türeyen 60 sn zaman aşımıyla düştü.
fn require_dev_worker() -> Option<PathBuf> {
    if let Some(python) = redaction_dev_python() {
        return Some(python);
    }
    if std::env::var("DIM_REQUIRE_WORKER").is_ok_and(|value| value == "1") {
        panic!(
            "gerçek worker yok: uygulamanın seçeceği yorumlayıcı `pymupdf` içe aktaramıyor \
             (DIM_WORKER_PYTHON={:?}) — DIM_REQUIRE_WORKER=1 ile bu test atlanamaz",
            std::env::var("DIM_WORKER_PYTHON").ok()
        );
    }
    eprintln!("python+pymupdf yok; test atlandı");
    None
}

/// **F04-T07 ÖLÇÜMÜ — kasa kilidi worker boyunca tutulmaz.** Eski kod
/// `state.lock()` altında worker'ı çalıştırıyordu: uzun maskede bütün arayüz
/// kilitleniyor, iptal düğmesine basılamıyordu. Bu test maskeleme sürerken
/// kilidi örnekler ve **en uzun bekleme**yi yazar.
///
/// Elle: `DIM_WORKER_PYTHON=workers/document/.venv/bin/python cargo test
/// --manifest-path apps/desktop/src-tauri/Cargo.toml --lib
/// redaction_runs_off_the_vault_lock -- --ignored --nocapture`
#[test]
#[ignore = "gerçek worker + gerçek kasa; ölçüm elle koşulur"]
fn redaction_runs_off_the_vault_lock_and_reports_pages() {
    if require_dev_worker().is_none() {
        return;
    }
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/synthetic/progress-pages.pdf");
    let data = std::fs::read(&fixture).expect("fikstür");
    let (state, _dir, version) = redaction_fixture_with(&data);
    let hub = state.vault_handle();
    let slot = state.workers_handle();
    let pool = state.parse_pool_handle();
    let frames = Arc::new(Mutex::new(Vec::<ParseProgress>::new()));
    let collected = Arc::clone(&frames);
    let vid = version.id.clone();
    let started = Instant::now();
    let handle = std::thread::spawn(move || {
        let mut emit = |update: &ParseProgress| {
            collected.lock().expect("kare").push(update.clone());
        };
        run_redaction(
            &hub,
            &slot,
            &pool,
            &vid,
            RedactRequest::Terms(vec!["Sayfa 2".to_string()]),
            &mut emit,
        )
    });

    // Worker gerçekten koşmaya başlasın (ilk `redact` karesi).
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if frames
            .lock()
            .expect("kare")
            .iter()
            .any(|frame| frame.stage == "redact")
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    // Kilit beklemesini örnekle: worker sürerken başka komutlar beklemez.
    let mut worst = Duration::ZERO;
    let sampling = Instant::now();
    while !handle.is_finished() && sampling.elapsed() < Duration::from_secs(60) {
        let probe = Instant::now();
        drop(state.lock());
        worst = worst.max(probe.elapsed());
        std::thread::sleep(Duration::from_millis(2));
    }
    let view = handle.join().expect("iş parçacığı").expect("maskeleme");
    let seen = frames.lock().expect("kare").clone();
    println!(
        "maskeleme: {:?} · en uzun kilit beklemesi {:?} · kareler {:?}",
        started.elapsed(),
        worst,
        seen
    );

    assert!(
        seen.iter()
            .any(|frame| frame.stage == "redact" && frame.done > 0),
        "gerçek sayfa sayacı gelmeli: {seen:?}"
    );
    assert!(
        seen.iter()
            .any(|frame| frame.stage == "verify" && frame.done > 0),
        "doğrulama aşaması da bildirilmeli: {seen:?}"
    );
    // Aşama sırası gerçek iş sırasıdır (F04-T07): kuyruk satırına en son
    // yazılan aşama `scan` olur; `pack`/`verify` ondan önce gelmeli.
    let stages: Vec<&str> = {
        let mut out: Vec<&str> = Vec::new();
        for frame in &seen {
            if out.last().copied() != Some(frame.stage.as_str()) {
                out.push(frame.stage.as_str());
            }
        }
        out
    };
    assert_eq!(
        stages,
        vec!["start", "redact", "pack", "verify", "scan"],
        "aşama sırası: {seen:?}"
    );
    assert!(
        worst < Duration::from_millis(150),
        "kasa kilidi worker boyunca tutulmamalı; en uzun bekleme {worst:?}"
    );
    assert!(view.hits > 0, "terim fikstürde bulunmalı");
    assert!(view.remaining.is_empty());
    let guard = state.lock();
    let row = guard
        .db
        .as_ref()
        .expect("db")
        .job_by_key(&format!(
            "redact:{}:{}",
            version.id,
            RedactRequest::Terms(vec!["Sayfa 2".to_string()]).fingerprint()
        ))
        .expect("oku")
        .expect("iş satırı");
    assert_eq!(row.state, "completed", "iş kuyrukta kapanmalı");
    assert_eq!(
        row.progress_stage.as_deref(),
        Some("scan"),
        "kuyruk satırındaki son aşama gerçek iş sırasını yansıtır"
    );
}

/// **F04-T07 ÖLÇÜMÜ — gerçek iptal.** Maskeleme sürerken iptal, süreci
/// durdurur; **hiçbir çıktı** yazılmaz ve iş `canceled` kapanır (§17.2).
///
/// Elle: `DIM_WORKER_PYTHON=… cargo test --manifest-path
/// apps/desktop/src-tauri/Cargo.toml --lib redaction_cancel -- --ignored --nocapture`
#[test]
#[ignore = "gerçek worker + gerçek kasa; ölçüm elle koşulur"]
fn redaction_cancel_stops_the_worker_and_writes_nothing() {
    if require_dev_worker().is_none() {
        return;
    }
    // 120 sayfa: iptal için gerçek zaman penceresi. Fikstür **depoda**
    // durur (`fixtures/synthetic/cancel-pages.pdf`, generate.py üretir):
    // test süreç başlatmaz (ADR-05) ve ölçüm her koşuda aynı belgeyi kullanır.
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/synthetic/cancel-pages.pdf");
    let data = std::fs::read(&fixture).expect("cancel-pages.pdf fikstürü");
    let (state, _vault_dir, version) = redaction_fixture_with(&data);
    let before = state
        .lock()
        .db
        .as_ref()
        .expect("db")
        .list_documents(&version.case_id)
        .expect("belgeler")
        .len();

    let hub = state.vault_handle();
    let slot = state.workers_handle();
    let pool = state.parse_pool_handle();
    let frames = Arc::new(Mutex::new(Vec::<ParseProgress>::new()));
    let collected = Arc::clone(&frames);
    let vid = version.id.clone();
    let started = Instant::now();
    let handle = std::thread::spawn(move || {
        let mut emit = |update: &ParseProgress| {
            collected.lock().expect("kare").push(update.clone());
        };
        run_redaction(
            &hub,
            &slot,
            &pool,
            &vid,
            RedactRequest::Terms(vec!["Gizli".to_string()]),
            &mut emit,
        )
    });
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut stopped = 0usize;
    while Instant::now() < deadline {
        let progress_read = frames.lock().expect("kare").iter().any(|frame| {
            frame.stage == "redact" && frame.done >= 1 && frame.done < frame.total.unwrap_or(0)
        });
        if progress_read {
            stopped = state.cancel_all_workers();
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(stopped >= 1, "iptal, yürüyen worker'ı durdurmalı");
    let outcome = handle.join().expect("iş parçacığı");
    println!("iptal {:?} sonra döndü", started.elapsed());
    let err = outcome
        .err()
        .expect("iptal edilen maskeleme çıktı üretmemeli");
    assert_eq!(err.code, "E_WORKER_CANCELED");

    let guard = state.lock();
    let db = guard.db.as_ref().expect("db");
    let after = db.list_documents(&version.case_id).expect("belgeler").len();
    assert_eq!(after, before, "yarım/ maskeli belge yazılmamalı");
    let job = db
        .job_by_key(&format!(
            "redact:{}:{}",
            version.id,
            RedactRequest::Terms(vec!["Gizli".to_string()]).fingerprint()
        ))
        .expect("oku")
        .expect("iş satırı");
    assert_eq!(job.state, "canceled", "iş canceled kapanmalı");
}

/// **§17.3 ölçümü — gerçek kasa + gerçek worker.** İki belge paralel
/// ayrıştırıldığında duvar saati, seri toplamdan **kısadır** ve iki
/// ayrıştırma gerçekten **çakışır**; veritabanı yazımları kasa kilidi
/// altında seri kalır (kasa başına tek yazıcı).
///
/// Elle koşulur (gerçek Python worker gerekir):
/// `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --lib
/// two_parses -- --ignored --nocapture`
#[test]
#[ignore = "gerçek worker + gerçek kasa; F15 ölçümü elle koşulur"]
fn two_parses_run_concurrently_on_a_real_vault() {
    use dim_storage::{AiPolicy, CaseKind, NewCase, Sensitivity};

    if require_dev_worker().is_none() {
        return;
    }

    let dir = std::env::temp_dir().join(format!("dim-parse-parallel-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dizin");
    let vault_path = dir.join("vault.dimvault");
    let (file, _recovery, unlocked) = VaultFile::create(&vault_path, "olcum-parola").expect("kasa");
    let vault_id = vault_id_from_master(unlocked.master_key());
    let db = open_database(&file.path, &unlocked, &vault_id).expect("db");
    let state = AppState::default();
    {
        let mut guard = state.lock();
        guard.unlocked = Some(unlocked);
        guard.db = Some(db);
        guard.path = Some(file.path.clone());
        guard.vault_id = Some(vault_id);
    }

    let case = {
        let guard = state.lock();
        guard
            .db
            .as_ref()
            .expect("db")
            .create_case(&NewCase {
                title: "Paralel ölçüm".into(),
                case_kind: CaseKind::Review,
                reference_code: None,
                jurisdiction_label: None,
                practice_area: None,
                sensitivity: Sensitivity::Normal,
                default_ai_policy: AiPolicy::Off,
            })
            .expect("dosya")
    };
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/synthetic");
    let blob_dir = file.path.parent().expect("dizin").join("blobs");
    let mut versions = Vec::new();
    for name in ["progress-pages.pdf", "redaction-hidden.pdf"] {
        let guard = state.lock();
        let db = guard.db.as_ref().expect("db");
        let vault = guard.unlocked.as_ref().expect("kasa");
        let result = import_path(db, vault, &blob_dir, &case.id, &fixtures.join(name), false)
            .expect("içe aktarma");
        let version = match result {
            ImportResult::Imported { version, .. } => version,
            ImportResult::Duplicate { version_id, .. } => {
                db.get_version(&version_id).expect("oku").expect("sürüm")
            }
        };
        drop(guard);
        versions.push(version.id);
    }

    let hub = state.vault_handle();
    let slot = state.workers_handle();
    let pool = state.parse_pool_handle();

    // Isınma: ilk süreç başlatma disk/önbellek maliyetini ölçüme katmaz.
    for version in &versions {
        let mut emit = |_p: &ParseProgress| {};
        run_parse(
            &hub,
            &slot,
            &pool,
            version,
            ParseOptions::default(),
            &mut emit,
        )
        .expect("ısınma ayrıştırması");
    }

    // Seri taban: aynı iki belge sırayla.
    let serial_started = Instant::now();
    for version in &versions {
        let mut emit = |_p: &ParseProgress| {};
        run_parse(
            &hub,
            &slot,
            &pool,
            version,
            ParseOptions::default(),
            &mut emit,
        )
        .expect("seri ayrıştırma");
    }
    let serial_wall = serial_started.elapsed().as_secs_f64();

    // Paralel: iki belge aynı anda (havuz kapasitesi 2).
    let started = Instant::now();
    let marks = Arc::new(Mutex::new(Vec::<(usize, f64, f64)>::new()));
    let mut handles = Vec::new();
    for (index, version) in versions.iter().enumerate() {
        let hub = Arc::clone(&hub);
        let slot = Arc::clone(&slot);
        let pool = Arc::clone(&pool);
        let marks = Arc::clone(&marks);
        let version = version.clone();
        handles.push(std::thread::spawn(move || {
            let begin = started.elapsed().as_secs_f64();
            let mut emit = |_p: &ParseProgress| {};
            let outcome = run_parse(
                &hub,
                &slot,
                &pool,
                &version,
                ParseOptions::default(),
                &mut emit,
            );
            let end = started.elapsed().as_secs_f64();
            marks.lock().expect("ölçüm").push((index, begin, end));
            outcome.map(|view| view.pages)
        }));
    }
    let parallel: Vec<Result<usize, ApiError>> = handles
        .into_iter()
        .map(|handle| handle.join().expect("iş parçacığı"))
        .collect();
    let parallel_wall = started.elapsed().as_secs_f64();
    assert!(
        parallel.iter().all(Result::is_ok),
        "paralel ayrıştırma düştü: {parallel:?}"
    );

    // Çakışma kanıtı: iki aralık kesişmeli (gerçekten aynı anda koşuyorlar).
    let samples = marks.lock().expect("ölçüm").clone();
    let overlap = (samples[0].2.min(samples[1].2) - samples[0].1.max(samples[1].1)).max(0.0);
    assert!(overlap > 0.02, "ayrıştırmalar çakışmadı ({overlap:.3} sn)");

    // Veri bütünlüğü: her sürümün başarılı koşusu var, yuva boşaldı.
    {
        let guard = state.lock();
        let db = guard.db.as_ref().expect("db");
        for version in &versions {
            let runs = db.list_parse_runs(version).expect("koşular");
            assert!(
                runs.iter().any(|run| run.status == "succeeded"),
                "başarılı koşu yok"
            );
        }
    }
    assert!(state.workers_lock().is_empty(), "yuva temizlenmeli");

    println!(
            "parallel_wall={parallel_wall:.3}s serial_wall={serial_wall:.3}s overlap={overlap:.3}s marks={samples:?}"
        );
    assert!(
        parallel_wall < serial_wall * 0.9,
        "paralel koşu seri toplamdan belirgin hızlı olmalı: {parallel_wall:.3} vs {serial_wall:.3}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Arama kipi adı sunucuda çözülür: boş → `auto`, bilinmeyen reddedilir.
/// İki komut (`search_segments_page`, `search_segments_total`) aynı kuralı
/// kullanır; ayrışırsa sayfa ile sayı farklı kipe ait olurdu.
#[test]
fn search_mode_names_are_validated_and_empty_means_auto() {
    assert!(matches!(parse_search_mode(None), Ok(SearchMode::Auto)));
    assert!(matches!(
        parse_search_mode(Some("   ")),
        Ok(SearchMode::Auto)
    ));
    assert!(matches!(
        parse_search_mode(Some("phrase")),
        Ok(SearchMode::Phrase)
    ));
    assert!(matches!(
        parse_search_mode(Some("Akıllı")),
        Err(ApiError { .. })
    ));
    assert_eq!(
        parse_search_mode(Some("fuzzy")).unwrap_err().code,
        "E_SEARCH_QUERY"
    );
}

/// Ayrıştırma hatasının tekrar sınıfı: yalnız geçici altyapı hataları
/// yeniden denenir. Belgeye özgü hatalar tekrar denenirse aynı belge için
/// üç deneme harcanır ve kullanıcıya yanlış "geçici hata" izlenimi verilir.
/// **Disk dolu ve kullanıcı iptali** de tekrar denenmez (§17.4).
#[test]
fn only_transport_failures_are_retried() {
    for code in [
        "E_WORKER_DISCONNECTED",
        "E_WORKER_TIMEOUT",
        "E_WORKER_FRAME",
        "E_WORKER_RESPONSE",
        "E_IO",
    ] {
        assert!(parse_failure_is_retryable(code), "{code} tekrar denenmeli");
    }
    for code in [
        "E_WORKER_MISSING",
        "E_PARSE",
        "E_PDF_PASSWORD",
        "E_UNSUPPORTED",
        "E_NOT_FOUND",
        "E_DISK_FULL",
        "E_WORKER_CANCELED",
    ] {
        assert!(
            !parse_failure_is_retryable(code),
            "{code} tekrar denenmemeli"
        );
    }
}

#[test]
fn rollback_accepts_only_a_bare_backup_file_name() {
    assert_eq!(
        rollback_backup_name("vault.db.v12-pre-update.bak").expect("ad"),
        "vault.db.v12-pre-update.bak"
    );
    for bad in [
        "",
        "   ",
        " vault.db.v12-pre-update.bak",
        "../vault.db.v12-pre-update.bak",
        "/tmp/vault.db.v12-pre-update.bak",
        "..\\vault.db.v12-pre-update.bak",
        "alt/vault.db.v12-pre-update.bak",
    ] {
        assert_eq!(
            rollback_backup_name(bad).unwrap_err().code,
            "E_ROLLBACK_BACKUP",
            "reddedilmeli: {bad:?}"
        );
    }
}

#[test]
fn rollback_needs_the_exact_confirmation() {
    assert!(rollback_confirmed("GERİ DÖN"));
    assert!(rollback_confirmed("  GERİ DÖN  "), "kırpma hoş görülür");
    for bad in ["", "GERI DON", "geri dön", "GERİ DÖN!", "onayla"] {
        assert!(!rollback_confirmed(bad), "reddedilmeli: {bad:?}");
    }
}

#[test]
fn inventory_gate_accepts_only_docx_and_udf() {
    assert!(inventory_mime_supported(INVENTORY_MIMES[0]));
    assert!(inventory_mime_supported("application/udf"));
    for mime in [
        "application/pdf",
        "image/jpeg",
        "text/plain",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "",
    ] {
        assert!(!inventory_mime_supported(mime), "reddedilmeli: {mime:?}");
    }
}

#[test]
fn package_report_explains_a_missing_package() {
    let view = read_worker_package(Path::new("/olmayan/worker/paketi")).expect("rapor");
    assert!(!view.found);
    assert!(view.manifest.is_none() && view.verification.is_none());
    assert!(
        view.note
            .as_deref()
            .unwrap_or_default()
            .contains("geliştirme"),
        "gerekçe yazılmalı: {:?}",
        view.note
    );
}

fn package_fixture() -> PathBuf {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("dim-worker-pkg-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(dir.join("_internal")).expect("dizin");
    std::fs::write(dir.join("dim-worker"), b"ikili").expect("ikili");
    std::fs::write(dir.join("_internal").join("base_library.zip"), b"arsiv").expect("arsiv");
    dir
}

fn write_manifest(dir: &Path, tamper: bool) {
    let binary = if tamper { "baska" } else { "ikili" };
    let manifest = serde_json::json!({
        "manifestVersion": 1,
        "workerVersion": "0.1.0",
        "mode": "onedir",
        "buildPlatform": "test-arm64",
        "pythonVersion": "3.12.0",
        "pyinstallerVersion": "6.11.1",
        "entryPoint": "dim-worker",
        "totals": {"files": 2, "symlinks": 0, "bytes": 10, "truncated": false, "unsafeLinks": 0},
        "roles": {"bootloader": 1, "stdlib_archive": 1},
        "tesseract": {"bundled": false, "note": "sistemde kurulu olmalı"},
        "files": [
            {"path": "dim-worker", "role": "bootloader", "kind": "file",
             "bytes": binary.len(), "sha256": hex::encode(Sha256::digest(binary.as_bytes()))},
            {"path": "_internal/base_library.zip", "role": "stdlib_archive", "kind": "file",
             "bytes": 5, "sha256": hex::encode(Sha256::digest(b"arsiv"))}
        ]
    });
    std::fs::write(
        dir.join(MANIFEST_FILE),
        serde_json::to_string(&manifest).expect("json"),
    )
    .expect("manifest");
}

#[test]
fn package_report_verifies_a_synthetic_package() {
    let dir = package_fixture();
    write_manifest(&dir, false);
    let view = read_worker_package(&dir).expect("rapor");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(view.found, "{:?}", view.note);
    let manifest = view.manifest.expect("manifest");
    assert_eq!(manifest.worker_version, "0.1.0");
    assert_eq!(manifest.totals.files, 2);
    assert_eq!(manifest.roles.get("bootloader"), Some(&1));
    let verification = view.verification.expect("doğrulama");
    assert!(verification.ok, "{verification:?}");
    assert_eq!(verification.verified, 2);
    assert!(verification.entry_point_present);
}

#[test]
fn package_report_reports_tampering_instead_of_passing() {
    let dir = package_fixture();
    write_manifest(&dir, true);
    let view = read_worker_package(&dir).expect("rapor");
    let _ = std::fs::remove_dir_all(&dir);
    let verification = view.verification.expect("doğrulama");
    assert!(!verification.ok, "kurcalama geçmemeli");
    assert!(verification.problems.iter().any(|p| p.path == "dim-worker"
        && p.problem == dim_ingest::packaging::PackageProblemKind::HashChanged));
}

#[test]
fn package_report_flags_a_package_without_manifest() {
    let dir = package_fixture();
    let view = read_worker_package(&dir).expect("rapor");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!view.found);
    assert!(
        view.note
            .as_deref()
            .unwrap_or_default()
            .contains("manifest"),
        "gerekçe yazılmalı: {:?}",
        view.note
    );
}

#[test]
fn directory_gets_vault_file_name() {
    let p = resolve_vault_path("DimTest").expect("yol");
    assert!(p.ends_with("DimTest/vault.dimvault") || p.ends_with("DimTest\\vault.dimvault"));
}

#[test]
fn explicit_extension_is_kept() {
    let p = resolve_vault_path("~/DimTest/ozel.dimvault").expect("yol");
    assert!(p.ends_with("ozel.dimvault"));
}

#[test]
fn case_payload_embeds_coverage_block() {
    use dim_storage::{AiPolicy, CaseKind, NewCase, Sensitivity};
    let db = Database::open_in_memory(&DatabaseKey::new([90u8; 32])).expect("db");
    let case = db
        .create_case(&NewCase {
            title: "Kapsam".into(),
            case_kind: CaseKind::Review,
            reference_code: None,
            jurisdiction_label: None,
            practice_area: None,
            sensitivity: Sensitivity::Normal,
            default_ai_policy: AiPolicy::Off,
        })
        .expect("case");
    let coverage = ExportCoverage::from_report(&db.coverage_report(&case.id).expect("rapor"));
    let payload = case_payload(&db, &case.id, &coverage).expect("yük");
    assert_eq!(
        payload["coverage"]["statement"],
        dim_storage::COVERAGE_STATEMENT
    );
    assert_eq!(payload["coverage"]["documents"], 0);
    assert_eq!(payload["coverage"]["complete"], false);
    assert_eq!(payload["coverage"]["textPages"], 0);
    // Rapor bölümü tablo başlığıyla başlar ve tüm sayımları taşır.
    let section = coverage_section(&coverage);
    assert_eq!(section["heading"], "İncelenen kapsam");
    assert_eq!(section["rows"][0][0], "Ölçü");
    assert_eq!(
        section["rows"].as_array().map(Vec::len),
        Some(coverage.rows().len() + 1)
    );
    assert_eq!(
        section["lines"].as_array().map(Vec::len),
        Some(coverage.warnings.len() + 1)
    );
    assert_eq!(
        section["lines"]
            .as_array()
            .and_then(|lines| lines.last())
            .cloned(),
        Some(serde_json::json!(dim_storage::COVERAGE_STATEMENT))
    );
    // CSV yorumları tablo başlığını kirletmez.
    assert!(coverage
        .csv_comment_block()
        .lines()
        .all(|l| l.starts_with('#')));
}

// ---------------------------------------------------------------------------
// Dışa aktarma dosyasının **atomik ve doğrulanmış** yazımı (2026-11-07)
//
// Ölçülen kusur: `write_export` doğrudan `std::fs::write` çağırıyordu. Gerçek
// disk dolması ölçümünde (12 MB yazım, ~6 MB boş birim) hedefte **0 baytlık**
// dosya geçerli adla kaldı; var olan 512.000 baytlık rapor **yok oldu**;
// parçalı yazımda 10.485.760 baytlık kesik dosya kaldı. Bu testler yeni
// sözleşmeyi ölçer: geçici ada yaz → geri oku → doğrula → yerleştir.
// ---------------------------------------------------------------------------

/// Test için benzersiz geçici dizin (kasa testleriyle aynı düzen; `tempfile`
/// bu crate'in bağımlılığı değil).
fn dim_export_test_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("dim-export-{tag}-{}-{nanos}", std::process::id()));
    dim_storage::atomic::remove_tree(&dir);
    std::fs::create_dir_all(&dir).expect("dizin");
    dir
}

fn dim_dir_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("liste")
        .map(|e| e.expect("girdi").file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    names
}

/// Yeni hedef: dönen özet **diskten geri okunan** özettir, geçici dosya kalmaz.
#[test]
fn write_export_returns_hash_read_back_from_disk() {
    let dir = dim_export_test_dir("hash");
    let target = dir.join("rapor.pdf");
    let path = target.to_string_lossy().to_string();
    let bytes = vec![b'P'; 40_000];
    let written = write_export(&path, &bytes).expect("yazıldı");
    assert_eq!(
        written.sha256,
        dim_storage::backup::sha256_file(&target).expect("geri okuma"),
        "kayda geçen özet dosyanın özeti olmalı"
    );
    assert_eq!(written.sha256, dim_storage::atomic::sha256_bytes(&bytes));
    assert_eq!(written.bytes, 40_000);
    assert!(!written.replaced_existing);
    assert_eq!(std::fs::read(&target).expect("okundu"), bytes);
    assert_eq!(
        dim_dir_names(&dir),
        vec!["rapor.pdf".to_string()],
        "geçici dosya kalmamalı"
    );
    dim_storage::atomic::remove_tree(&dir);
}

/// Var olan çıktının üzerine yazma **ölçülür**; arayüz bunu yazar (sessiz
/// değiştirme yok). Eksik ara klasör oluşturulur.
#[test]
fn write_export_reports_replaced_existing_and_creates_parent() {
    let dir = dim_export_test_dir("replace");
    let nested = dir.join("yeni").join("alt");
    let target = nested.join("rapor.json");
    let path = target.to_string_lossy().to_string();
    let first = write_export(&path, b"{\"a\":1}").expect("ilk yazım");
    assert!(!first.replaced_existing);
    let second = write_export(&path, b"{\"a\":2}").expect("ikinci yazım");
    assert!(second.replaced_existing, "üzerine yazıldığı ölçülmeli");
    assert_eq!(std::fs::read(&target).expect("okundu"), b"{\"a\":2}");
    dim_storage::atomic::remove_tree(&dir);
}

/// Boş konum yazma denemesinden **önce** reddedilir.
#[test]
fn write_export_rejects_blank_path_before_writing() {
    let error = write_export("   ", b"x").expect_err("boş konum");
    assert_eq!(error.code, "E_PATH");
}

/// Yazma düşerse **eski dosya bozulmaz**: hedefteki baytlar aynı kalır ve
/// geride geçici dosya kalmaz. (Klasör yazılamaz kılınarak gerçek hata.)
#[test]
fn write_export_failure_keeps_previous_file_intact() {
    use std::os::unix::fs::PermissionsExt;
    let dir = dim_export_test_dir("fail");
    let target = dir.join("rapor.pdf");
    std::fs::write(&target, b"eski saglam rapor").expect("eski");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o500)).expect("kilit");
    let path = target.to_string_lossy().to_string();
    let error = write_export(&path, b"yeni rapor govdesi").expect_err("yazılamaz");
    // Geri aç: temizlik ve sonraki kontroller için.
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).expect("ac");
    assert_eq!(error.code, "E_IO", "kod: {}", error.code);
    assert_eq!(
        std::fs::read(&target).expect("okundu"),
        b"eski saglam rapor",
        "eski dosya korunmalı"
    );
    assert_eq!(
        dim_dir_names(&dir),
        vec!["rapor.pdf".to_string()],
        "geçici kalmamalı"
    );
    dim_storage::atomic::remove_tree(&dir);
}

/// Paket hazırlık dizini: iş tamamlanmadan çıkılırsa **silinir**, tamamlanınca
/// tek adımda son ada geçer ve son adda yarım klasör görünmez.
#[test]
fn staging_guard_removes_uncommitted_dir_and_commits_atomically() {
    let dir = dim_export_test_dir("staging");
    let final_dir = dir.join("DimDevir-20260101");
    let staging = dim_storage::atomic::temp_sibling(&final_dir, "dimtmp");
    std::fs::create_dir_all(&staging).expect("hazırlık");
    std::fs::write(staging.join("case.json"), b"{}").expect("dosya");
    {
        let _guard = StagingGuard::new(staging.clone());
        // Kapsam dışına çıkılıyor: `Drop` hazırlığı siler.
    }
    assert!(!staging.exists(), "yarım hazırlık silinmeli");
    assert!(!final_dir.exists(), "son ad hiç oluşmamalı");

    std::fs::create_dir_all(&staging).expect("hazırlık");
    std::fs::write(staging.join("case.json"), b"{}").expect("dosya");
    let guard = StagingGuard::new(staging.clone());
    guard.commit(&final_dir).expect("yerleşti");
    assert!(!staging.exists(), "hazırlık adı kalmamalı");
    assert_eq!(
        std::fs::read(final_dir.join("case.json")).expect("okundu"),
        b"{}"
    );
    // Var olan son ada ikinci kez yerleşilmez.
    std::fs::create_dir_all(&staging).expect("hazırlık");
    let again = StagingGuard::new(staging.clone());
    let error = again.commit(&final_dir).expect_err("hedef var");
    assert_eq!(error.code(), "E_IO");
    drop(again);
    dim_storage::atomic::remove_tree(&dir);
}

/// Yapısal kapı: dışa aktarma **tek** yazma yolundan geçer ve o yol atomik
/// yardımcıyı çağırır. Ölçülen kusur (2026-11-07) tam buydu: beş dışa aktarma
/// komutu `std::fs::write` ile doğrudan son ada yazıyordu (disk dolmasında
/// hedefte 0 baytlık dosya kalıyor, eski çıktı yok oluyordu). Ham yazım geri
/// gelirse bu kapı kırmızı yanar.
#[test]
fn export_writes_only_go_through_the_verified_atomic_writer() {
    let source = include_str!("commands.rs");
    assert!(
        source.contains("write_atomic_verified("),
        "dışa aktarma doğrulanmış atomik yazıcıyı kullanmalı"
    );
    assert!(
        !source.contains("std::fs::write("),
        "komut yüzeyinde ham `std::fs::write` kalmamalı (yarım çıktı geçerli adla kalır)"
    );
}

// --- F10-T08d: ölçülen araç erişimi kasa içinde saklanır ve kapıya girer ---

fn evidence_db() -> Database {
    Database::open_in_memory(&DatabaseKey::new([7u8; 32])).expect("bellek kasası")
}

#[test]
fn evidence_key_is_scoped_per_adapter() {
    assert_eq!(cli_evidence_key("claude-code"), "cli.evidence.claude-code");
    assert_ne!(cli_evidence_key("a"), cli_evidence_key("b"));
}

/// Ölçüm **kasa içinde** (device kapsamı) gerçekten kalır: sonraki açılışta
/// kapı beyana değil bu kayda dayanır. Kayıt yalnız ölçümü taşır — argv, yanıt
/// metni ve dosya yolu yazılmaz.
#[test]
fn measured_evidence_round_trips_through_the_vault() {
    let db = evidence_db();
    assert!(
        read_cli_evidence(&db, "claude-code").is_none(),
        "başta kayıt yok"
    );
    record_cli_evidence(
        &db,
        "claude-code",
        dim_cli_adapters::MeasuredAccess::Granted,
        true,
        1_760_000_000,
        Some("2.1.303"),
    )
    .expect("yazıldı");

    let stored = read_cli_evidence(&db, "claude-code").expect("kayıt");
    assert_eq!(stored.access, dim_cli_adapters::MeasuredAccess::Granted);
    assert_eq!(stored.at_unix, Some(1_760_000_000));
    assert_eq!(
        stored.version.as_deref(),
        Some("2.1.303"),
        "ölçüm hangi ikiliye ait: sürüm kayda geçer"
    );

    let row = db
        .get_setting("device", "cli.evidence.claude-code")
        .expect("okuma")
        .expect("satır");
    assert_eq!(row.value["access"], "granted");
    assert_eq!(row.value["measuredVersion"], "2.1.303");
    assert!(row.value.get("reply").is_none(), "yanıt metni yazılmaz");
    assert!(row.value.get("argv").is_none(), "argv yazılmaz");
    // Kayıt adaptöre özgü: başka adaptörün kapısı kapanmaz.
    assert!(read_cli_evidence(&db, "codex-cli").is_none());
}

/// Sürüm yazılmamış eski kayıt **sürüm uydurmaz**: `version` `None` kalır ve
/// ölçüm hiçbir sürümü kapsamaz (arayüz "bu sürüm ölçüldü" diyemez).
#[test]
fn legacy_evidence_without_a_version_stays_unknown() {
    let db = evidence_db();
    db.set_setting(
        "device",
        &cli_evidence_key("claude-code"),
        &serde_json::json!({"access": "blocked", "answered": true, "measuredAtUnix": 1_760_000_000u64}),
    )
    .expect("yazıldı");
    let stored = read_cli_evidence(&db, "claude-code").expect("kayıt var");
    assert_eq!(stored.access, dim_cli_adapters::MeasuredAccess::Blocked);
    assert_eq!(
        stored.version, None,
        "sürüm yazılmamışsa uydurulmaz; ölçüm hiçbir sürümü kapsamaz"
    );
    let measurement = dim_cli_adapters::MeasuredEvidence {
        access: stored.access,
        version: stored.version.clone(),
    };
    assert!(!measurement.covers(Some("2.1.303")));
    assert!(!measurement.covers(None));
}

/// Bozuk kayıt **"kayıt yok" gibi okunmaz**: `unreadable` döner, kapı temkinli
/// tarafta kapanır (bozuk ayar sessizce kapıyı açmaz).
#[test]
fn corrupt_evidence_is_unreadable_not_missing() {
    let db = evidence_db();
    db.set_setting(
        "device",
        &cli_evidence_key("claude-code"),
        &serde_json::json!({"note": "access alanı yok"}),
    )
    .expect("yazıldı");
    let stored = read_cli_evidence(&db, "claude-code").expect("kayıt var");
    assert_eq!(stored.access, dim_cli_adapters::MeasuredAccess::Unreadable);

    db.set_setting(
        "device",
        &cli_evidence_key("codex-cli"),
        &serde_json::json!({"access": "granted"}),
    )
    .expect("yazıldı");
    let codex = read_cli_evidence(&db, "codex-cli").expect("kayıt var");
    assert_eq!(codex.access, dim_cli_adapters::MeasuredAccess::Granted);
    assert_eq!(codex.at_unix, None, "zaman yoksa uydurulmaz");
}

/// Arayüzün gördüğü kapı **ölçümle** kapanır; kayıt yoksa beyana döner.
#[test]
fn prompt_view_closes_when_the_measurement_showed_tool_access() {
    let measurement = dim_cli_adapters::MeasuredEvidence {
        access: dim_cli_adapters::MeasuredAccess::Granted,
        version: Some("2.1.303".to_string()),
    };
    let closed = prompt_shape_view("claude-code", Some("2.1.303"), Some(&measurement));
    assert!(!closed.printable);
    assert_eq!(closed.reason, Some("tool_access_granted"));
    assert_eq!(closed.evidence, Some("granted"));
    assert_eq!(closed.evidence_version.as_deref(), Some("2.1.303"));
    assert!(!closed.evidence_stale, "ölçüm kurulu sürümü kapsıyor");

    let declared_only = prompt_shape_view("claude-code", Some("2.1.303"), None);
    assert!(declared_only.printable);
    assert_eq!(declared_only.reason, None);
    assert_eq!(declared_only.evidence, None);
    assert!(!declared_only.evidence_stale);
    // F10-T08i: kapı yalnız beyana değil, doğrulanmış komut satırına dayanır.
    assert!(declared_only.argv_verified);
    assert_eq!(
        declared_only.argv_fixture_version.as_deref(),
        Some("2.1.303")
    );
}

/// **F10-T08i:** arayüzün gördüğü istem kapısı, argv fixture'ı kurulu sürümü
/// kapsamıyorsa **kapanır** ve neden `argv_unverified` olarak yazılır.
#[test]
fn prompt_view_closes_when_the_argv_fixture_is_stale_for_the_installed_version() {
    let newer = prompt_shape_view("claude-code", Some("2.1.400 (Claude Code)"), None);
    assert!(!newer.printable);
    assert_eq!(newer.reason, Some("argv_unverified"));
    assert!(!newer.argv_verified);
    assert_eq!(newer.argv_fixture_version.as_deref(), Some("2.1.303"));

    // Kurulu sürüm okunamadıysa fixture doğrulanamaz: kapı kapalı.
    let unknown = prompt_shape_view("claude-code", None, None);
    assert!(!unknown.printable);
    assert_eq!(unknown.reason, Some("argv_unverified"));
    assert!(!unknown.argv_verified);

    // Kurulu sürüm fixture'la aynı: kapı açık.
    let same = prompt_shape_view("claude-code", Some("2.1.303 (Claude Code)"), None);
    assert!(same.printable);
    assert!(same.argv_verified);
}

/// **F10-T08g:** ölçüm başka bir sürümde alındıysa kapı yine temkinli tarafta
/// kapalı kalır, ama arayüz ölçümü kurulu sürüme **yazamaz** (`evidence_stale`).
#[test]
fn stale_evidence_keeps_the_gate_closed_and_is_flagged() {
    let measurement = dim_cli_adapters::MeasuredEvidence {
        access: dim_cli_adapters::MeasuredAccess::Granted,
        version: Some("0.159.2".to_string()),
    };
    let view = prompt_shape_view("codex-cli", Some("0.170.0"), Some(&measurement));
    assert!(!view.printable, "ölçüm yine kapatır (temkinli taraf)");
    assert_eq!(view.reason, Some("tool_access_granted"));
    assert_eq!(view.evidence, Some("granted"));
    assert_eq!(view.evidence_version.as_deref(), Some("0.159.2"));
    assert!(view.evidence_stale, "kurulu sürüm ölçülmedi");

    // Sürüm yazılmamış eski kayıt da hiçbir sürümü kapsamaz.
    let legacy = dim_cli_adapters::MeasuredEvidence {
        access: dim_cli_adapters::MeasuredAccess::Blocked,
        version: None,
    };
    let view = prompt_shape_view("codex-cli", Some("0.170.0"), Some(&legacy));
    assert!(view.evidence_stale);
    assert_eq!(view.evidence_version, None);
}

// ---- Blob temizliği: önce dosya, sonra kayıt (F03/F15 eki) ----

fn blob_test_setup(tag: &str) -> (Database, std::path::PathBuf) {
    let db = Database::open_in_memory(&DatabaseKey::new([42u8; 32])).expect("kasa");
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("dim-blobgc-{tag}-{}-{nanos}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dizin");
    (db, dir)
}

fn age_file(path: &std::path::Path) {
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .expect("aç");
    let age = std::time::Duration::from_secs(
        2 * u64::try_from(dim_storage::DEFAULT_MIN_AGE_SECS).expect("eşik"),
    );
    file.set_modified(std::time::SystemTime::now() - age)
        .expect("damga");
}

/// GC **önce dosyayı** siler: dosya silinemezse kayıt korunur, böylece hiçbir
/// dosya veritabanında izi olmadan diskte kalmaz.
#[test]
fn gc_removes_the_file_before_the_row() {
    let (db, dir) = blob_test_setup("file-first");
    let storage_id = "a".repeat(32);
    db.create_blob_record(&storage_id, 120, "aad")
        .expect("kayıt");
    std::fs::write(dir.join(format!("{storage_id}.blb")), vec![1u8; 120]).expect("yaz");

    let view = gc_vault_blobs(&db, &dir, false).expect("gc");
    assert_eq!(view.deleted.len(), 1);
    assert_eq!(view.freed_bytes, 120);
    assert!(view.blocked.is_empty());
    assert!(!dir.join(format!("{storage_id}.blb")).exists());
    assert!(!db.file_has_blob_record(&storage_id).expect("kayıt"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn gc_keeps_the_row_when_the_file_cannot_be_removed() {
    let (db, dir) = blob_test_setup("blocked");
    let storage_id = "b".repeat(32);
    db.create_blob_record(&storage_id, 50, "aad")
        .expect("kayıt");
    // Son yol bir **dizin**: `remove_file` başarısız olur.
    std::fs::create_dir(dir.join(format!("{storage_id}.blb"))).expect("dizin");

    let view = gc_vault_blobs(&db, &dir, false).expect("gc");
    assert!(view.deleted.is_empty());
    assert_eq!(view.blocked.len(), 1);
    assert!(
        db.file_has_blob_record(&storage_id).expect("kayıt"),
        "kayıt korunmalı: sonraki deneme yine aday olsun"
    );
    assert_eq!(db.orphan_blob_candidates().expect("aday").len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn gc_reports_a_missing_file_and_drops_the_row() {
    let (db, dir) = blob_test_setup("missing");
    let storage_id = "c".repeat(32);
    db.create_blob_record(&storage_id, 20, "aad")
        .expect("kayıt");

    let view = gc_vault_blobs(&db, &dir, false).expect("gc");
    assert_eq!(view.missing_files.len(), 1);
    assert!(view.missing_files[0].contains("dosya yok"));
    // Diskte veri yok; kayıt tutulmaz ama sessizce de geçilmez.
    assert!(!db.file_has_blob_record(&storage_id).expect("kayıt"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Disk tarafı: kaydı olmayan dosya görünür, yaş eşiğinden yeni olan korunur,
/// silme yalnız kanıtlı artığa dokunur.
#[test]
fn disk_view_shows_orphans_and_sweeps_only_them() {
    let (db, dir) = blob_test_setup("disk");
    let listed = "d".repeat(32);
    db.create_blob_record(&listed, 10, "aad").expect("kayıt");
    std::fs::write(dir.join(format!("{listed}.blb")), vec![0u8; 10]).expect("yaz");
    let orphan = "e".repeat(32);
    std::fs::write(dir.join(format!("{orphan}.blb")), vec![0u8; 30]).expect("yaz");
    age_file(&dir.join(format!("{listed}.blb")));
    age_file(&dir.join(format!("{orphan}.blb")));
    // Genç dosya: aday değil.
    let young = "f".repeat(32);
    std::fs::write(dir.join(format!("{young}.blb")), vec![0u8; 5]).expect("yaz");

    let scan = blob_disk_view(&db, &dir, true).expect("tarama");
    assert!(scan.dir_present);
    assert_eq!(scan.listed_files, 1);
    assert_eq!(scan.unlisted_total, 1);
    assert_eq!(scan.young_protected, 1);
    assert_eq!(scan.min_age_seconds, dim_storage::DEFAULT_MIN_AGE_SECS);
    assert!(scan.removed.is_empty());

    let real = blob_disk_view(&db, &dir, false).expect("sil");
    assert_eq!(real.removed.len(), 1);
    assert_eq!(real.freed_bytes, 30);
    assert!(dir.join(format!("{listed}.blb")).exists());
    assert!(dir.join(format!("{young}.blb")).exists());
    assert!(!dir.join(format!("{orphan}.blb")).exists());
    // Disk temizliği kayıtlara dokunmaz.
    assert!(db.file_has_blob_record(&listed).expect("kayıt"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Silme **izin** yüzünden düşerse kayıt korunur ve neden raporlanır: aksi
/// hâlde dosya diskte kalır, kaydı düşer ve hiçbir envanter onu göremez.
///
/// `chmod` senaryosu root'ta kurulamaz (root izin kapısını atlar); o durumda
/// test erken döner — sessizce "geçti" demez, gerekçeyi yazar.
#[cfg(unix)]
#[test]
fn gc_reports_a_file_that_cannot_be_removed_because_of_permissions() {
    use std::os::unix::fs::PermissionsExt;

    let (db, dir) = blob_test_setup("perm");
    let storage_id = "e".repeat(32);
    db.create_blob_record(&storage_id, 10, "aad")
        .expect("kayıt");
    std::fs::write(dir.join(format!("{storage_id}.blb")), vec![0u8; 10]).expect("yaz");
    let probe = dir.join("probe.bin");
    std::fs::write(&probe, b"x").expect("yaz");

    let original = std::fs::metadata(&dir).expect("meta").permissions();
    let mut locked = original.clone();
    locked.set_mode(0o555);
    std::fs::set_permissions(&dir, locked).expect("chmod");

    // Root ise silme başarılı olur: senaryo kurulamaz.
    if std::fs::remove_file(&probe).is_ok() {
        std::fs::set_permissions(&dir, original).expect("geri");
        eprintln!("root: izin senaryosu kurulamadı, test ölçüm yapmadı");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    }

    let view = gc_vault_blobs(&db, &dir, false).expect("gc");
    std::fs::set_permissions(&dir, original).expect("geri");

    assert!(
        view.deleted.is_empty(),
        "silinemediği hâlde silindi sayıldı"
    );
    assert_eq!(view.blocked.len(), 1);
    assert!(
        db.file_has_blob_record(&storage_id).expect("kayıt"),
        "kayıt korunmalı: dosya diskte, izi veritabanında kalmalı"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// **F12-T06 genişletmesi 3:** künye listesiyle eşleşmeyen dosyalar sayılır;
/// liste verilmeyen (`None`) ya da eşleştirme aşamasına gelmeden düşen
/// dosyalar sayıya katılmaz — rapor abartılmaz.
#[test]
fn manifest_unmatched_count_counts_only_confirmed_misses() {
    let item = |file_name: &str, manifest_matched: Option<bool>| BulkImportItemView {
        file_name: file_name.to_string(),
        outcome: "created".into(),
        precedent_id: Some("p".into()),
        version_id: None,
        body_hash: Some("h".into()),
        char_count: 1,
        needs_review: false,
        manifest_matched,
        manifest_ambiguous: false,
        code: None,
        message: None,
    };
    let items = vec![
        item("eslesen.pdf", Some(true)),
        item("yeni.pdf", Some(false)),
        item("hata.pdf", None),
        item("baska.pdf", Some(false)),
    ];
    assert_eq!(manifest_unmatched_count(&items), 2);
    assert_eq!(manifest_unmatched_count(&[]), 0);
    // Liste hiç verilmediyse bütün bayraklar `None`: sayı sıfır kalır.
    let no_manifest = vec![item("a.pdf", None), item("b.pdf", None)];
    assert_eq!(manifest_unmatched_count(&no_manifest), 0);
}

/// Rapor adı **dosya adıdır**, yol değil: künye listesi eşleşmesi de bu adla
/// yapılır; yol ayırıcısı rapora sızmaz.
#[test]
fn selected_file_name_strips_paths() {
    assert_eq!(selected_file_name("/tmp/a/b.pdf"), "b.pdf");
    assert_eq!(selected_file_name("karar.pdf"), "karar.pdf");
    // Yol çözülemezse sessiz boş ad yerine sabit ad.
    assert_eq!(selected_file_name(""), "belge");
}
