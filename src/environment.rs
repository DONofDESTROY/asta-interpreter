use crate::tokens::Token;
use core::panic;
use std::collections::HashMap;

#[derive(Debug)]
pub enum Enviroment<'a> {
    Empty,
    EnviromentNode {
        parent: Box<Enviroment<'a>>,
        variables: HashMap<&'a str, Token<'a>>,
    },
}

impl<'a> Enviroment<'a> {
    pub fn new(parent: Enviroment<'a>) -> Self {
        let env_obj = Enviroment::EnviromentNode {
            parent: Box::new(parent),
            variables: HashMap::new(),
        };
        return env_obj;
    }
    pub fn define(&mut self, variable_name: &'a str, token: Token<'a>) {
        match self {
            Enviroment::Empty => panic!("Env is not created!"),
            Enviroment::EnviromentNode { variables, .. } => variables.insert(variable_name, token),
        };
    }

    pub fn lookup(&self, variable_name: &str) -> Option<&Token<'a>> {
        match self {
            Enviroment::Empty => panic!("Env is not created!"),
            Enviroment::EnviromentNode { variables, parent } => {
                if let Some(token) = variables
                    .get(variable_name)
                    .or_else(|| parent.lookup(variable_name))
                {
                    return Some(token);
                } else {
                    panic!("Variable [{variable_name}] is not defined")
                }
            }
        }
    }
}
