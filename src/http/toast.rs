use laravel::inertia;
use serde_json::json;

/// Show a toast on the next page, read by `resources/js/lib/flashToast.ts`.
pub fn toast(kind: &str, message: impl Into<String>) -> laravel::Result<()> {
    inertia::flash("toast", json!({ "type": kind, "message": message.into() }))
}

pub fn success(message: impl Into<String>) -> laravel::Result<()> {
    toast("success", message)
}

pub fn info(message: impl Into<String>) -> laravel::Result<()> {
    toast("info", message)
}

pub fn error(message: impl Into<String>) -> laravel::Result<()> {
    toast("error", message)
}
