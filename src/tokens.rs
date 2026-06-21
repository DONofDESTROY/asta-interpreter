#[derive(PartialEq, Debug, Clone)]
pub enum Token<'a> {
    Number(f64),
    String(&'a str),
    Variable(&'a str),
}
