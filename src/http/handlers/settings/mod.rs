pub mod profile;
pub mod security;

/// The `passwordrules` attribute for new-password inputs, matching the
/// `password` rule registered in `src/app.rs`.
pub fn password_rules() -> &'static str {
    if laravel::config().app.env.is_production() {
        "minlength: 12; required: lower; required: upper; required: digit; required: special;"
    } else {
        "minlength: 8;"
    }
}
