use core::panic;

use crate::tokens::Token;

pub fn eval<'a>(exp: &'a str) -> Option<Token<'a>> {
    if is_number(exp) {
        return Some(Token::Number(exp.parse::<f64>().unwrap()));
    } else if is_string(exp) {
        let modified_str = get_unwrapped_str(exp);
        return Some(Token::String(modified_str));
    } else if is_exp(exp) {
        let parsed_exp = get_parsed_exp(exp);
        let operand = &parsed_exp[0];
        let left = &parsed_exp[1];
        let right = &parsed_exp[2];

        let left_val = eval(left);
        let right_val = eval(right);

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
    }
    println!("un-implemennted {exp}");
    return None;
}

fn throw_inavlid_operand(branch: &str, operand: &str) -> ! {
    panic!("got invalid ${branch} operand: [{operand}]")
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

fn split_exp(exp: &str) -> Vec<&str> {
    let mut is_block_start = false;
    let mut parsed_exp: Vec<&str> = Vec::new();
    let mut idx = 0;
    let mut old_idx = 0;
    for chr in exp.chars() {
        if chr == '[' {
            is_block_start = true;
        }
        if chr == ']' {
            is_block_start = false;
        }
        if !is_block_start {
            if chr == ',' {
                parsed_exp.push(&exp[old_idx..idx].trim());
                old_idx = idx + 1; // +1 to skip the ","
            }
        }
        if chr == ',' {}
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
