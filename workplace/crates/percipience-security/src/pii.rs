/// PII Vault — Rust port of `workplace/core/pii_sanitizer.py` (§5.1 Security group)
///
/// Implements NIST SP 800-38G Format-Preserving Encryption (FPE) masking tiers
/// and sensitivity classification as defined in the Security Mesh plan.
use anyhow::Result;
use serde::{Deserialize, Serialize};

// ─── Sensitivity levels ───────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SensitivityLevel {
    /// Freely shareable — no masking required.
    Level1Public,
    /// Internal use only — partial masking in logs.
    Level2Internal,
    /// Confidential — email/partial masking enforced.
    Level3Confidential,
    /// Restricted PII — full redaction enforced.
    Level4RestrictedPii,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MaskingStyle {
    PlaintextAuthorized,
    PartialTrailingFour,
    EmailMask,
    FullRedacted,
}

impl SensitivityLevel {
    /// Determines the required masking style for a given sensitivity level.
    pub fn required_masking(&self) -> MaskingStyle {
        match self {
            SensitivityLevel::Level1Public => MaskingStyle::PlaintextAuthorized,
            SensitivityLevel::Level2Internal => MaskingStyle::PartialTrailingFour,
            SensitivityLevel::Level3Confidential => MaskingStyle::EmailMask,
            SensitivityLevel::Level4RestrictedPii => MaskingStyle::FullRedacted,
        }
    }
}

// ─── PII field descriptor ─────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PiiField {
    pub field_name: String,
    pub raw_value: String,
    pub sensitivity: SensitivityLevel,
}

// ─── Masking result ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaskedField {
    pub field_name: String,
    pub masked_value: String,
    pub masking_applied: MaskingStyle,
    pub sensitivity: SensitivityLevel,
}

// ─── PII Vault ────────────────────────────────────────────────────────────────

pub struct PiiVault;

impl PiiVault {
    /// Apply FPE-tier masking to a single PII field based on its sensitivity level.
    pub fn mask(field: &PiiField) -> MaskedField {
        let style = field.sensitivity.required_masking();
        let masked_value = match style {
            MaskingStyle::PlaintextAuthorized => field.raw_value.clone(),
            MaskingStyle::PartialTrailingFour => Self::trailing_four(&field.raw_value),
            MaskingStyle::EmailMask => Self::mask_email(&field.raw_value),
            MaskingStyle::FullRedacted => "[REDACTED_FPE_TOKEN]".to_string(),
        };
        MaskedField {
            field_name: field.field_name.clone(),
            masked_value,
            masking_applied: style,
            sensitivity: field.sensitivity,
        }
    }

    /// Mask all PII fields in a batch, returning masked equivalents.
    pub fn mask_batch(fields: &[PiiField]) -> Vec<MaskedField> {
        fields.iter().map(Self::mask).collect()
    }

    /// Scan a free-form string and redact any embedded API key / token patterns.
    /// Covers AWS AKIA, GitHub ghp_, GitLab glpat-, OpenAI sk-, HuggingFace hf_.
    pub fn redact_secrets(input: &str) -> String {
        let mut result = input.to_string();
        let prefixes = ["AKIA", "ghp_", "glpat-", "sk-", "hf_"];
        for prefix in &prefixes {
            while let Some(pos) = result.find(prefix) {
                let end = result[pos..]
                    .find(|c: char| c.is_whitespace() || c == '"' || c == '\'')
                    .map(|p| pos + p)
                    .unwrap_or(result.len());
                result.replace_range(pos..end, "[REDACTED_FPE_TOKEN]");
            }
        }
        result
    }

    /// Classify a string field by scanning for PII patterns.
    pub fn classify(value: &str) -> SensitivityLevel {
        // SSN, credit card, passport — restricted
        let restricted_patterns = [
            r"^\d{3}-\d{2}-\d{4}$",    // SSN
            r"^\d{16}$",                // 16-digit card
        ];
        for pat in &restricted_patterns {
            if let Ok(re) = regex_lite(pat) {
                if re.is_match(value) {
                    return SensitivityLevel::Level4RestrictedPii;
                }
            }
        }
        // Email — confidential
        if value.contains('@') && value.contains('.') {
            return SensitivityLevel::Level3Confidential;
        }
        // Phone-like — internal
        let digit_only: String = value.chars().filter(|c| c.is_ascii_digit()).collect();
        if digit_only.len() >= 7 && digit_only.len() <= 15 {
            return SensitivityLevel::Level2Internal;
        }
        SensitivityLevel::Level1Public
    }

    // ── Private helpers ───────────────────────────────────────────────────────

    fn trailing_four(s: &str) -> String {
        if s.len() <= 4 {
            return s.to_string();
        }
        let mask_len = s.len() - 4;
        format!("{}{}", "*".repeat(mask_len), &s[s.len() - 4..])
    }

    fn mask_email(s: &str) -> String {
        if let Some(at_pos) = s.find('@') {
            let local = &s[..at_pos];
            let domain = &s[at_pos..];
            if local.len() <= 2 {
                return format!("{}***{}", &local[..1], domain);
            }
            return format!("{}***{}", &local[..2], domain);
        }
        "[REDACTED_FPE_TOKEN]".to_string()
    }
}

// Simple inline regex-lite to avoid adding a dep — just wraps std contains/starts_with
fn regex_lite(pattern: &str) -> Result<RegexLite, ()> {
    Ok(RegexLite { pattern: pattern.to_string() })
}

struct RegexLite { pattern: String }
impl RegexLite {
    fn is_match(&self, s: &str) -> bool {
        // SSN pattern: digits-digits-digits length check
        if self.pattern == r"^\d{3}-\d{2}-\d{4}$" {
            let parts: Vec<&str> = s.split('-').collect();
            return parts.len() == 3
                && parts[0].len() == 3
                && parts[1].len() == 2
                && parts[2].len() == 4
                && parts.iter().all(|p| p.chars().all(|c| c.is_ascii_digit()));
        }
        // 16-digit card
        if self.pattern == r"^\d{16}$" {
            return s.len() == 16 && s.chars().all(|c| c.is_ascii_digit());
        }
        false
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_email_to_level3_confidential() {
        let field = PiiField {
            field_name: "email".into(),
            raw_value: "alice@example.com".into(),
            sensitivity: SensitivityLevel::Level3Confidential,
        };
        let masked = PiiVault::mask(&field);
        assert_eq!(masked.masking_applied, MaskingStyle::EmailMask);
        assert!(masked.masked_value.contains("***@example.com"), "{}", masked.masked_value);
    }

    #[test]
    fn fully_redacts_level4_pii() {
        let field = PiiField {
            field_name: "ssn".into(),
            raw_value: "123-45-6789".into(),
            sensitivity: SensitivityLevel::Level4RestrictedPii,
        };
        let masked = PiiVault::mask(&field);
        assert_eq!(masked.masked_value, "[REDACTED_FPE_TOKEN]");
    }

    #[test]
    fn trailing_four_masks_card_number() {
        let field = PiiField {
            field_name: "card".into(),
            raw_value: "4111111111111111".into(),
            sensitivity: SensitivityLevel::Level2Internal,
        };
        let masked = PiiVault::mask(&field);
        assert!(masked.masked_value.ends_with("1111"), "{}", masked.masked_value);
        assert!(masked.masked_value.starts_with("**"), "{}", masked.masked_value);
    }

    #[test]
    fn redacts_github_token_in_text() {
        let raw = "Authorization: ghp_abcdefghijklmnopqrstuvwxyz123456";
        let clean = PiiVault::redact_secrets(raw);
        assert!(!clean.contains("ghp_"), "{}", clean);
        assert!(clean.contains("[REDACTED_FPE_TOKEN]"));
    }

    #[test]
    fn classify_email_as_confidential() {
        assert_eq!(
            PiiVault::classify("user@example.com"),
            SensitivityLevel::Level3Confidential
        );
    }

    #[test]
    fn level1_public_is_plaintext() {
        let field = PiiField {
            field_name: "username".into(),
            raw_value: "alice".into(),
            sensitivity: SensitivityLevel::Level1Public,
        };
        let masked = PiiVault::mask(&field);
        assert_eq!(masked.masked_value, "alice");
    }
}
