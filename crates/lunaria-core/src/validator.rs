pub struct Validator;

impl Validator {
    pub fn code(value: &str) -> bool {
        value
            .chars()
            .all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_' | '-'))
    }
}
