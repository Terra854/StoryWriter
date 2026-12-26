//! Stable comparison keys for approved inputs. Never persist raw request bodies.
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

/// Sort object keys explicitly even when serde_json enables preserve_order.
/// Arrays retain source order, offsets and workflow ordering.
fn canonical(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            fields.retain(|key, _| {
                !matches!(
                    key.to_ascii_lowercase().as_str(),
                    "api_key"
                        | "authorization"
                        | "password"
                        | "secret"
                        | "access_token"
                        | "credential"
                        | "operation_id"
                        | "preview_id"
                        | "request_id"
                        | "run_id"
                        | "timestamp"
                        | "elapsed_ms"
                )
            });
            fields.sort_keys();
            for item in fields.values_mut() {
                canonical(item);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(canonical),
        _ => {}
    }
}

/// Hash the serialized workflow, effective instructions, settings and ordered sources.
/// Changing the normalization rules requires a new domain version.
pub fn fingerprint<T: Serialize + ?Sized>(input: &T) -> Result<String, String> {
    let mut value = serde_json::to_value(input).map_err(|_| "invalid_identity")?;
    canonical(&mut value);
    let mut hash = Sha256::new();
    hash.update(b"storywriter/request/v1\0");
    hash.update(serde_json::to_vec(&value).map_err(|_| "invalid_identity")?);
    Ok(format!("{:x}", hash.finalize()))
}
