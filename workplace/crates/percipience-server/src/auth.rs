use crate::state::AppState;
use axum::{
    extract::State,
    http::{header, HeaderMap, StatusCode},
    Json,
};
use chrono::Utc;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwtClaims {
    pub sub: String,
    pub tenant_id: String,
    pub role: String, // "tenant_admin" | "tenant_operator" | "platform_admin"
    pub iss: String,
    pub iat: i64,
    pub exp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthContext {
    pub authenticated: bool,
    pub sub: String,
    pub tenant_id: Option<String>,
    pub role: String,
}

#[derive(Deserialize)]
pub struct IssueTokenRequest {
    pub sub: String,
    pub tenant_id: String,
    #[serde(default = "default_role")]
    pub role: String,
    #[serde(default = "default_ttl")]
    pub ttl_seconds: i64,
}

fn default_role() -> String {
    "tenant_admin".to_string()
}

fn default_ttl() -> i64 {
    3600
}

pub fn is_strict_auth_mode() -> bool {
    std::env::var("PERCIPIENCE_AUTH_MODE")
        .map(|v| v.trim().eq_ignore_ascii_case("strict"))
        .unwrap_or(false)
}

fn b64url_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity((input.len() * 4).div_ceil(3));
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;
        out.push(TABLE[b0 >> 2] as char);
        out.push(TABLE[((b0 & 0x03) << 4) | (b1 >> 4)] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((b1 & 0x0f) << 2) | (b2 >> 6)] as char);
        }
        if chunk.len() > 2 {
            out.push(TABLE[b2 & 0x3f] as char);
        }
    }
    out
}

fn b64url_decode(input: &str) -> Result<Vec<u8>, &'static str> {
    let val = |c: u8| -> Result<u8, &'static str> {
        match c {
            b'A'..=b'Z' => Ok(c - b'A'),
            b'a'..=b'z' => Ok(c - b'a' + 26),
            b'0'..=b'9' => Ok(c - b'0' + 52),
            b'-' => Ok(62),
            b'_' => Ok(63),
            _ => Err("INVALID_BASE64URL"),
        }
    };
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity((bytes.len() * 3) / 4);
    for chunk in bytes.chunks(4) {
        if chunk.len() < 2 {
            return Err("INVALID_BASE64URL");
        }
        let v0 = val(chunk[0])?;
        let v1 = val(chunk[1])?;
        out.push((v0 << 2) | (v1 >> 4));
        if chunk.len() > 2 {
            let v2 = val(chunk[2])?;
            out.push(((v1 & 0x0f) << 4) | (v2 >> 2));
            if chunk.len() > 3 {
                let v3 = val(chunk[3])?;
                out.push(((v2 & 0x03) << 6) | v3);
            }
        }
    }
    Ok(out)
}

fn auth_secret(state: &AppState) -> String {
    std::env::var("PERCIPIENCE_AUTH_SECRET").unwrap_or_else(|_| state.config.hmac_secret.clone())
}

pub fn sign_jwt(state: &AppState, claims: &JwtClaims) -> String {
    let header_b64 = b64url_encode(br#"{"alg":"HS256","typ":"JWT"}"#);
    let payload_bytes = serde_json::to_vec(claims).unwrap_or_default();
    let payload_b64 = b64url_encode(&payload_bytes);
    let signing_input = format!("{header_b64}.{payload_b64}");

    let secret = auth_secret(state);
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key length");
    mac.update(signing_input.as_bytes());
    let sig_b64 = b64url_encode(&mac.finalize().into_bytes());
    format!("{signing_input}.{sig_b64}")
}

pub fn verify_jwt(state: &AppState, token: &str) -> Result<JwtClaims, &'static str> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err("MALFORMED_JWT");
    }
    let signing_input = format!("{}.{}", parts[0], parts[1]);
    let secret = auth_secret(state);
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key length");
    mac.update(signing_input.as_bytes());
    let expected_sig = b64url_encode(&mac.finalize().into_bytes());
    if expected_sig != parts[2] {
        return Err("INVALID_JWT_SIGNATURE");
    }
    let payload_bytes = b64url_decode(parts[1])?;
    let claims: JwtClaims = serde_json::from_slice(&payload_bytes).map_err(|_| "INVALID_CLAIMS")?;
    if claims.exp <= Utc::now().timestamp() {
        return Err("TOKEN_EXPIRED");
    }
    Ok(claims)
}

/// Validates Bearer JWT (or enforces strict mode) and resolves the effective tenant scope.
pub fn authorize_tenant(
    state: &AppState,
    headers: &HeaderMap,
    requested_tenant: Option<&str>,
) -> Result<(AuthContext, Option<String>), (StatusCode, Json<Value>)> {
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer ").or_else(|| s.strip_prefix("bearer ")))
        .map(|s| s.trim());

    if let Some(token) = bearer {
        let claims = verify_jwt(state, token).map_err(|code| {
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error": code })),
            )
        })?;
        let is_platform_admin = claims.role == "platform_admin";
        if let Some(req_tid) = requested_tenant.filter(|t| !t.is_empty()) {
            if !is_platform_admin && req_tid != claims.tenant_id {
                return Err((
                    StatusCode::FORBIDDEN,
                    Json(json!({
                        "error": "TENANT_ISOLATION_VIOLATION",
                        "detail": "Token is not authorized for requested tenant_id"
                    })),
                ));
            }
            return Ok((
                AuthContext {
                    authenticated: true,
                    sub: claims.sub,
                    tenant_id: Some(claims.tenant_id),
                    role: claims.role,
                },
                Some(req_tid.to_string()),
            ));
        }
        let scoped = if is_platform_admin {
            None
        } else {
            Some(claims.tenant_id.clone())
        };
        return Ok((
            AuthContext {
                authenticated: true,
                sub: claims.sub,
                tenant_id: Some(claims.tenant_id),
                role: claims.role,
            },
            scoped,
        ));
    }

    if is_strict_auth_mode() {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({
                "error": "AUTHENTICATION_REQUIRED",
                "detail": "Provide Authorization: Bearer <jwt> when PERCIPIENCE_AUTH_MODE=strict"
            })),
        ));
    }

    Ok((
        AuthContext {
            authenticated: false,
            sub: "anonymous-local".to_string(),
            tenant_id: requested_tenant.filter(|t| !t.is_empty()).map(str::to_string),
            role: "platform_admin".to_string(),
        },
        requested_tenant.filter(|t| !t.is_empty()).map(str::to_string),
    ))
}

/// Strict authentication gate for protected SaaS onboarding, payment, and license endpoints.
/// Always requires a valid Bearer JWT regardless of `PERCIPIENCE_AUTH_MODE`.
pub fn require_authenticated_user(
    state: &AppState,
    headers: &HeaderMap,
    requested_tenant: Option<&str>,
) -> Result<AuthContext, (StatusCode, Json<Value>)> {
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer ").or_else(|| s.strip_prefix("bearer ")))
        .map(|s| s.trim())
        .ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({
                "error": "AUTH_REQUIRED",
                "detail": "Sign in via POST /api/auth/token and supply Authorization: Bearer <jwt>"
            })),
        )
    })?;
    let claims = verify_jwt(state, token).map_err(|code| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": code })),
        )
    })?;
    if let Some(req_tid) = requested_tenant {
        if !req_tid.is_empty()
            && claims.role != "platform_admin"
            && claims.tenant_id != "*"
            && claims.tenant_id != req_tid
        {
            return Err((
                StatusCode::FORBIDDEN,
                Json(json!({
                    "error": "TENANT_ISOLATION_VIOLATION",
                    "detail": format!("Token tenant '{}' cannot access '{}'", claims.tenant_id, req_tid)
                })),
            ));
        }
    }
    Ok(AuthContext {
        authenticated: true,
        sub: claims.sub,
        tenant_id: Some(claims.tenant_id),
        role: claims.role,
    })
}

pub async fn issue_token_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<IssueTokenRequest>,
) -> (StatusCode, Json<Value>) {
    if let Ok(admin_secret) = std::env::var("PERCIPIENCE_ADMIN_SECRET") {
        let supplied = headers
            .get("x-percipience-admin-secret")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if supplied != admin_secret {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error": "INVALID_ADMIN_SECRET" })),
            );
        }
    }

    let now = Utc::now().timestamp();
    let ttl = req.ttl_seconds.clamp(60, 86400 * 7);
    let claims = JwtClaims {
        sub: req.sub,
        tenant_id: req.tenant_id,
        role: req.role,
        iss: "percipience-control-center".to_string(),
        iat: now,
        exp: now + ttl,
    };
    let token = sign_jwt(&state, &claims);
    state.record_event(
        "auth",
        "token_issued",
        format!("Issued JWT for sub='{}' tenant='{}' role='{}'", claims.sub, claims.tenant_id, claims.role),
    );
    (
        StatusCode::CREATED,
        Json(json!({
            "token_type": "Bearer",
            "access_token": token,
            "expires_in": ttl,
            "claims": claims,
        })),
    )
}

pub async fn session_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> (StatusCode, Json<Value>) {
    match authorize_tenant(&state, &headers, None) {
        Ok((ctx, _)) => (
            StatusCode::OK,
            Json(json!({
                "auth_mode": if is_strict_auth_mode() { "strict" } else { "optional" },
                "session": ctx,
            })),
        ),
        Err(err) => err,
    }
}
