use std::{
    env,
    fmt::{Debug, Display, Formatter, Result as FmtResult},
    net::{IpAddr, Ipv4Addr},
    str::FromStr,
    time::Duration,
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use thiserror::Error;

const MIN_KEY_BYTES: usize = 32;

#[derive(Debug, Clone)]
pub struct Config {
    pub app_env: AppEnv,
    pub server_host: IpAddr,
    pub server_port: u16,
    pub grpc_port: u16,
    pub rust_log: String,
    pub log_format: LogFormat,

    pub database_url: Secret<String>,
    pub database_max_connections: u32,

    pub valkey_url: Secret<String>,
    pub valkey_timeout: Duration,

    pub nats_url: String,
    pub nats_user: Option<String>,
    pub nats_password: Option<Secret<String>>,

    pub jwt_secret: Secret<Vec<u8>>,
    pub jwt_issuer: String,
    pub jwt_audience: String,
    pub jwt_access_ttl: Duration,

    pub refresh_token_hmac_key: Secret<Vec<u8>>,
    pub session_ttl: Duration,
    pub session_remember_me_ttl: Duration,
    pub cookie_secure: bool,

    pub otp_ttl: Duration,
    pub password_reset_ttl: Duration,
    pub password_reset_url: String,

    pub turnstile_secret_key: Secret<String>,
    pub turnstile_verify_url: String,
    pub turnstile_expected_hostname: String,
    pub turnstile_timeout: Duration,

    pub trust_cloudflare_headers: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppEnv {
    Development,
    Production,
}

impl FromStr for AppEnv {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "development" => Ok(Self::Development),
            "production" => Ok(Self::Production),
            other => Err(format!("expected development or production, got {other:?}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    Pretty,
    Json,
}

impl FromStr for LogFormat {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "pretty" => Ok(Self::Pretty),
            "json" => Ok(Self::Json),
            other => Err(format!("expected pretty or json, got {other:?}")),
        }
    }
}

#[derive(Clone)]
pub struct Secret<T>(T);

impl<T> Secret<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }

    pub fn expose(&self) -> &T {
        &self.0
    }
}

impl<T> Debug for Secret<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str("[REDACTED]")
    }
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("{0} is not set")]
    Missing(&'static str),
    #[error("{name} is invalid: {reason}")]
    Invalid { name: &'static str, reason: String },
}

impl ConfigError {
    fn invalid(name: &'static str, reason: impl Into<String>) -> Self {
        Self::Invalid {
            name,
            reason: reason.into(),
        }
    }
}

struct Vars<F>(F);

impl<F: Fn(&str) -> Option<String>> Vars<F> {
    fn optional(&self, name: &'static str) -> Option<String> {
        (self.0)(name)
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    }

    fn required(&self, name: &'static str) -> Result<String, ConfigError> {
        self.optional(name).ok_or(ConfigError::Missing(name))
    }

    fn string_or(&self, name: &'static str, default: &str) -> String {
        self.optional(name).unwrap_or_else(|| default.to_owned())
    }

    fn parse_or<T>(&self, name: &'static str, default: T) -> Result<T, ConfigError>
    where
        T: FromStr,
        T::Err: Display,
    {
        match self.optional(name) {
            None => Ok(default),
            Some(value) => value
                .parse::<T>()
                .map_err(|err| ConfigError::invalid(name, err.to_string())),
        }
    }

    fn secs_or(&self, name: &'static str, default: u64) -> Result<Duration, ConfigError> {
        self.parse_or(name, default).map(Duration::from_secs)
    }

    fn millis_or(&self, name: &'static str, default: u64) -> Result<Duration, ConfigError> {
        self.parse_or(name, default).map(Duration::from_millis)
    }

    fn key(&self, name: &'static str) -> Result<Secret<Vec<u8>>, ConfigError> {
        let bytes = STANDARD
            .decode(self.required(name)?)
            .map_err(|err| ConfigError::invalid(name, format!("not valid base64: {err}")))?;

        if bytes.len() < MIN_KEY_BYTES {
            return Err(ConfigError::invalid(
                name,
                format!(
                    "must be at least {MIN_KEY_BYTES} bytes, got {}",
                    bytes.len()
                ),
            ));
        }

        Ok(Secret::new(bytes))
    }
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| env::var(name).ok())
    }

    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let vars = Vars(lookup);

        let config = Self {
            app_env: vars.parse_or("APP_ENV", AppEnv::Development)?,
            server_host: vars.parse_or("SERVER_HOST", IpAddr::V4(Ipv4Addr::UNSPECIFIED))?,
            server_port: vars.parse_or("SERVER_PORT", 8080)?,
            grpc_port: vars.parse_or("GRPC_PORT", 9090)?,
            rust_log: vars.string_or("RUST_LOG", "info"),
            log_format: vars.parse_or("LOG_FORMAT", LogFormat::Pretty)?,
            database_url: Secret::new(vars.required("DATABASE_URL")?),
            database_max_connections: vars.parse_or("DATABASE_MAX_CONNECTIONS", 10)?,
            valkey_url: Secret::new(vars.required("VALKEY_URL")?),
            valkey_timeout: vars.millis_or("VALKEY_TIMEOUT_MS", 500)?,
            nats_url: vars.required("NATS_URL")?,
            nats_user: vars.optional("NATS_USER"),
            nats_password: vars.optional("NATS_PASSWORD").map(Secret::new),
            jwt_secret: vars.key("JWT_SECRET")?,
            jwt_issuer: vars.string_or("JWT_ISSUER", "aegis"),
            jwt_audience: vars.string_or("JWT_AUDIENCE", "aegis"),
            jwt_access_ttl: vars.secs_or("JWT_ACCESS_TTL_SECONDS", 600)?,
            refresh_token_hmac_key: vars.key("REFRESH_TOKEN_HMAC_KEY")?,
            session_ttl: vars.secs_or("SESSION_TTL_SECONDS", 86_400)?,
            session_remember_me_ttl: vars.secs_or("SESSION_REMEMBER_ME_TTL_SECONDS", 604_800)?,
            cookie_secure: vars.parse_or("COOKIE_SECURE", true)?,
            otp_ttl: vars.secs_or("OTP_TTL_SECONDS", 120)?,
            password_reset_ttl: vars.secs_or("PASSWORD_RESET_TTL_SECONDS", 600)?,
            password_reset_url: vars.required("PASSWORD_RESET_URL")?,
            turnstile_secret_key: Secret::new(vars.required("TURNSTILE_SECRET_KEY")?),
            turnstile_verify_url: vars.string_or(
                "TURNSTILE_VERIFY_URL",
                "https://challenges.cloudflare.com/turnstile/v0/siteverify",
            ),
            turnstile_expected_hostname: vars.required("TURNSTILE_EXPECTED_HOSTNAME")?,
            turnstile_timeout: vars.millis_or("TURNSTILE_TIMEOUT_MS", 5000)?,
            trust_cloudflare_headers: vars.parse_or("TRUST_CLOUDFLARE_HEADERS", false)?,
        };

        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<(), ConfigError> {
        if self.jwt_secret.expose() == self.refresh_token_hmac_key.expose() {
            return Err(ConfigError::invalid(
                "REFRESH_TOKEN_HMAC_KEY",
                "must be different from JWT_SECRET",
            ));
        }

        if !self.cookie_secure && self.app_env == AppEnv::Production {
            return Err(ConfigError::invalid(
                "COOKIE_SECURE",
                "must be true in production",
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn load(overrides: &[(&'static str, &str)]) -> Result<Config, ConfigError> {
        let mut vars: HashMap<&str, String> = HashMap::from([
            (
                "DATABASE_URL",
                "postgres://aegis:aegis@localhost:5432/aegis".to_owned(),
            ),
            ("VALKEY_URL", "redis://:valkey@localhost:6379/0".to_owned()),
            ("NATS_URL", "nats://localhost:4222".to_owned()),
            ("JWT_SECRET", STANDARD.encode([1u8; 32])),
            ("REFRESH_TOKEN_HMAC_KEY", STANDARD.encode([2u8; 32])),
            (
                "PASSWORD_RESET_URL",
                "http://localhost:5173/reset-password".to_owned(),
            ),
            (
                "TURNSTILE_SECRET_KEY",
                "1x0000000000000000000000000000000AA".to_owned(),
            ),
            ("TURNSTILE_EXPECTED_HOSTNAME", "localhost".to_owned()),
        ]);
        for &(name, value) in overrides {
            vars.insert(name, value.to_owned());
        }
        Config::from_lookup(|name| vars.get(name).cloned())
    }

    #[test]
    fn uses_defaults_for_optional_vars() {
        let config = load(&[]).unwrap();

        assert_eq!(config.app_env, AppEnv::Development);
        assert_eq!(config.server_port, 8080);
        assert_eq!(config.jwt_access_ttl, Duration::from_secs(600));
        assert!(config.cookie_secure);
        assert_eq!(config.nats_user, None);
    }

    #[test]
    fn empty_value_counts_as_missing() {
        let err = load(&[("JWT_SECRET", "")]).unwrap_err();
        assert!(matches!(err, ConfigError::Missing("JWT_SECRET")));
    }

    #[test]
    fn rejects_bad_number() {
        let err = load(&[("SERVER_PORT", "70000")]).unwrap_err();
        assert!(matches!(
            err,
            ConfigError::Invalid {
                name: "SERVER_PORT",
                ..
            }
        ));
    }

    #[test]
    fn rejects_short_key() {
        let short = STANDARD.encode([1u8; 16]);
        let err = load(&[("JWT_SECRET", short.as_str())]).unwrap_err();
        assert!(matches!(
            err,
            ConfigError::Invalid {
                name: "JWT_SECRET",
                ..
            }
        ));
    }

    #[test]
    fn rejects_same_key_twice() {
        let same = STANDARD.encode([1u8; 32]);
        let err = load(&[("REFRESH_TOKEN_HMAC_KEY", same.as_str())]).unwrap_err();
        assert!(matches!(
            err,
            ConfigError::Invalid {
                name: "REFRESH_TOKEN_HMAC_KEY",
                ..
            }
        ));
    }

    #[test]
    fn production_requires_secure_cookie() {
        let err = load(&[("APP_ENV", "production"), ("COOKIE_SECURE", "false")]).unwrap_err();
        assert!(matches!(
            err,
            ConfigError::Invalid {
                name: "COOKIE_SECURE",
                ..
            }
        ));
    }

    #[test]
    fn debug_output_hides_secrets() {
        let printed = format!("{:?}", load(&[]).unwrap());

        assert!(!printed.contains("aegis:aegis"));
        assert!(!printed.contains("1x0000"));
        assert!(printed.contains("[REDACTED]"));
    }
}
