//! Session-only secrets. No filesystem persistence or plaintext fallback.
use crate::{Error, Result, options::validate_password};
use serde::Serialize;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

struct Secret {
    password: Zeroizing<String>,
    label: String,
    expires: Instant,
}
type Secrets = Mutex<HashMap<String, Secret>>;

pub struct Credentials {
    secrets: Arc<Secrets>,
}
#[derive(Serialize)]
pub struct CredentialLabel {
    pub id: String,
    pub label: String,
}

impl Default for Credentials {
    fn default() -> Self {
        let secrets = Arc::new(Secrets::new(HashMap::<String, Secret>::new()));
        let weak = Arc::downgrade(&secrets);
        // Expired secrets are erased even when the user stops interacting.
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(15));
                let Some(secrets) = weak.upgrade() else {
                    break;
                };
                let Ok(mut entries) = secrets.lock() else {
                    break;
                };
                entries.retain(|_, secret| secret.expires > Instant::now());
            }
        });
        Self { secrets }
    }
}
impl Credentials {
    pub fn put(&self, password: Zeroizing<String>, label: String) -> Result<String> {
        validate_password(Some(&password))?;
        if label.len() > 80 || label.chars().any(char::is_control) {
            return Err(Error::Invalid(
                "Password label must be at most 80 bytes without control characters.".into(),
            ));
        }
        let mut entries = self
            .secrets
            .lock()
            .map_err(|_| Error::Invalid("Password session is unavailable.".into()))?;
        entries.retain(|_, secret| secret.expires > Instant::now());
        if entries.len() >= 32 {
            return Err(Error::Invalid(
                "Remove an existing session password before adding another.".into(),
            ));
        }
        let mut random = [0; 24];
        getrandom::fill(&mut random)
            .map_err(|_| Error::Invalid("Secure random generator is unavailable.".into()))?;
        let id: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
        entries.insert(
            id.clone(),
            Secret {
                password,
                label,
                expires: Instant::now() + Duration::from_secs(600),
            },
        );
        Ok(id)
    }
    pub fn get(&self, id: &str) -> Result<Zeroizing<String>> {
        let mut entries = self.secrets.lock().map_err(|_| Error::PasswordRequired)?;
        entries.retain(|_, secret| secret.expires > Instant::now());
        entries
            .get(id)
            .map(|secret| secret.password.clone())
            .ok_or(Error::PasswordRequired)
    }
    pub fn labels(&self) -> Result<Vec<CredentialLabel>> {
        let mut entries = self
            .secrets
            .lock()
            .map_err(|_| Error::Invalid("Password session is unavailable.".into()))?;
        entries.retain(|_, secret| secret.expires > Instant::now());
        Ok(entries
            .iter()
            .map(|(id, secret)| CredentialLabel {
                id: id.clone(),
                label: secret.label.clone(),
            })
            .collect())
    }
    pub fn remove(&self, id: Option<&str>) -> Result<()> {
        let mut entries = self
            .secrets
            .lock()
            .map_err(|_| Error::Invalid("Password session is unavailable.".into()))?;
        if let Some(id) = id {
            entries.remove(id);
        } else {
            entries.clear();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_tokens_are_unique_expire_and_clear_without_exposing_values() {
        let vault = Credentials::default();
        let first = vault
            .put(Zeroizing::new("secret".into()), "Archive".into())
            .unwrap();
        let second = vault
            .put(Zeroizing::new("other".into()), "Another".into())
            .unwrap();
        assert_ne!(first, second);
        assert_eq!(&**vault.get(&first).unwrap(), "secret");
        assert_eq!(vault.labels().unwrap().len(), 2);
        vault
            .secrets
            .lock()
            .unwrap()
            .get_mut(&first)
            .unwrap()
            .expires = Instant::now();
        assert!(matches!(vault.get(&first), Err(Error::PasswordRequired)));
        vault.remove(None).unwrap();
        assert!(vault.labels().unwrap().is_empty());
        assert!(vault.get(&second).is_err());
    }
}
