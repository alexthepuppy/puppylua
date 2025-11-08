pub mod tokens;
pub use tokens::Token;

use crate::lexer::Lexeme;

pub fn tokenizer(lexemes: Vec<Lexeme>) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut cursor: usize = 0;
    
    while cursor < lexemes.len() {
        use Lexeme::*;

        match &lexemes[cursor] {
            Comment(text) => tokens.push(Token::Comment(text.clone())),
            Comma => tokens.push(Token::Comma),
            SemiColon => tokens.push(Token::Semicolon),
            OpenBraces => tokens.push(Token::BracesOpen),
            CloseBraces => tokens.push(Token::BracesOpen),
            OpenBrackets => tokens.push(Token::BracketOpen),
            CloseBrackets => tokens.push(Token::BracketClose),
            OpenParentheses => tokens.push(Token::ParenthesesOpen),
            CloseParentheses => tokens.push(Token::ParenthesesClose),
            Hat => tokens.push(Token::Exp),
            Percent => tokens.push(Token::Mod),
            ForwardSlash => tokens.push(Token::Div),
            Star => tokens.push(Token::Mul),
            Minus => tokens.push(Token::Sub),
            Plus => tokens.push(Token::Add),
            LessThan => tokens.push(Token::LessThan),
            LessThanOrEqualTo => tokens.push(Token::LessThanOrEqual),
            GreaterThan => tokens.push(Token::GreaterThan),
            GreaterThanOrEqualTo => tokens.push(Token::GreaterThanOrEqual),
            Equal => tokens.push(Token::Equal),
            NotEqual => tokens.push(Token::NotEqual),
            DoubleEqual => tokens.push(Token::Assignment),
            Tilda => tokens.push(Token::BitwiseNot),
            StringLiteral(str) => tokens.push(Token::StringLiteral(str.clone())),
            Number(n) => tokens.push(Token::NumericalConstant(n.clone())),
            Period => tokens.push(Token::Dot),
            Concatination => tokens.push(Token::Concatenation),
            Ellipsis => tokens.push(Token::Ellipsis),
            Whitespace(_) => {/* We can drop the whitespace */},

            Identifier(ident) => {
                use Token::*;

                let token = match ident.as_str() {
                    "and" => And,
                    "break" => Break,
                    "do" => Do,
                    "else" => {
                        if lexemes[cursor + 1] == Lexeme::Identifier("if".to_string()) {
                            cursor += 1;
                            ElseIf
                        } else {
                            Else
                        }
                    },
                    "end" => End,
                    "false" => False,
                    "for" => For,
                    "function" => Function,
                    "goto" => Goto,
                    "if" => If,
                    "in" => In,
                    "local" => Local,
                    "nil" => Nil,
                    "not" => Not,
                    "or" => Or,
                    "repeat" => Repeat,
                    "return" => Return,
                    "then" => Then,
                    "true" => True,
                    "until" => Until,
                    "while" => While,
                    other => Token::Identifier(other.to_string())
                };
                tokens.push(token);
            }
        }
        cursor += 1;
    }
    tokens
}