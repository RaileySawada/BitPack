use bitpack_engine::credentials::{CredentialLabel, Credentials};
use tauri::State;
use zeroize::Zeroizing;

#[tauri::command]
pub fn credential_put(
    password: String,
    label: String,
    vault: State<'_, Credentials>,
) -> Result<String, String> {
    vault
        .put(Zeroizing::new(password), label)
        .map_err(|error| error.to_string())
}
#[tauri::command]
pub fn credential_labels(vault: State<'_, Credentials>) -> Result<Vec<CredentialLabel>, String> {
    vault.labels().map_err(|error| error.to_string())
}
#[tauri::command]
pub fn credential_remove(id: Option<String>, vault: State<'_, Credentials>) -> Result<(), String> {
    vault
        .remove(id.as_deref())
        .map_err(|error| error.to_string())
}
