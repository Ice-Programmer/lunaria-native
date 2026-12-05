rust_i18n::i18n!("locales", fallback = "en");

pub mod keys;

pub fn i18n_text(key: &str, default_text: &str) -> String {
    let locale = rust_i18n::locale();

    match crate::_rust_i18n_try_translate(&locale, key) {
        Some(translated) => translated.into_owned(),
        None => default_text.to_owned(),
    }
}

pub fn i18n_text_with_args(key: &str, default_text: &str, args: &[(&str, String)]) -> String {
    let translated = i18n_text(key, default_text);

    let (names, values): (Vec<&str>, Vec<String>) = args.iter().cloned().unzip();

    rust_i18n::replace_patterns(&translated, &names, &values)
}

#[macro_export]
macro_rules! i18n_text {
    ($key:expr, $default_text:expr $(,)?) => {
        $crate::i18n_text($key, $default_text)
    };

    (
        $key:expr,
        $default_text:expr,
        $($name:ident = $value:expr),+
        $(,)?
    ) => {
        $crate::i18n_text_with_args(
            $key,
            $default_text,
            &[
                $(
                    (stringify!($name), ($value).to_string())
                ),+
            ],
        )
    };
}
