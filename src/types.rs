use jiff::civil::{Date, DateTime};
use serde::{Deserialize, Serialize};
use typed_builder::TypedBuilder;

use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue};

pub struct GoatCounterClient {
    client: reqwest::Client,
    base_url: String,
}

impl GoatCounterClient {
    pub fn new(site_code: &str, token: &str) -> Self {
        let mut headers = HeaderMap::new();
        let auth_val = format!("Bearer {}", token);
        headers.insert(AUTHORIZATION, HeaderValue::from_str(&auth_val).unwrap());
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        Self {
            client: reqwest::Client::builder()
                .default_headers(headers)
                .build()
                .unwrap(),
            base_url: format!("https://{}.goatcounter.com/api/v0", site_code),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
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

/// Statistics for a specific path.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HitList {
    /// Number of visitors for the selected date range.
    pub count: i64,
    /// Is this an event?
    pub event: bool,
    /// Highest visitors per hour or day (depending on "daily" parameter).
    pub max: Option<i64>,
    /// Path name (e.g. /hello.html).
    pub path: String,
    /// Internal path ID.
    pub path_id: i64,
    /// Referral scheme (only set when retrieving referrals).
    pub ref_scheme: Option<RefScheme>,
    /// Statistics broken down by day and hour.
    pub stats: Vec<HitListStat>,
    /// Page title.
    pub title: Option<String>,
}

/// Daily and hourly statistics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HitListStat {
    /// Total visitors for this day.
    pub daily: i64,
    /// The date these statistics are for.
    pub day: Date,
    /// Visitors per hour (24 entries).
    pub hourly: Option<Vec<i64>>,
}

/// General hit statistics for categories like browsers or locations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HitStat {
    /// Number of visitors.
    pub count: i64,
    /// ID for selecting more details.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Referral scheme.
    pub ref_scheme: Option<RefScheme>,
}

/// Represents a tracked path or event name.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Path {
    pub event: bool,
    pub id: i64,
    pub path: String,
    pub title: Option<String>,
}

/// A GoatCounter site instance.
#[derive(Debug, Clone, Serialize, Deserialize, TypedBuilder)]
pub struct Site {
    /// Custom domain (e.g., stats.example.com).
    #[builder(default, setter(into, strip_option))]
    pub cname: Option<String>,
    pub cname_setup_at: Option<DateTime>,
    /// Domain code (e.g., "arp242").
    #[builder(setter(into))]
    pub code: String,
    pub created_at: Option<DateTime>,
    pub first_hit_at: Option<DateTime>,
    pub id: i64,
    /// Site domain for linking.
    #[builder(default, setter(into, strip_option))]
    pub link_domain: Option<String>,
    pub parent: Option<i64>,
    pub received_data: bool,
    #[serde(rename = "setttings")] // Matches typo in API
    pub settings: Option<SiteSettings>,
    pub state: Option<String>,
    pub updated_at: Option<DateTime>,
    pub user_defaults: Option<UserSettings>,
}

/// Configurable site-wide settings.
#[derive(Debug, Clone, Serialize, Deserialize, TypedBuilder)]
pub struct SiteSettings {
    #[builder(default)]
    pub allow_bosmang: bool,
    #[builder(default)]
    pub allow_counter: bool,
    #[builder(default, setter(strip_option))]
    pub allow_embed: Option<Vec<String>>,
    #[builder(default, setter(strip_option))]
    pub collect: Option<i64>,
    #[builder(default, setter(strip_option))]
    pub collect_regions: Option<Vec<String>>,
    #[builder(default, setter(strip_option))]
    pub data_retention: Option<i64>,
    #[builder(default, setter(strip_option))]
    pub ignore_ips: Option<Vec<String>>,
    #[builder(default, setter(into, strip_option))]
    pub public: Option<String>,
    #[builder(default, setter(into, strip_option))]
    pub secret: Option<String>,
}

/// A GoatCounter user.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub access: Option<serde_json::Value>,
    pub created_at: DateTime,
    pub email: String,
    pub email_verified: bool,
    pub id: i64,
    pub last_report_at: Option<DateTime>,
    pub login_at: Option<DateTime>,
    pub open_at: Option<DateTime>,
    pub reset_at: Option<DateTime>,
    pub settings: Option<UserSettings>,
    pub site: i64,
    pub totp_enabled: bool,
    pub updated_at: Option<DateTime>,
}

/// User access permissions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserAccess {}

/// User preferences for display and reports.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSettings {
    pub date_format: Option<String>,
    pub email_reports: Option<i64>,
    pub fewer_numbers: bool,
    pub fewer_numbers_lock_until: Option<DateTime>,
    pub language: Option<String>,
    pub number_format: Option<String>,
    pub sunday_starts_week: bool,
    pub theme: Option<String>,
    pub timezone: Option<Zone>,
    pub twenty_four_hours: bool,
    pub views: Option<Vec<View>>,
    pub widgets: Option<Vec<Widget>>,
}

/// Custom dashboard view.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct View {
    pub daily: bool,
    pub filter: Option<String>,
    pub name: String,
    pub period: Option<String>,
}

/// Dashboard widget configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Widget {}

/// Payload for counting pageviews.
#[derive(Debug, Clone, Serialize, Deserialize, TypedBuilder)]
pub struct APICountRequest {
    /// Filter pageviews (e.g. "ip" to ignore listed IPs).
    #[builder(default, setter(strip_option))]
    pub filter: Option<Vec<String>>,
    /// List of pageview hits to record.
    pub hits: Vec<APICountRequestHit>,
    /// Skip recording sessions if IP/UA is missing.
    #[builder(default)]
    pub no_sessions: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TypedBuilder)]
pub struct APICountRequestHit {
    /// Hint for bot detection.
    #[builder(default, setter(strip_option))]
    pub bot: Option<i64>,

    /// Time of recording (cannot be in the future).
    #[builder(default, setter(strip_option))]
    pub created_at: Option<DateTime>,

    /// True if this is an event rather than a pageview.
    #[builder(default)]
    pub event: bool,

    /// IP address for location/session generation.
    #[builder(default, setter(into, strip_option))]
    pub ip: Option<String>,

    /// ISO-3166-1 alpha2 code.
    #[builder(default, setter(into, strip_option))]
    pub location: Option<String>,

    /// Path or event name.
    #[builder(setter(into))]
    pub path: String,

    /// Query parameters for campaign tracking.
    #[builder(default, setter(into, strip_option))]
    pub query: Option<String>,

    #[serde(rename = "ref")]
    #[builder(default, setter(into, strip_option))]
    pub reference: Option<String>,

    /// Manual session identifier.
    #[builder(default, setter(into, strip_option))]
    pub session: Option<String>,

    /// Screen width (first element).
    #[builder(default, setter(strip_option))]
    pub size: Option<Vec<f64>>,

    #[builder(default, setter(into, strip_option))]
    pub title: Option<String>,

    #[builder(default, setter(into, strip_option))]
    pub user_agent: Option<String>,
}

/// Response for total pageview counts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiCountTotalResponse {
    pub stats: Vec<HitListStat>,
    pub total: i64,
    pub total_events: i64,
    pub total_utc: i64,
}

/// Error response from the API.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ApiError {
    /// Single error message.
    pub error: Option<String>,

    /// Field-specific error map.
    pub errors: Option<serde_json::Value>,
}

/// Request to start a background CSV export.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ApiExportRequest {
    /// Only export hits with an ID greater than this.
    pub start_from_hit_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiHitsResponse {
    pub hits: Vec<HitList>,
    pub more: bool,
    pub total: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiPathsResponse {
    pub more: bool,
    pub paths: Vec<Path>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiRefsResponse {
    pub more: bool,
    pub refs: Vec<HitStat>,
}

/// Fields allowed for site updates.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ApiSiteUpdateRequest {
    pub cname: Option<String>,
    pub link_domain: Option<String>,
    pub settings: Option<SiteSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiSitesResponse {
    pub sites: Vec<Site>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiStatsResponse {
    pub more: bool,
    pub stats: Vec<HitStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthError {
    #[serde(rename = "Error")]
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeResponse {
    pub token: APIToken,
    pub user: User,
}

/// Timezone information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Zone {
    #[serde(rename = "Abbr")]
    pub abbr: Vec<String>,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
    #[serde(rename = "CountryCode")]
    pub country_code: String,
    #[serde(rename = "CountryName")]
    pub country_name: String,
    #[serde(rename = "Zone")]
    pub zone: String,
}

/// Details of a data export.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Export {
    pub created_at: DateTime,
    pub error: Option<String>,
    pub finished_at: Option<DateTime>,
    pub hash: Option<String>,
    pub id: i64,
    pub last_hit_id: Option<i64>,
    pub num_rows: Option<i64>,
    pub site_id: i64,
    pub size: Option<String>,
    pub start_from_hit_id: Option<i64>,
}
