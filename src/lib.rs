pub mod ai_worker;
pub mod config;
#[doc(hidden)]
pub mod inference;
pub mod live_ai;
pub mod design;
pub mod engine;
pub mod maintenance;
mod popup;
pub mod tsf;
pub mod vocabulary;
mod worker;
pub use engine::{Engine, EngineStats};
pub const LIMIT: usize = 256;

fn normalize<'a>(token: &'a str, prefixes: &[String]) -> std::borrow::Cow<'a, str> {
    if let Some((first, rest)) = token.split_once('-')
        && !first.is_empty()
        && !rest.is_empty()
        && prefixes.iter().any(|p| p.eq_ignore_ascii_case(first))
    {
        return format!("{first}{rest}").into();
    }
    token.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strips_only_one_recognized_prefix_boundary() {
        let prefixes = ["el".to_owned()];
        for (source, expected) in [
            ("El-kheir", "Elkheir"),
            ("el-a-b", "ela-b"),
            ("el-", "el-"),
            ("a-b", "a-b"),
            ("-el", "-el"),
        ] {
            assert_eq!(normalize(source, &prefixes), expected);
        }
    }
}
