mod environment;
mod interpreter;
mod tokens;
use crate::environment::Enviroment;
use crate::interpreter::Asta;
use crate::interpreter::split_exp;

fn main() {
    // eval_exp("3.2");
    // eval_exp("\"hello there!\"");
    // eval_exp("[+,3,[+,1,2]]");
    // eval_exp("[+, [*, 2,2], [+ ,1,2] ]");
    // eval_exp("[let, a, 5]");
    // eval_exp("[let, a, [+, 2, 3]],[let, b, [*,2,2]] ,[let,c, [+,a,b]],c");
    // eval_exp("[begin, [let, x, 10], [let, y, 20], [+, [*, x,y],30]]");
    // eval_exp(
    //     "[begin,
    //         [let, x, 10],
    //         [begin,
    //             [let, x, 20],
    //             x,
    //         ],
    //         x,
    //     ]",
    // );
    eval_exp(
        "[begin, 
            [let, value, 10],
            [let, result, [begin,
                [let, x, [+, value, 10]],
                x
            ]
        ],
        result
        ]",
    );

    eval_exp(
        "[begin,
            [let, x, 10],
            [begin,
                [set, x, 20],
                x
            ],
            x
        ]",
    );

    eval_exp(
        "[begin,
            [let, x, 10],
            [begin,
                [set, x, 200],
                x
            ],
            x
        ]",
    );
}

fn eval_exp(exp: &str) {
    let mut asta_obj = Asta::new();
    let expressions = split_exp(exp);
    // swap for internal access
    let mut global = std::mem::replace(&mut asta_obj.global, Enviroment::Empty);
    for statement in expressions {
        let result = asta_obj.eval(statement, &mut global);
        println!("opertion: {statement} has result: {:?}", result);
    }
    print!("eveything is success");
    // swap back
    asta_obj.global = global;
    asta_obj.print_global();
}
