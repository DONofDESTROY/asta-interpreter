use core::panic;
use regex::Regex;
use std::sync::OnceLock;

use crate::{environment::Enviroment, tokens::Token};

pub struct Asta<'a> {
    pub global: Enviroment<'a>,
}

impl<'g> Asta<'g> {
    pub fn new() -> Self {
        let global_env = Enviroment::new(Enviroment::Empty);
        Asta { global: global_env }
    }

    pub fn eval(&mut self, exp: &'g str, env: &mut Enviroment<'g>) -> Option<Token<'g>> {
        if is_number(exp) {
            return Some(Token::Number(exp.parse::<f64>().unwrap()));
        } else if is_string(exp) {
            let modified_str = get_unwrapped_str(exp);
            return Some(Token::String(modified_str));
        } else if is_exp(exp) {
            let parsed_exp = get_parsed_exp(exp);

            let operand = &parsed_exp[0];
            let left = &parsed_exp[1];

            if *operand == "begin" {
                let mut result = Some(Token::Number(0.0));
                let mut idx = 0;
                let old_env = std::mem::replace(env, Enviroment::Empty);
                let mut child_env = Enviroment::new(old_env);
                for statement in &parsed_exp {
                    if idx != 0 {
                        result = self.eval(statement, &mut child_env);
                    }
                    idx += 1;
                }

                let parent = match child_env {
                    Enviroment::EnviromentNode { parent, .. } => *parent,
                    Enviroment::Empty => unreachable!(),
                };

                *env = parent;

                return result;
            }

            let right = &parsed_exp[2];
            let right_val = self.eval(right, env);

            if *operand == "let" && is_variable(left) {
                match right_val {
                    Some(x) => env.define(left, x),
                    None => panic!("Failed with right value"),
                }
                return None;
            }

            if *operand == "set" && is_variable(left) {
                match right_val {
                    Some(x) => env.update(left, x),
                    None => panic!("Failed with right value"),
                }
                return None;
            }

            let left_val = self.eval(left, env);

            let Some(Token::Number(left_num)) = left_val else {
                throw_inavlid_operand("left", left)
            };

            let Some(Token::Number(right_num)) = right_val else {
                throw_inavlid_operand("right", right)
            };

            match *operand {
                "+" => {
                    return Some(Token::Number(left_num + right_num));
                }
                "-" => {
                    return Some(Token::Number(left_num - right_num));
                }
                "*" => {
                    return Some(Token::Number(left_num * right_num));
                }
                "/" => {
                    return Some(Token::Number(left_num / right_num));
                }
                "%" => {
                    return Some(Token::Number(left_num % right_num));
                }
                _ => {
                    panic!("Operand not implementd");
                }
            }
        } else if is_variable(exp) {
            let token = env
                .lookup(exp)
                .expect(&format!("Variable [{exp}] is not defined"));

            return Some(token.clone());
        }
        panic!("un-implemennted {exp}");
    }
    pub fn print_global(&self) {
        println!("({:?}", self.global)
    }
}

fn is_variable(exp: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();

    let regex = RE.get_or_init(|| Regex::new(r"^[a-zA-Z_][a-zA-Z0-9_]*$").unwrap());

    regex.is_match(exp)
}

fn throw_inavlid_operand(branch: &str, operand: &str) -> ! {
    panic!("got invalid {branch} operand: [{operand}]")
}

fn is_number(exp: &str) -> bool {
    exp.parse::<f64>().is_ok()
}

fn is_string(exp: &str) -> bool {
    exp.starts_with("\"") && exp.ends_with("\"")
}

fn get_unwrapped_str(exp: &str) -> &str {
    let start = exp.floor_char_boundary(1);
    let end = exp.floor_char_boundary(exp.len() - 1);
    &exp[start..end]
}

fn is_exp(exp: &str) -> bool {
    exp.starts_with("[") && exp.ends_with("]")
}

pub fn split_exp(exp: &str) -> Vec<&str> {
    let mut block_start_count = 0;
    let mut parsed_exp: Vec<&str> = Vec::new();
    let mut idx = 0;
    let mut old_idx = 0;
    for chr in exp.chars() {
        if chr == '[' {
            block_start_count += 1;
        }
        if chr == ']' {
            block_start_count -= 1;
        }
        if block_start_count == 0 {
            if chr == ',' {
                parsed_exp.push(&exp[old_idx..idx].trim());
                old_idx = idx + 1; // +1 to skip the ","
            }
        }
        idx += 1;
    }
    parsed_exp.push(&exp[old_idx..].trim());
    parsed_exp
}

fn get_parsed_exp(exp: &str) -> Vec<&str> {
    let unwrapped_exp = get_unwrapped_str(exp);
    let parsed_exp = split_exp(&unwrapped_exp);
    parsed_exp
}
