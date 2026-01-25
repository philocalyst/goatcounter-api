use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// Goatcounter.APIToken
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct APIToken {
    pub name: Option<String>,
    pub permissions: Option<i64>,
}

/// Represents the source or method of a referral.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RefScheme {
    /// HTTP Referrer header.
    #[serde(rename = "h")]
    HttpHeader,
    /// Generated; e.g., Google domains (google.com, google.nl)
    /// grouped as "Google".
    #[serde(rename = "g")]
    Generated,
    /// Campaign (via query parameter).
    #[serde(rename = "c")]
    Campaign,
    /// Other sources.
    #[serde(rename = "o")]
    Other,
}

/// Goatcounter.HitList
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HitList {
    pub count: Option<i64>,
    pub event: Option<bool>,
    pub max: Option<i64>,
    pub path: Option<String>,
    pub path_id: Option<i64>,
    pub ref_scheme: Option<RefScheme>,
    pub stats: Option<Vec<HitListStat>>,
    pub title: Option<String>,
}

/// Goatcounter.HitListStat
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HitListStat {
    pub daily: Option<i64>,
    pub day: Option<NaiveDate>,
    pub hourly: Option<Vec<i64>>,
}

/// Goatcounter.HitStat
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HitStat {
    pub count: Option<i64>,
    pub id: Option<String>,
    pub name: Option<String>,
    pub ref_scheme: Option<RefScheme>,
}

/// Goatcounter.Path
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Path {
    pub event: Option<bool>,
    pub id: Option<i64>,
    pub path: Option<String>,
    pub title: Option<String>,
}

/// Goatcounter.Site
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Site {
    pub cname: Option<String>,
    pub cname_setup_at: Option<DateTime<Utc>>,
    pub code: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub first_hit_at: Option<DateTime<Utc>>,
    pub id: Option<i64>,
    pub link_domain: Option<String>,
    pub parent: Option<i64>,
    pub received_data: Option<bool>,
    pub setttings: Option<SiteSettings>,
    pub state: Option<String>,
    pub updated_at: Option<DateTime<Utc>>,
    pub user_defaults: Option<UserSettings>,
}

/// Goatcounter.SiteSettings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteSettings {
    pub allow_bosmang: Option<bool>,
    pub allow_counter: Option<bool>,
    pub allow_embed: Option<Vec<String>>,
    pub collect: Option<i64>,
    pub collect_regions: Option<Vec<String>>,
    pub data_retention: Option<i64>,
    pub ignore_ips: Option<Vec<String>>,
    pub public: Option<String>,
    pub secret: Option<String>,
}

/// Goatcounter.User
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub access: Option<serde_json::Value>,
    pub created_at: Option<DateTime<Utc>>,
    pub email: Option<String>,
    pub email_verified: Option<bool>,
    pub id: Option<i64>,
    pub last_report_at: Option<DateTime<Utc>>,
    pub login_at: Option<DateTime<Utc>>,
    pub open_at: Option<DateTime<Utc>>,
    pub reset_at: Option<DateTime<Utc>>,
    pub settings: Option<UserSettings>,
    pub site: Option<i64>,
    pub totp_enabled: Option<bool>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// Goatcounter.UserAccess
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserAccess {}

/// Goatcounter.UserSettings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSettings {
    pub date_format: Option<String>,
    pub email_reports: Option<i64>,
    pub fewer_numbers: Option<bool>,
    pub fewer_numbers_lock_until: Option<DateTime<Utc>>,
    pub language: Option<String>,
    pub number_format: Option<String>,
    pub sunday_starts_week: Option<bool>,
    pub theme: Option<String>,
    pub timezone: Option<Zone>,
    pub twenty_four_hours: Option<bool>,
    pub views: Option<Vec<View>>,
    pub widgets: Option<Vec<Widget>>,
}

/// Goatcounter.View
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct View {
    pub daily: Option<bool>,
    pub filter: Option<String>,
    pub name: Option<String>,
    pub period: Option<String>,
}

/// Goatcounter.Widget
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Widget {}

/// Handlers.APICountRequest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct APICountRequest {
    pub filter: Option<Vec<String>>,
    pub hits: Option<Vec<APICountRequestHit>>,
    pub no_sessions: Option<bool>,
}

/// Handlers.APICountRequestHit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct APICountRequestHit {
    pub bot: Option<i64>,
    pub created_at: Option<DateTime<Utc>>,
    pub event: Option<bool>,
    pub ip: Option<String>,
    pub location: Option<String>,
    pub path: String,
    pub query: Option<String>,
    #[serde(rename = "ref")]
    pub r#ref: Option<String>,
    pub session: Option<String>,
    pub size: Option<Vec<f64>>,
    pub title: Option<String>,
    pub user_agent: Option<String>,
}

/// Handlers.apiCountTotalResponse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiCountTotalResponse {
    pub stats: Option<Vec<HitListStat>>,
    pub total: Option<i64>,
    pub total_events: Option<i64>,
    pub total_utc: Option<i64>,
}

/// Handlers.apiError
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiError {
    pub error: Option<String>,
    pub errors: Option<serde_json::Value>,
}

/// Handlers.apiExportRequest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiExportRequest {
    pub start_from_hit_id: Option<i64>,
}

/// Handlers.apiHitsResponse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiHitsResponse {
    pub hits: Option<Vec<HitList>>,
    pub more: Option<bool>,
    pub total: Option<i64>,
}

/// Handlers.apiPathsResponse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiPathsResponse {
    pub more: Option<bool>,
    pub paths: Option<Vec<Path>>,
}

/// Handlers.apiRefsResponse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiRefsResponse {
    pub more: Option<bool>,
    pub refs: Option<Vec<HitStat>>,
}

/// Handlers.apiSiteUpdateRequest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiSiteUpdateRequest {
    pub cname: Option<String>,
    pub link_domain: Option<String>,
    pub settings: Option<SiteSettings>,
}

/// Handlers.apiSitesResponse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiSitesResponse {
    pub sites: Option<Vec<Site>>,
}

/// Handlers.apiStatsResponse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiStatsResponse {
    pub more: Option<bool>,
    pub stats: Option<Vec<HitStat>>,
}

/// Handlers.authError
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthError {
    #[serde(rename = "Error")]
    pub error: Option<String>,
}

/// Handlers.meResponse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeResponse {
    pub token: Option<APIToken>,
    pub user: Option<User>,
}

/// Tz.Zone
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Zone {
    #[serde(rename = "Abbr")]
    pub abbr: Option<Vec<String>>,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
    #[serde(rename = "CountryCode")]
    pub country_code: Option<String>,
    #[serde(rename = "CountryName")]
    pub country_name: Option<String>,
    #[serde(rename = "Zone")]
    pub zone: Option<String>,
}

/// V2.Export
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Export {
    pub created_at: Option<DateTime<Utc>>,
    pub error: Option<String>,
    pub finished_at: Option<DateTime<Utc>>,
    pub hash: Option<String>,
    pub id: Option<i64>,
    pub last_hit_id: Option<i64>,
    pub num_rows: Option<i64>,
    pub site_id: Option<i64>,
    pub size: Option<String>,
    pub start_from_hit_id: Option<i64>,
}
