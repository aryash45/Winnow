use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SignalSource {
    Manual,
    GithubRelease,
}

impl SignalSource {
    pub fn as_db_value(&self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::GithubRelease => "github_release",
        }
    }

    pub fn from_db_value(value: &str) -> Option<Self> {
        match value {
            "manual" => Some(Self::Manual),
            "github_release" => Some(Self::GithubRelease),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SignalKind {
    NewRelease,
    FeatureUpdate,
    BreakingChange,
    BugFix,
    SecurityUpdate,
    Deprecation,
    PerformanceChange,
}

impl SignalKind {
    pub fn as_db_value(&self) -> &'static str {
        match self {
            Self::NewRelease => "new_release",
            Self::FeatureUpdate => "feature_update",
            Self::BreakingChange => "breaking_change",
            Self::BugFix => "bug_fix",
            Self::SecurityUpdate => "security_update",
            Self::Deprecation => "deprecation",
            Self::PerformanceChange => "performance_change",
        }
    }

    pub fn from_db_value(value: &str) -> Option<Self> {
        match value {
            "new_release" => Some(Self::NewRelease),
            "feature_update" => Some(Self::FeatureUpdate),
            "breaking_change" => Some(Self::BreakingChange),
            "bug_fix" => Some(Self::BugFix),
            "security_update" => Some(Self::SecurityUpdate),
            "deprecation" => Some(Self::Deprecation),
            "performance_change" => Some(Self::PerformanceChange),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Signal {
    pub id: Uuid,
    pub source: SignalSource,
    pub kind: SignalKind,
    pub title: String,
    pub body: String,
    pub repository: Option<String>,
    pub version: Option<String>,
    pub created_at_epoch_seconds: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateSignalRequest {
    pub source: SignalSource,
    pub kind: SignalKind,
    pub title: String,
    pub body: String,
    pub repository: Option<String>,
    pub version: Option<String>,
}

impl CreateSignalRequest {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.title.trim().is_empty() {
            return Err("title must not be empty");
        }
        if self.body.trim().is_empty() {
            return Err("body must not be empty");
        }
        if self.title.len() > 500 {
            return Err("title must be 500 bytes or fewer");
        }
        if self.body.len() > 50_000 {
            return Err("body must be 50,000 bytes or fewer");
        }
        Ok(())
    }

    pub fn into_signal(self) -> Signal {
        Signal {
            id: Uuid::new_v4(),
            source: self.source,
            kind: self.kind,
            title: self.title,
            body: self.body,
            repository: self.repository,
            version: self.version,
            created_at_epoch_seconds: now_epoch_seconds(),
        }
    }
}

fn now_epoch_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

#[cfg(test)]
mod tests {
    use super::{CreateSignalRequest, SignalKind, SignalSource};

    #[test]
    fn creates_github_release_signal_with_source_metadata() {
        let signal = CreateSignalRequest {
            source: SignalSource::GithubRelease,
            kind: SignalKind::NewRelease,
            title: "API v2.3 released".to_owned(),
            body: "Authentication now requires scoped tokens.".to_owned(),
            repository: Some("acme/payments-api".to_owned()),
            version: Some("v2.3.0".to_owned()),
        }
        .into_signal();

        assert_eq!(signal.source, SignalSource::GithubRelease);
        assert_eq!(signal.kind, SignalKind::NewRelease);
        assert_eq!(signal.repository.as_deref(), Some("acme/payments-api"));
        assert_eq!(signal.version.as_deref(), Some("v2.3.0"));
        assert!(!signal.id.is_nil());
    }

    #[test]
    fn rejects_empty_signal_text() {
        let request = CreateSignalRequest {
            source: SignalSource::Manual,
            kind: SignalKind::NewRelease,
            title: " ".to_owned(),
            body: "Release notes".to_owned(),
            repository: None,
            version: None,
        };

        assert_eq!(request.validate(), Err("title must not be empty"));
    }
}
