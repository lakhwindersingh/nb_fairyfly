mod api;

use axum::{
    http::{header, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Router,
};

const PORTAL_HTML: &str = include_str!("../assets/index.html");
const PORTAL_CSS: &str = include_str!("../assets/portal.css");
const PORTAL_JS: &str = include_str!("../assets/portal.js");

pub fn create_router() -> Router {
    Router::new()
        .route("/", get(index_handler))
        .route("/app", get(index_handler))
        .route("/dashboard", get(index_handler))
        .route("/capabilities", get(index_handler))
        .route("/reports/multi-agentic-comparison", get(index_handler))
        .route("/static/portal.css", get(css_handler))
        .route("/static/portal.js", get(js_handler))
        .route("/health", get(api::health_handler))
        .route("/api/health", get(api::health_handler))
        .route("/api/portal/overview", get(api::overview_handler))
        .route("/api/commercial/tiers", get(api::tiers_handler))
        .route("/api/observability/workflows", get(api::workflows_handler))
        .route("/api/plan/dag", get(api::plan_dag_handler))
        .route("/api/plan/audit-headers", get(api::plan_audit_headers_handler))
        .route("/api/rulesync/status", get(api::rulesync_status_handler))
        .route("/api/tokens/summary", get(api::tokens_summary_handler))
        .route("/api/drift/parity", get(api::drift_parity_handler))
        .route("/api/merkle/epochs", get(api::merkle_epochs_handler))
        .route("/api/capabilities", get(api::capabilities_handler))
        .route("/api/comparatives", get(api::comparatives_handler))
        .route(
            "/api/reports/multi-agentic-comparison",
            get(api::multi_agentic_report_handler),
        )
        .route("/api/security/pii-mask", post(api::pii_mask_handler))
}

async fn index_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        PORTAL_HTML,
    )
}

async fn css_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        PORTAL_CSS,
    )
}

async fn js_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        )],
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
            "/api/portal/overview",
            "/api/tokens/summary",
            "/api/drift/parity",
            "/api/merkle/epochs",
            "/api/observability/workflows",
            "/api/capabilities",
            "/api/comparatives",
            "/api/reports/multi-agentic-comparison",
            "/capabilities",
            "/reports/multi-agentic-comparison",
        ] {
            let response = app
                .clone()
                .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK, "failed on {uri}");
        }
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
}
