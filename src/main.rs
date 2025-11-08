use puppylua::lexer;
use puppylua::tokenizer;

fn main() {
    println!("Running demo...");

    let lua_string = include_str!("../lua/test7.lua");

    println!("[ Lexer ]");
    let lex = lexer::run_lexer(lua_string);
    println!("{:?}", lex);

    println!("[ Tokenizer ]");
    let tokens = tokenizer::tokenizer(lex);
    println!("{:?}", tokens);

}
