mod interpreter;
mod tokens;
use crate::interpreter::eval;

fn main() {
    print_and_eval_print("3.2");
    print_and_eval_print("\"Hello there!\"");
    print_and_eval_print("[+,3,[+,1,2]]");
    print_and_eval_print("[+, [*, 2,2], [+ ,1,2] ]");
    // eval("[+, 3, [-, 2, 5]]");
}

fn print_and_eval_print(exp: &str) {
    let result = eval(exp);
    println!("operation: {exp} result: {:?}", result);
}
