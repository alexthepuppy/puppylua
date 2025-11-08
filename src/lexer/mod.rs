pub mod lexemes;
pub use lexemes::Lexeme;

#[cfg(test)]
mod tests;


pub fn run_lexer(source: &str) -> Vec<Lexeme> {
    let mut lexemes: Vec<Lexeme> = Vec::new();
    let chars: Vec<char> = source.chars().collect();

    let mut cursor: usize = 0;
    let mut char: char;
    let char_count = chars.len();

    loop {
        if cursor >= chars.len() {break;}
        char = chars[cursor];

        if char.is_whitespace() {
            // if cursor > 0 && (*lexemes.last().unwrap()) == Lexeme::Whitespace {} else {lexemes.push(Lexeme::Whitespace);}
            lexemes.push(Lexeme::Whitespace(char));
            cursor += 1;
        } else if char.is_ascii_alphabetic() || char == '_' {
            let start = cursor;
            cursor += 1;
            while cursor < char_count && (chars[cursor].is_ascii_alphanumeric() || chars[cursor] == '_') {cursor += 1;} 
            let ident: String = chars[start..cursor].iter().collect();
            lexemes.push(Lexeme::Identifier(ident))
        } else if char.is_ascii_digit() {
            let start = cursor;
            let first_digit_zero = chars[start] == '0';
            cursor += 1;
            while cursor < char_count {
                if chars[cursor].is_ascii_digit() {cursor += 1;}
                else if first_digit_zero && cursor - start == 1 && (chars[cursor] == 'x' || chars[cursor] == 'b') {cursor += 1;}
                else {break;}
            }
            let num: String = chars[start..cursor].iter().collect();
            lexemes.push(Lexeme::Number(num));
        } else if char == '=' {
            if chars[cursor + 1] == '=' {
                lexemes.push(Lexeme::DoubleEqual);
                cursor += 2;

            } else {
                lexemes.push(Lexeme::Equal);
                cursor += 1;
            }
        } else if char == '~' {
            if chars[cursor+1] == '=' {
                lexemes.push(Lexeme::NotEqual);
                cursor += 2;
            } else {
                lexemes.push(Lexeme::Tilda);
                cursor += 1;
            }
        } else if char == '<' {
            if chars[cursor+1] == '=' {
                lexemes.push(Lexeme::LessThanOrEqualTo);
                cursor += 2;
            } else {
                lexemes.push(Lexeme::LessThan);
                cursor += 1;
            }
        } else if char == '>' {
            if chars[cursor+1] == '=' {
                lexemes.push(Lexeme::GreaterThanOrEqualTo);
                cursor += 2;
            } else {
                lexemes.push(Lexeme::GreaterThan);
                cursor += 1;
            }
        } else if char == '.' {
            if chars[cursor+1] == '.' {
                if chars[cursor+2] == '.' {
                    lexemes.push(Lexeme::Ellipsis);
                    cursor += 3;
                } else {
                    lexemes.push(Lexeme::Concatination);
                    cursor += 2;
                }
            } else {
                lexemes.push(Lexeme::Period);
                cursor += 1;
            }
        } else if char == '+' {
            lexemes.push(Lexeme::Plus);
            cursor += 1;
        } else if char == '-' {
            if chars[cursor+1] == '-' {
                // it's a comment
                cursor += 2;
                let start = cursor;

                while chars[cursor] != '\n' {
                    cursor += 1;
                }

                let comment: String = chars[start..cursor].iter().collect();
                lexemes.push(Lexeme::Comment(comment));

                cursor += 1;

            } else {
                lexemes.push(Lexeme::Minus);
                cursor += 1;
            }
        } else if char == '*' {
            lexemes.push(Lexeme::Star);
            cursor += 1;
        } else if char == '/' {
            lexemes.push(Lexeme::ForwardSlash);
            cursor += 1;
        } else if char == '%' {
            lexemes.push(Lexeme::Percent);
            cursor += 1;
        } else if char == '(' {
            lexemes.push(Lexeme::OpenParentheses);
            cursor += 1;
        } else if char == ')' {
            lexemes.push(Lexeme::CloseParentheses);
            cursor += 1;
        } else if char == '{' {
            lexemes.push(Lexeme::OpenBraces);
            cursor += 1;
        } else if char == '}' {
            lexemes.push(Lexeme::CloseBraces);
            cursor += 1;
        } else if char == '[' {
            lexemes.push(Lexeme::OpenBrackets);
            cursor += 1;
        } else if char == ']' {
            lexemes.push(Lexeme::CloseBrackets);
            cursor += 1;
        } else if char == ';' {
            lexemes.push(Lexeme::SemiColon);
            cursor += 1;
        } else if char == ',' {
            lexemes.push(Lexeme::Comma);
            cursor += 1;
        } else if char == '^' {
            lexemes.push(Lexeme::Hat);
            cursor += 1;
        } else if char == '"' || char == '\'' {
            let start = cursor;
            let open_char = char;
            cursor += 1;
            let mut escaped = false;

            while cursor < char_count {
                if escaped {escaped = false;}
                else if chars[cursor] == '\\' {escaped = true;}
                else if chars[cursor] == open_char {break;}
                cursor += 1;
            }

            if cursor < char_count && chars[cursor] == open_char {
                cursor += 1;
            }

            let str: String = chars[(start + 1)..(cursor - 1)].iter().collect();
            lexemes.push(Lexeme::StringLiteral(str))
        } else {
            // Unknown
            cursor += 1;
        }
    }
    lexemes    
}
