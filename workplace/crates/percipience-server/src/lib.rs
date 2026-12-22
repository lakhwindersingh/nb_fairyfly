mod api;
pub mod auth;
#[cfg(feature = "control-center")]
pub mod control_center;
#[cfg(feature = "local")]
pub mod local;
#[cfg(feature = "saas")]
pub mod saas;
pub mod state;
pub mod storage;

use axum::{
    http::{header, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Router,
};
pub use state::{AppState, PortalConfig, PortalMode};

const PORTAL_HTML: &str = include_str!("../assets/index.html");
const PORTAL_CSS: &str = include_str!("../assets/portal.css");
const PORTAL_JS: &str = include_str!("../assets/portal.js");

/// Returns the portal variants compiled into this binary.
pub fn enabled_variants() -> Vec<&'static str> {
    let mut out = Vec::new();
    if cfg!(feature = "local") {
        out.push("local");
    }
    if cfg!(feature = "control-center") {
        out.push("control-center");
    }
    if cfg!(feature = "saas") {
        out.push("saas");
    }
    out
}

pub fn create_router() -> Router {
    create_router_with_config(PortalConfig::default())
}

pub fn create_router_with_config(config: PortalConfig) -> Router {
    let mode = config.mode;
    let state = AppState::new(config);

    let mut router = Router::new()
        .route("/", get(index_handler))
        .route("/app", get(index_handler))
        .route("/dashboard", get(index_handler))
        .route("/static/portal.css", get(css_handler))
        .route("/static/portal.js", get(js_handler))
        .route("/health", get(api::health_handler))
        .route("/api/health", get(api::health_handler))
        .route("/api/portal/mode", get(api::mode_handler))
        .route("/api/portal/overview", get(api::overview_handler))
        .route("/api/auth/token", post(auth::issue_token_handler))
        .route("/api/auth/session", get(auth::session_handler))
        .route("/api/events", get(api::events_handler))
        .route("/api/commercial/tiers", get(api::tiers_handler))
        .route("/api/observability/workflows", get(api::workflows_handler))
        .route("/api/plan/dag", get(api::plan_dag_handler))
        .route("/api/plan/audit-headers", get(api::plan_audit_headers_handler))
        .route("/api/plan/evaluate", get(api::plan_evaluate_handler))
        .route("/api/rulesync/status", get(api::rulesync_status_handler))
        .route("/api/tokens/summary", get(api::tokens_summary_handler))
        .route("/api/drift/parity", get(api::drift_parity_handler))
        .route("/api/merkle/epochs", get(api::merkle_epochs_handler))
        .route("/api/security/pii-mask", post(api::pii_mask_handler));

    #[cfg(feature = "local")]
    if mode.includes_local() {
        if let Some(ref lic_path) = state.config.license_file {
            let _ = local::load_license_file(&state, std::path::Path::new(lic_path));
        }
        local::spawn_heartbeat_loop(state.clone());
        router = router
            .route("/workspace", get(index_handler))
            .route("/api/workspace/status", get(local::workspace_status_handler))
            .route("/api/workspace/license/upload", post(local::upload_license_handler))
            .route("/api/workspace/heartbeat/emit", post(local::emit_heartbeat_handler))
            .route("/api/workspace/remote/gate", post(local::remote_gate_handler))
            .route("/api/workspace/remote/rulesync", post(local::remote_rulesync_handler))
            .route("/api/workspace/remote/quarantine", post(local::remote_quarantine_handler))
            .route("/api/workspace/remote/worktree", post(local::remote_worktree_handler));
    }

    #[cfg(feature = "control-center")]
    if mode.includes_control_center() {
        if let Some(ref store) = state.store {
            store.load_all(&state);
        }
        if let Ok(dir) = std::env::var("PERCIPIENCE_LICENSE_DIR") {
            let p = std::path::Path::new(&dir);
            if p.is_dir() {
                control_center::load_licenses_from_dir(&state, p);
            }
        }
        router = router
            .route("/control-center", get(index_handler))
            .route("/api/fleet/heartbeat", post(control_center::fleet_heartbeat_handler))
            .route("/api/fleet/nodes", get(control_center::fleet_nodes_handler))
            .route("/api/fleet/compliance", get(control_center::fleet_compliance_handler))
            .route("/api/fleet/dispatch", post(control_center::fleet_dispatch_handler))
            .route(
                "/api/control-center/license/import",
                post(control_center::import_license_handler),
            )
            .route(
                "/api/control-center/licenses",
                get(control_center::list_imported_licenses_handler),
            );
    }

    #[cfg(feature = "saas")]
    if mode.includes_saas() {
        router = router
            .route("/compare", get(index_handler))
            .route("/get-started", get(index_handler))
            .route("/reports/multi-agentic-comparison", get(index_handler))
            .route("/onboarding", get(index_handler))
            .route("/api/comparatives", get(saas::comparatives_handler))
            .route(
                "/api/reports/multi-agentic-comparison",
                get(saas::multi_agentic_report_handler),
            )
            .route("/api/saas/auth/register", post(saas::register_user_handler))
            .route("/api/saas/auth/login", post(saas::login_user_handler))
            .route("/api/saas/accounts", get(saas::list_accounts_handler))
            .route("/api/saas/accounts", post(saas::create_account_handler))
            .route(
                "/api/saas/payments/checkout",
                post(saas::checkout_payment_handler),
            )
            .route(
                "/api/saas/payments/confirm",
                post(saas::confirm_payment_handler),
            )
            .route(
                "/api/saas/payments/status",
                get(saas::list_payments_handler),
            )
            .route(
                "/api/saas/subscriptions",
                get(saas::list_subscriptions_handler),
            )
            .route(
                "/api/saas/subscriptions",
                post(saas::create_or_update_subscription_handler),
            )
            .route(
                "/api/saas/subscriptions/cancel",
                post(saas::cancel_subscription_handler),
            )
            .route("/api/saas/licenses/status", get(saas::list_licenses_handler))
            .route("/api/saas/licenses/mint", post(saas::mint_license_handler))
            .route("/api/saas/licenses/revoke", post(saas::revoke_license_handler))
            .route("/api/saas/public-key", get(saas::public_key_handler))
            .route(
                "/api/saas/downloads/intellij-plugin",
                get(saas::download_intellij_plugin_handler),
            )
            .route(
                "/api/saas/downloads/vscode-extension",
                get(saas::download_vscode_extension_handler),
            );
    }

    #[cfg(any(feature = "control-center", feature = "saas"))]
    if mode.includes_control_center() || mode.includes_saas() {
        router = router
            .route("/capabilities", get(index_handler))
            .route("/api/capabilities", get(api::capabilities_handler))
            .route("/compliance-docs", get(index_handler))
            .route(
                "/api/compliance/documentation",
                get(api::compliance_documentation_handler),
            )
            .route(
                "/api/compliance/documentation/markdown",
                get(api::compliance_documentation_markdown_handler),
            );
    }

    router.with_state(state)
}

async fn index_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        PORTAL_HTML,
    )
}

async fn css_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        PORTAL_CSS,
    )
}

async fn js_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            ),
            (header::CACHE_CONTROL, "no-store"),
        ],
        PORTAL_JS,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{to_bytes, Body};
    use axum::http::Request;
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_portal_html_and_static_assets() {
        let app = create_router();

        for (uri, expected_ct, needle) in [
            ("/", "text/html", "Percipience Portal"),
            ("/dashboard", "text/html", "data-surface=\"showcase\""),
            ("/static/portal.css", "text/css", "@container style"),
            ("/static/portal.js", "application/javascript", "requestAnimationFrame"),
        ] {
            let res = app
                .clone()
                .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK, "failed for {uri}");
            let ct = res
                .headers()
                .get(header::CONTENT_TYPE)
                .unwrap()
                .to_str()
                .unwrap();
            assert!(ct.contains(expected_ct), "{uri} content-type={ct}");
            let body = String::from_utf8(
                to_bytes(res.into_body(), usize::MAX).await.unwrap().to_vec(),
            )
            .unwrap();
            assert!(body.contains(needle), "{uri} missing {needle}");
        }
    }

    #[tokio::test]
    async fn test_health_endpoint() {
        let app = create_router();
        let response = app
            .oneshot(Request::builder().uri("/health").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_tiers_and_overview_endpoints() {
        let app = create_router();
        for uri in [
            "/api/commercial/tiers",
            "/api/portal/mode",
            "/api/portal/overview",
            "/api/tokens/summary",
            "/api/drift/parity",
            "/api/merkle/epochs",
            "/api/observability/workflows",
        ] {
            let response = app
                .clone()
                .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK, "failed on {uri}");
        }
    }

    #[cfg(feature = "local")]
    #[tokio::test]
    async fn test_local_mode_excludes_control_center_and_saas_routes() {
        let app = create_router_with_config(PortalConfig {
            mode: PortalMode::Local,
            ..Default::default()
        });

        let ok_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/workspace/status")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ok_res.status(), StatusCode::OK);

        // (b) control-center and (c) saas routes must NOT be mounted in local mode
        for forbidden in ["/api/fleet/nodes", "/api/saas/accounts", "/api/capabilities"] {
            let res = app
                .clone()
                .oneshot(Request::builder().uri(forbidden).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::NOT_FOUND, "expected 404 for {forbidden}");
        }
    }

    #[cfg(feature = "control-center")]
    #[tokio::test]
    async fn test_control_center_heartbeat_and_pull_command_dispatch() {
        let app = create_router_with_config(PortalConfig {
            mode: PortalMode::ControlCenter,
            ..Default::default()
        });

        // 1. Dispatch command for node-alpha
        let dispatch = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/fleet/dispatch")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        r#"{"target_node_id":"node-alpha","action":"gate","args":{}}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(dispatch.status(), StatusCode::ACCEPTED);

        // 2. Heartbeat from node-alpha ingests node AND receives the queued command
        let hb = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/fleet/heartbeat")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        r#"{"node_id":"node-alpha","hostname":"macbook","timestamp":"2026-12-14T19:00:00Z","cpu_load_pct":10.0,"mem_used_mb":512,"active_worktrees":2,"tokens_saved_delta":1500,"gross_savings_usd_delta":0.0045}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(hb.status(), StatusCode::OK);
        let hb_body = String::from_utf8(
            to_bytes(hb.into_body(), usize::MAX).await.unwrap().to_vec(),
        )
        .unwrap();
        assert!(hb_body.contains("node-alpha"));
        assert!(hb_body.contains("\"action\":\"gate\""));
    }

    #[cfg(feature = "saas")]
    async fn test_issue_jwt(app: &Router, tenant_id: &str, role: &str) -> String {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/auth/token")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        serde_json::json!({ "sub": "test_admin@percipience.dev", "tenant_id": tenant_id, "role": role }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        let v: serde_json::Value =
            serde_json::from_slice(&to_bytes(res.into_body(), usize::MAX).await.unwrap()).unwrap();
        v["access_token"].as_str().unwrap().to_string()
    }

    #[cfg(feature = "saas")]
    async fn test_pay_for_tier(app: &Router, jwt: &str, tenant_id: &str, tier: &str, cycle: &str) -> String {
        let co = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/saas/payments/checkout")
                    .header(header::CONTENT_TYPE, "application/json")
                    .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
                    .body(Body::from(
                        serde_json::json!({ "tenant_id": tenant_id, "payer_email": "billing@acme.io", "tier": tier, "billing_cycle": cycle }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(co.status(), StatusCode::CREATED);
        let co_v: serde_json::Value =
            serde_json::from_slice(&to_bytes(co.into_body(), usize::MAX).await.unwrap()).unwrap();
        let pid = co_v["payment"]["payment_id"].as_str().unwrap().to_string();
        let cf = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/saas/payments/confirm")
                    .header(header::CONTENT_TYPE, "application/json")
                    .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
                    .body(Body::from(
                        serde_json::json!({ "payment_id": pid, "payment_method_token": "pm_test_visa", "card_last4": "4242" }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(cf.status(), StatusCode::OK);
        pid
    }

    #[cfg(feature = "saas")]
    #[tokio::test]
    async fn test_saas_account_and_license_lifecycle() {
        let app = create_router_with_config(PortalConfig {
            mode: PortalMode::Saas,
            ..Default::default()
        });

        // 1. Unauthenticated onboarding & minting must be rejected (401)
        let unauth = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/saas/accounts")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        r#"{"org_name":"Acme Fintech","admin_email":"ops@acme.io","tier":"enterprise"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

        // 2. Authenticated without payment must be rejected (402 Payment Required)
        let jwt = test_issue_jwt(&app, "*", "platform_admin").await;
        let unpaid = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/saas/accounts")
                    .header(header::CONTENT_TYPE, "application/json")
                    .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
                    .body(Body::from(
                        r#"{"org_name":"Acme Fintech","admin_email":"ops@acme.io","tier":"enterprise"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(unpaid.status(), StatusCode::PAYMENT_REQUIRED);

        // 3. Complete payment gateway checkout + confirm, then onboard & mint
        let payment_id = test_pay_for_tier(&app, &jwt, "tenant_acme_fintech", "enterprise", "monthly").await;
        let acct = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/saas/accounts")
                    .header(header::CONTENT_TYPE, "application/json")
                    .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
                    .body(Body::from(
                        serde_json::json!({"org_name":"Acme Fintech","admin_email":"ops@acme.io","tier":"enterprise","payment_id":payment_id}).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(acct.status(), StatusCode::CREATED);

        let mint = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/saas/licenses/mint")
                    .header(header::CONTENT_TYPE, "application/json")
                    .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
                    .body(Body::from(
                        r#"{"tenant_id":"tenant_acme_fintech","tier":"enterprise"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(mint.status(), StatusCode::CREATED);
    }

    #[cfg(all(feature = "local", feature = "control-center", feature = "saas"))]
    #[tokio::test]
    async fn test_license_binds_node_to_tenant_and_isolates_telemetry() {
        let saas_app = create_router_with_config(PortalConfig {
            mode: PortalMode::Saas,
            ..Default::default()
        });
        let cc_app = create_router_with_config(PortalConfig {
            mode: PortalMode::ControlCenter,
            ..Default::default()
        });
        let node_alpha_app = create_router_with_config(PortalConfig {
            mode: PortalMode::Local,
            node_id: "node-alpha-1".to_string(),
            ..Default::default()
        });

        // 1. (c) Mint licenses for tenant_alpha (free => 1 seat) and tenant_beta (team => 15 seats)
        let jwt = test_issue_jwt(&saas_app, "*", "platform_admin").await;
        let mint_a = saas_app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/saas/licenses/mint")
                    .header(header::CONTENT_TYPE, "application/json")
                    .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
                    .body(Body::from(
                        r#"{"tenant_id":"tenant_alpha","tier":"free","control_center_url":"http://127.0.0.1:3100"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(mint_a.status(), StatusCode::CREATED);
        let lic_a_json: serde_json::Value = serde_json::from_slice(
            &to_bytes(mint_a.into_body(), usize::MAX).await.unwrap(),
        )
        .unwrap();
        let lic_a_str = serde_json::to_string(&lic_a_json["license"]).unwrap();

        let pay_b = test_pay_for_tier(&saas_app, &jwt, "tenant_beta", "team", "monthly").await;
        let mint_b = saas_app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/saas/licenses/mint")
                    .header(header::CONTENT_TYPE, "application/json")
                    .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
                    .body(Body::from(
                        serde_json::json!({"tenant_id":"tenant_beta","tier":"team","control_center_url":"http://127.0.0.1:3100","payment_id":pay_b}).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let lic_b_json: serde_json::Value = serde_json::from_slice(
            &to_bytes(mint_b.into_body(), usize::MAX).await.unwrap(),
        )
        .unwrap();
        let lic_b_str = serde_json::to_string(&lic_b_json["license"]).unwrap();

        // 2. (b) Import both licenses into Control Center
        for lic_body in [&lic_a_str, &lic_b_str] {
            let imp = cc_app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/api/control-center/license/import")
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(lic_body.clone()))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(imp.status(), StatusCode::OK);
        }

        // 3. (a) Upload tenant_alpha license into node-alpha-1 & emit heartbeat
        let up = node_alpha_app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/workspace/license/upload")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(lic_a_str.clone()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(up.status(), StatusCode::OK);

        let hb_res = node_alpha_app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/workspace/heartbeat/emit")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let hb_json: serde_json::Value = serde_json::from_slice(
            &to_bytes(hb_res.into_body(), usize::MAX).await.unwrap(),
        )
        .unwrap();
        assert_eq!(hb_json["packet"]["tenant_id"], "tenant_alpha");
        assert_eq!(hb_json["control_center_url"], "http://127.0.0.1:3100");

        // 4. (b) Ingest node-alpha-1 for tenant_alpha
        let ing_a = cc_app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/fleet/heartbeat")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(serde_json::to_string(&hb_json["packet"]).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ing_a.status(), StatusCode::OK);

        // 5. (b) Attempting a 2nd node on tenant_alpha (free = 1 seat) must be rejected
        let mut second_pkt = hb_json["packet"].clone();
        second_pkt["node_id"] = serde_json::json!("node-alpha-2");
        let ing_a2 = cc_app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/fleet/heartbeat")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(serde_json::to_string(&second_pkt).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ing_a2.status(), StatusCode::FORBIDDEN);

        // 6. (b) Querying tenant_beta must NOT see tenant_alpha's node
        let beta_nodes = cc_app
            .oneshot(
                Request::builder()
                    .uri("/api/fleet/nodes?tenant_id=tenant_beta")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let beta_json: serde_json::Value = serde_json::from_slice(
            &to_bytes(beta_nodes.into_body(), usize::MAX).await.unwrap(),
        )
        .unwrap();
        assert_eq!(beta_json["nodes"].as_array().unwrap().len(), 0);
    }

    #[cfg(feature = "control-center")]
    #[test]
    fn test_load_licenses_from_dir_auto_imports_valid_nblic() {
        let tmp = tempfile::tempdir().unwrap();
        let state = AppState::new(PortalConfig {
            mode: PortalMode::ControlCenter,
            ..Default::default()
        });
        let mut lic = crate::state::MintedLicense {
            license_id: "nblic_dir_test".to_string(),
            tenant_id: "tenant_dir".to_string(),
            tier: "plan_enterprise".to_string(),
            max_seats: 100,
            control_center_url: Some("https://cc.corp.internal".to_string()),
            issued_at: chrono::Utc::now(),
            expires_at: Some(chrono::Utc::now() + chrono::Duration::days(30)),
            revoked: false,
            signing_alg: Some("ed25519".to_string()),
            public_key: None,
            signature: String::new(),
        };
        lic.signature = state.sign_license_ed25519(&lic);
        std::fs::write(
            tmp.path().join("tenant_dir.nblic"),
            serde_json::to_string_pretty(&lic).unwrap(),
        )
        .unwrap();

        let count = control_center::load_licenses_from_dir(&state, tmp.path());
        assert_eq!(count, 1);
        assert_eq!(state.imported_licenses.lock().unwrap().len(), 1);
    }

    #[cfg(all(feature = "control-center", feature = "saas"))]
    #[tokio::test]
    async fn test_control_center_self_heals_attached_license_on_cold_start() {
        let saas_app = create_router_with_config(PortalConfig {
            mode: PortalMode::Saas,
            ..Default::default()
        });
        let cc_app = create_router_with_config(PortalConfig {
            mode: PortalMode::ControlCenter,
            ..Default::default()
        });

        let jwt = test_issue_jwt(&saas_app, "*", "platform_admin").await;
        let pay_cold = test_pay_for_tier(&saas_app, &jwt, "tenant_cold", "enterprise", "yearly").await;
        let mint = saas_app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/saas/licenses/mint")
                    .header(header::CONTENT_TYPE, "application/json")
                    .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
                    .body(Body::from(
                        serde_json::json!({"tenant_id":"tenant_cold","tier":"enterprise","control_center_url":"https://cc.test","payment_id":pay_cold}).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let mint_json: serde_json::Value = serde_json::from_slice(
            &to_bytes(mint.into_body(), usize::MAX).await.unwrap(),
        )
        .unwrap();
        let lic = mint_json["license"].clone();

        // Send heartbeat with attached signed license WITHOUT prior /license/import (simulating cold start)
        let pkt = serde_json::json!({
            "node_id": "node-cold-1",
            "hostname": "localhost",
            "tenant_id": "tenant_cold",
            "license_id": lic["license_id"],
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "cpu_load_pct": 5.0,
            "mem_used_mb": 128,
            "active_worktrees": 1,
            "tokens_saved_delta": 1000,
            "gross_savings_usd_delta": 0.003,
            "license": lic
        });
        let hb = cc_app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/fleet/heartbeat")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(serde_json::to_string(&pkt).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(hb.status(), StatusCode::OK);

        let nodes = cc_app
            .oneshot(
                Request::builder()
                    .uri("/api/fleet/nodes?tenant_id=tenant_cold")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let nodes_json: serde_json::Value = serde_json::from_slice(
            &to_bytes(nodes.into_body(), usize::MAX).await.unwrap(),
        )
        .unwrap();
        assert_eq!(nodes_json["nodes"].as_array().unwrap().len(), 1);
    }

    #[cfg(feature = "control-center")]
    #[tokio::test]
    async fn test_tenant_store_persists_and_reloads_across_restarts() {
        let tmp = tempfile::tempdir().unwrap();
        let store = storage::TenantStore::new(tmp.path().to_path_buf());

        let state1 = AppState::new(PortalConfig {
            mode: PortalMode::ControlCenter,
            ..Default::default()
        })
        .with_store(store.clone());

        let mut lic = crate::state::MintedLicense {
            license_id: "nblic_persist_1".to_string(),
            tenant_id: "tenant_persist".to_string(),
            tier: "plan_enterprise".to_string(),
            max_seats: 25,
            control_center_url: Some("https://cc.test".to_string()),
            issued_at: chrono::Utc::now(),
            expires_at: Some(chrono::Utc::now() + chrono::Duration::days(30)),
            revoked: false,
            signing_alg: Some("ed25519".to_string()),
            public_key: None,
            signature: String::new(),
        };
        lic.signature = state1.sign_license_ed25519(&lic);
        state1.imported_licenses.lock().unwrap().push(lic);
        let _ = state1.fleet.lock().unwrap().ingest_heartbeat(percipience_fleet::HeartbeatPacket {
            node_id: "node-p1".to_string(),
            hostname: "host-p1".to_string(),
            tenant_id: "tenant_persist".to_string(),
            license_id: "nblic_persist_1".to_string(),
            timestamp: chrono::Utc::now(),
            cpu_load_pct: 10.0,
            mem_used_mb: 256,
            active_worktrees: 1,
            tokens_saved_delta: 8888,
            gross_savings_usd_delta: 0.025,
            merkle_commits: 17,
        });
        store.save_tenant(&state1, "tenant_persist").unwrap();

        // Simulate fresh Control Center restart loading from disk
        let state2 = AppState::new(PortalConfig {
            mode: PortalMode::ControlCenter,
            ..Default::default()
        })
        .with_store(store.clone());
        let loaded = store.load_all(&state2);
        assert_eq!(loaded, 1);
        assert_eq!(state2.imported_licenses.lock().unwrap().len(), 1);
        assert_eq!(state2.fleet.lock().unwrap().tenant_node_count("tenant_persist"), 1);
    }

    #[cfg(feature = "control-center")]
    #[tokio::test]
    async fn test_jwt_auth_enforces_tenant_isolation_and_blocks_cross_tenant() {
        let app = create_router_with_config(PortalConfig {
            mode: PortalMode::ControlCenter,
            ..Default::default()
        });

        let tok_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/auth/token")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        r#"{"sub":"alice@acme.io","tenant_id":"tenant_acme","role":"tenant_admin"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(tok_res.status(), StatusCode::CREATED);
        let tok_json: serde_json::Value = serde_json::from_slice(
            &to_bytes(tok_res.into_body(), usize::MAX).await.unwrap(),
        )
        .unwrap();
        let jwt = tok_json["access_token"].as_str().unwrap();

        // Authorized for own tenant
        let own = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/fleet/nodes?tenant_id=tenant_acme")
                    .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(own.status(), StatusCode::OK);

        // Forbidden for another tenant
        let cross = app
            .oneshot(
                Request::builder()
                    .uri("/api/fleet/nodes?tenant_id=tenant_other")
                    .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(cross.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_pii_mask_endpoint() {
        let app = create_router();
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/security/pii-mask")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        r#"{"text":"token ghp_1234567890abcdef1234567890abcdef1234"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = String::from_utf8(
            to_bytes(response.into_body(), usize::MAX).await.unwrap().to_vec(),
        )
        .unwrap();
        assert!(!body.contains("ghp_1234567890abcdef1234567890abcdef1234"));
    }

    #[cfg(feature = "saas")]
    #[tokio::test]
    async fn test_saas_account_and_monthly_yearly_subscriptions() {
        let app = create_router_with_config(PortalConfig {
            mode: PortalMode::Saas,
            ..Default::default()
        });
        let jwt = test_issue_jwt(&app, "*", "platform_admin").await;
        let pay_sub = test_pay_for_tier(&app, &jwt, "tenant_sub_co", "team", "yearly").await;
        let create_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/saas/accounts")
                    .header(header::CONTENT_TYPE, "application/json")
                    .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
                    .body(Body::from(
                        serde_json::json!({"org_name":"Sub Co","admin_email":"billing@sub.io","tier":"team","billing_cycle":"yearly","accepted_compliance_version":"1.0.0","payment_id":pay_sub}).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(create_res.status(), StatusCode::CREATED);
        let create_json: serde_json::Value = serde_json::from_slice(
            &to_bytes(create_res.into_body(), usize::MAX).await.unwrap(),
        )
        .unwrap();
        assert_eq!(create_json["subscription"]["billing_cycle"], "yearly");
        assert_eq!(create_json["subscription"]["annual_discount_pct"], 20);
        assert_eq!(create_json["subscription"]["billed_amount_usd"], 14390.4);
        assert_eq!(create_json["account"]["accepted_compliance_version"], "1.0.0");

        let _pay_biz = test_pay_for_tier(&app, &jwt, "tenant_sub_co", "business", "monthly").await;
        let switch_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/saas/subscriptions")
                    .header(header::CONTENT_TYPE, "application/json")
                    .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
                    .body(Body::from(
                        r#"{"tenant_id":"tenant_sub_co","tier":"business","billing_cycle":"monthly"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(switch_res.status(), StatusCode::OK);
        let switch_json: serde_json::Value = serde_json::from_slice(
            &to_bytes(switch_res.into_body(), usize::MAX).await.unwrap(),
        )
        .unwrap();
        assert_eq!(switch_json["subscription"]["tier"], "plan_business");
        assert_eq!(switch_json["subscription"]["billing_cycle"], "monthly");
        assert_eq!(switch_json["subscription"]["billed_amount_usd"], 4499.0);

        let cancel_res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/saas/subscriptions/cancel")
                    .header(header::CONTENT_TYPE, "application/json")
                    .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
                    .body(Body::from(r#"{"tenant_id":"tenant_sub_co"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(cancel_res.status(), StatusCode::OK);
        let cancel_json: serde_json::Value = serde_json::from_slice(
            &to_bytes(cancel_res.into_body(), usize::MAX).await.unwrap(),
        )
        .unwrap();
        assert_eq!(cancel_json["canceled"], true);
        assert_eq!(cancel_json["subscription"]["status"], "CANCELED");
    }

    #[cfg(feature = "saas")]
    #[tokio::test]
    async fn test_saas_ide_plugin_downloads() {
        let app = create_router_with_config(PortalConfig {
            mode: PortalMode::Saas,
            ..Default::default()
        });
        let ij_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/saas/downloads/intellij-plugin")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ij_res.status(), StatusCode::OK);
        let ij_bytes = to_bytes(ij_res.into_body(), usize::MAX).await.unwrap();
        assert!(ij_bytes.starts_with(b"PK"), "IntelliJ plugin must be a valid ZIP archive");

        let vs_res = app
            .oneshot(
                Request::builder()
                    .uri("/api/saas/downloads/vscode-extension")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(vs_res.status(), StatusCode::OK);
        let vs_bytes = to_bytes(vs_res.into_body(), usize::MAX).await.unwrap();
        assert!(vs_bytes.starts_with(b"PK"), "VS Code extension must be a valid VSIX archive");
    }
}
