#[derive(PartialEq, Debug)]
pub enum Token<'a> {
    Number(f64),
    String(&'a str),
}
