use super::*;
use crate::lexer::{self, Lexeme};

fn lexer_test(lua: &str, expecting: Vec<Lexeme>) -> Vec<Lexeme> {
    let mut lex = lexer::run_lexer(lua);
    lex.retain(|l| !matches!(l, Lexeme::Whitespace(_)));
    assert_eq!(lex, expecting);
    lex
}

// #[test]
// fn lua() {
//     let lua_string = include_str!("../../lua/test3.lua");
//     lexer_test(lua_string, vec![
        
//     ]);
// }

fn identifier(label: &str) -> crate::lexer::Lexeme {
    Lexeme::Identifier(label.to_string())
}

fn str(str: &str) -> crate::lexer::Lexeme {
    Lexeme::StringLiteral(str.to_string())
}

fn numstr(str: &str) -> crate::lexer::Lexeme {
    Lexeme::Number(str.to_string())
}

#[test]
fn lua1() {
    let lua_string = include_str!("../../lua/test1.lua");
    lexer_test(lua_string, vec![
        Lexeme::Identifier("x".to_string()), 
        Lexeme::Equal, 
        Lexeme::Number("42".to_string()),
        Lexeme::Identifier("return".to_string()),
        Lexeme::Identifier("x".to_string())
    ]);
}

#[test]
fn lua2() {
    let lua_string = include_str!("../../lua/test2.lua");
    lexer_test(lua_string, vec![
        Lexeme::Identifier("a".to_string()), 
        Lexeme::Equal, 
        Lexeme::Number("1".to_string()),
        Lexeme::Plus,
        Lexeme::Number("2".to_string()),
        Lexeme::Star,
        Lexeme::Number("3".to_string()),
        Lexeme::ForwardSlash,
        Lexeme::Number("4".to_string()),
        Lexeme::Minus,
        Lexeme::Number("5".to_string()),
        Lexeme::Hat,
        Lexeme::Number("2".to_string()),
        Lexeme::Identifier("return".to_string()),
        Lexeme::Identifier("a".to_string())
    ]);
}

#[test]
fn lua3() {
    let lua_string = include_str!("../../lua/test3.lua");
    lexer_test(lua_string, vec![
        Lexeme::Identifier("is_valid".to_string()), 
        Lexeme::Equal, 
        Lexeme::Identifier("true".to_string()),
        Lexeme::Identifier("and".to_string()),
        Lexeme::OpenParentheses,
        Lexeme::Identifier("x".to_string()),
        Lexeme::LessThan,
        Lexeme::Number("10".to_string()),
        Lexeme::Identifier("or".to_string()),
        Lexeme::Identifier("not".to_string()),
        Lexeme::Identifier("y".to_string()),
        Lexeme::CloseParentheses,
        Lexeme::Identifier("return".to_string()),
        Lexeme::Identifier("is_valid".to_string())
    ]);
}

#[test]
fn lua4() {
    let lua_string = include_str!("../../lua/test4.lua");
    lexer_test(lua_string, vec![
        Lexeme::Identifier("greeting".to_string()),
        Lexeme::Equal,
        Lexeme::StringLiteral("Hello, world!".to_string()),
        Lexeme::Identifier("path".to_string()),
        Lexeme::Equal,
        Lexeme::StringLiteral("C:\\\\Users\\\\Alex".to_string()),
        Lexeme::Identifier("print".to_string()),
        Lexeme::OpenParentheses,
        Lexeme::Identifier("greeting".to_string()),
        Lexeme::CloseParentheses,
        Lexeme::Identifier("print".to_string()),
        Lexeme::OpenParentheses,
        Lexeme::Identifier("path".to_string()),
        Lexeme::CloseParentheses
    ]);
}

#[test]
fn lua5() {
    use Lexeme::*;

    let lua_string = include_str!("../../lua/test5.lua");
    lexer_test(lua_string, vec![
        identifier("function"),
        identifier("greet"),
        OpenParentheses,
        identifier("name"),
        CloseParentheses,
        identifier("print"),
        OpenParentheses,
        str("Hello, "),
        Concatination,
        identifier("name"),
        CloseParentheses,
        identifier("end"),
        identifier("greet"),
        OpenParentheses,
        str("Alex"),
        CloseParentheses
    ]);
}

#[test]
fn lua6() {
    use Lexeme::*;

    let lua_string = include_str!("../../lua/test6.lua");
    lexer_test(lua_string, vec![
        identifier("if"),
        identifier("x"),
        GreaterThan,
        numstr("10"),
        identifier("then"),
        identifier("print"),
        OpenParentheses,
        str("big"),
        CloseParentheses,
        identifier("else"),
        identifier("print"),
        OpenParentheses,
        str("small"),
        CloseParentheses,
        identifier("end")
    ]);
}

#[test]
fn lua7() {
    use Lexeme::*;

    let lua_string = include_str!("../../lua/test7.lua");
    lexer_test(lua_string, vec![
        identifier("for"),
        identifier("i"),
        Equal,
        numstr("1"),
        Comma,
        numstr("5"),
        Comma,
        numstr("1"),
        identifier("do"),
        identifier("print"),
        OpenParentheses,
        identifier("i"),
        CloseParentheses,
        identifier("end")
    ]);
}

#[test]
fn lua8() {
    use Lexeme::*;

    let lua_string = include_str!("../../lua/test8.lua");
    lexer_test(lua_string, vec![
        identifier("person"),
        Equal,
        OpenBraces,
        identifier("name"),
        Equal,
        str("Alex"),
        Comma,
        identifier("age"),
        Equal,
        numstr("23"),
        CloseBraces,
        identifier("print"),
        OpenParentheses,
        identifier("person"),
        Period,
        identifier("name"),
        CloseParentheses,
        identifier("print"),
        OpenParentheses,
        identifier("person"),
        OpenBrackets,
        str("age"),
        CloseBrackets,
        CloseParentheses
    ]);
}

#[test]
fn lua9() {
    use Lexeme::*;

    let lua_string = include_str!("../../lua/test9.lua");
    lexer_test(lua_string, vec![
        identifier("local"),
        identifier("function"),
        identifier("factorial"),
        OpenParentheses,
        identifier("n"),
        CloseParentheses,
        identifier("if"),
        identifier("n"),
        DoubleEqual,
        numstr("0"),
        identifier("then"),
        identifier("return"),
        numstr("1"),
        identifier("else"),
        identifier("return"),
        identifier("n"),
        Star,
        identifier("factorial"),
        OpenParentheses,
        identifier("n"),
        Minus,
        numstr("1"),
        CloseParentheses,
        identifier("end"),
        identifier("end")
    ]);
}

#[test]
fn lua10() {
    let lua_string = include_str!("../../lua/test10.lua");
    lexer_test(lua_string, vec![
        Lexeme::Comment(" Single-line comment".to_string()),
        Lexeme::Identifier("is_valid".to_string()), 
        Lexeme::Equal, 
        Lexeme::Identifier("true".to_string()),
        Lexeme::Identifier("and".to_string()),
        Lexeme::OpenParentheses,
        Lexeme::Identifier("x".to_string()),
        Lexeme::LessThan,
        Lexeme::Number("10".to_string()),
        Lexeme::Identifier("or".to_string()),
        Lexeme::Identifier("not".to_string()),
        Lexeme::Identifier("y".to_string()),
        Lexeme::CloseParentheses,
        Lexeme::Identifier("return".to_string()),
        Lexeme::Identifier("is_valid".to_string())
    ]);
}